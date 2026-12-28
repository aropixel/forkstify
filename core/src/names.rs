//! **The names index** (0088): the 50,000 most known artists of
//! MusicBrainz and every card of the reference, with their names, their
//! Spotify ids and their albums — what lets the search find an artist or
//! an album without asking MusicBrainz.
//!
//! Built by the maintainer from the dump (`forkstify index`, [`build`]),
//! uploaded to the release `names` of the reference's repository, fetched
//! by the app into the shared cache once a week when it changed
//! ([`start`]), held in memory behind the interface's back ([`current`]).
//!
//! One gzipped text file, a line per artist then a line per album:
//!
//! ```text
//! # forkstify names 1
//! A <mbid> <name> <aliases, | between> <disambiguation> <country> <type> <year> <spotify> <score>
//! R <artist's line, from 0> <a|e> <year> <title>
//! ```
use std::collections::{HashMap, HashSet};
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

/// The format's version, on the first line.
const FORMAT: &str = "# forkstify names 1";

/// The asset's name, and the release it hangs from.
pub const ASSET: &str = "names.tsv.gz";
pub const RELEASE: &str = "names";

/// How many artists by fame, the cards aside (0088 §1).
pub const TOP: usize = 50_000;

/// Days between two looks at the release.
const EVERY_DAYS: u64 = 7;

/// An artist of the index.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub mbid: String,
    pub name: String,
    pub aliases: Vec<String>,
    pub disambiguation: String,
    /// ISO 3166-1, lower case; empty when unknown.
    pub country: String,
    /// `P`erson, `G`roup, `O`rchestra, `C`hoir, `X` other, empty unknown.
    pub kind: String,
    pub year: Option<u16>,
    pub spotify: Option<String>,
    pub score: f32,
}

impl Entry {
    /// What tells two artists of one name apart, for a list: the
    /// disambiguation, the country, the first year.
    pub fn about(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if !self.disambiguation.is_empty() {
            parts.push(self.disambiguation.clone());
        }
        if !self.country.is_empty() {
            parts.push(self.country.to_uppercase());
        }
        if let Some(year) = self.year {
            parts.push(year.to_string());
        }
        parts.join(" · ")
    }
}

/// An album of the index: its artist's place in [`Index::artists`].
#[derive(Debug, Clone, Copy)]
struct Album {
    artist: u32,
    /// The title's bytes in `titles`, and its folded form's in `folded`.
    title: (u32, u32),
    fold: (u32, u32),
    year: u16,
    ep: bool,
}

/// The index in memory. The albums' titles live in two strings, not
/// half a million: the index is held for the whole run.
#[derive(Debug, Default)]
pub struct Index {
    pub artists: Vec<Entry>,
    /// Each name, alias and disambiguation folded, and whose it is.
    keys: Vec<(String, u32)>,
    /// Each artist's words, name and aliases — the free search's test.
    words: Vec<Vec<Vec<String>>>,
    albums: Vec<Album>,
    titles: String,
    folded: String,
}

impl Index {
    /// Read the uncompressed text.
    pub fn parse(text: impl BufRead) -> Result<Index, String> {
        let mut index = Index::default();
        let mut lines = text.lines();
        match lines.next() {
            Some(Ok(head)) if head.trim_end() == FORMAT => {}
            _ => return Err("not a forkstify names index of this version".into()),
        }
        for line in lines {
            let line = line.map_err(|e| e.to_string())?;
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.first() {
                Some(&"A") if fields.len() >= 10 => {
                    let entry = Entry {
                        mbid: fields[1].to_string(),
                        name: fields[2].to_string(),
                        aliases: fields[3].split('|').filter(|a| !a.is_empty()).map(String::from).collect(),
                        disambiguation: fields[4].to_string(),
                        country: fields[5].to_string(),
                        kind: fields[6].to_string(),
                        year: fields[7].parse().ok(),
                        spotify: Some(fields[8].to_string()).filter(|s| !s.is_empty()),
                        score: fields[9].parse().unwrap_or(0.0),
                    };
                    index.push(entry);
                }
                Some(&"R") if fields.len() >= 5 => {
                    let Ok(artist) = fields[1].parse::<u32>() else { continue };
                    if artist as usize >= index.artists.len() {
                        continue;
                    }
                    let title = fields[4];
                    let fold = crate::generate::fold_text(title);
                    let at = |buffer: &mut String, text: &str| {
                        let start = buffer.len() as u32;
                        buffer.push_str(text);
                        (start, text.len() as u32)
                    };
                    let album = Album {
                        artist,
                        title: at(&mut index.titles, title),
                        fold: at(&mut index.folded, &fold),
                        year: fields[3].parse().unwrap_or(0),
                        ep: fields[2] == "e",
                    };
                    index.albums.push(album);
                }
                _ => {}
            }
        }
        Ok(index)
    }

    fn push(&mut self, entry: Entry) {
        let at = self.artists.len() as u32;
        let mut seen = HashSet::new();
        let mut words = Vec::new();
        for name in std::iter::once(&entry.name).chain(&entry.aliases) {
            let key = crate::generate::fold_text(name);
            if !key.is_empty() && seen.insert(key.clone()) {
                self.keys.push((key, at));
            }
            let named = crate::generate::words(name);
            if !named.is_empty() {
                words.push(named);
            }
        }
        let about = crate::generate::fold_text(&entry.disambiguation);
        if !about.is_empty() && seen.insert(about.clone()) {
            self.keys.push((about, at));
        }
        self.words.push(words);
        self.artists.push(entry);
    }

    /// The artists a typed text names, for the list under the search
    /// field: a name equal to it first, then one that begins with it,
    /// then one that holds it — the most known first in each.
    pub fn artists_matching(&self, text: &str, limit: usize) -> Vec<&Entry> {
        let needle = crate::generate::fold_text(text);
        if needle.chars().count() < 2 {
            return Vec::new();
        }
        let mut best: HashMap<u32, u8> = HashMap::new();
        for (key, at) in &self.keys {
            let rank = if *key == needle {
                0
            } else if key.starts_with(&needle) {
                1
            } else if needle.chars().count() >= 3 && key.contains(&needle) {
                2
            } else {
                continue;
            };
            let kept = best.entry(*at).or_insert(rank);
            *kept = (*kept).min(rank);
        }
        let mut found: Vec<(u8, u32)> = best.into_iter().map(|(at, rank)| (rank, at)).collect();
        found.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| self.artists[b.1 as usize].score.total_cmp(&self.artists[a.1 as usize].score)));
        found.into_iter().take(limit).map(|(_, at)| &self.artists[at as usize]).collect()
    }

    /// The free search's artists (0049) out of the index: those whose
    /// whole name — or alias — the query holds, the longest name first,
    /// then the most known: (MBID, name, the query's other words), as
    /// `generate::search_artists` answers from MusicBrainz.
    pub fn search_artists(&self, query: &str) -> Vec<(String, String, Vec<String>)> {
        let asked = crate::generate::words(query);
        if asked.is_empty() {
            return Vec::new();
        }
        let mut found: Vec<(usize, f32, usize, Vec<String>)> = Vec::new();
        for (at, names) in self.words.iter().enumerate() {
            let held = names.iter().filter(|named| named.iter().all(|w| asked.contains(w))).max_by_key(|named| named.len());
            if let Some(named) = held {
                let rest = asked.iter().filter(|w| !named.contains(w)).cloned().collect();
                found.push((named.len(), self.artists[at].score, at, rest));
            }
        }
        found.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.total_cmp(&a.1)));
        found
            .into_iter()
            .take(8)
            .map(|(_, _, at, rest)| (self.artists[at].mbid.clone(), self.artists[at].name.clone(), rest))
            .collect()
    }

    /// The free search's albums, when no artist is named (0049): those
    /// titled as the query, then those whose title begins with it, the
    /// most known artist first — (the release, the artist's MBID, their
    /// name), without tracks nor MBID, matched on Spotify by their title.
    pub fn search_albums(&self, query: &str) -> Vec<(crate::releases::Release, String, String)> {
        let needle = crate::generate::fold_text(query);
        if needle.chars().count() < 3 {
            return Vec::new();
        }
        let mut found: Vec<(u8, f32, &Album)> = Vec::new();
        for album in &self.albums {
            let fold = &self.folded[album.fold.0 as usize..(album.fold.0 + album.fold.1) as usize];
            let rank = if fold == needle {
                0
            } else if fold.starts_with(&needle) {
                1
            } else {
                continue;
            };
            found.push((rank, self.artists[album.artist as usize].score, album));
        }
        found.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| b.1.total_cmp(&a.1)));
        found
            .into_iter()
            .take(8)
            .map(|(_, _, album)| {
                let artist = &self.artists[album.artist as usize];
                let title = &self.titles[album.title.0 as usize..(album.title.0 + album.title.1) as usize];
                let release = crate::releases::Release {
                    mbid: String::new(),
                    title: title.to_string(),
                    kind: if album.ep { "ep" } else { "album" }.to_string(),
                    date: if album.year > 0 { album.year.to_string() } else { String::new() },
                    spotify: None,
                    by_hand: false,
                    tracks: Vec::new(),
                };
                (release, artist.mbid.clone(), artist.name.clone())
            })
            .collect()
    }

    /// The Spotify id the index carries for an artist.
    pub fn spotify_of(&self, mbid: &str) -> Option<Option<String>> {
        self.artists.iter().find(|a| a.mbid == mbid).map(|a| a.spotify.clone())
    }
}

// --- in memory, fetched behind ---

static CURRENT: RwLock<Option<Arc<Index>>> = RwLock::new(None);
static STARTED: std::sync::Once = std::sync::Once::new();

/// The index, once loaded; `None` before, or without one.
pub fn current() -> Option<Arc<Index>> {
    CURRENT.read().ok().and_then(|held| held.clone())
}

fn path() -> PathBuf {
    crate::profile::shared_cache().join(ASSET)
}

fn stamp_path() -> PathBuf {
    crate::profile::shared_cache().join("names.json")
}

/// Load the index on disk, then look at the release if a week went by
/// — once a run, on a thread of its own: the interfaces never wait on it.
pub fn start() {
    STARTED.call_once(|| {
        std::thread::spawn(|| {
            if let Ok(index) = load(&path()) {
                set(index);
            }
            if let Ok(Some(index)) = refresh() {
                set(index);
            }
        });
    });
}

fn set(index: Index) {
    if let Ok(mut held) = CURRENT.write() {
        *held = Some(Arc::new(index));
    }
}

/// Read a gzipped index.
pub fn load(path: &Path) -> Result<Index, String> {
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    Index::parse(std::io::BufReader::new(flate2::read::GzDecoder::new(file)))
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Stamp {
    /// The asset's `updated_at` when it was fetched.
    updated: String,
    /// Seconds since the epoch of the last look.
    checked: u64,
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Look at the release when a week went by, or when there is no index:
/// the new index when the asset changed and came down, `None` otherwise.
fn refresh() -> Result<Option<Index>, String> {
    let mut stamp: Stamp =
        std::fs::read_to_string(stamp_path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let target = path();
    if target.exists() && now().saturating_sub(stamp.checked) < EVERY_DAYS * 86_400 {
        return Ok(None);
    }
    let url = format!("https://api.github.com/repos/{}/releases/tags/{RELEASE}", crate::install::REFERENCE_REPO);
    let release: serde_json::Value = ureq::get(&url)
        .set("User-Agent", "forkstify")
        .set("Accept", "application/vnd.github+json")
        .timeout(std::time::Duration::from_secs(20))
        .call()
        .map_err(|e| e.to_string())?
        .into_json()
        .map_err(|e| e.to_string())?;
    let asset = release["assets"]
        .as_array()
        .and_then(|assets| assets.iter().find(|a| a["name"].as_str() == Some(ASSET)))
        .ok_or("the release has no names index")?;
    let updated = asset["updated_at"].as_str().unwrap_or("").to_string();
    stamp.checked = now();
    let fresh = if target.exists() && updated == stamp.updated {
        None
    } else {
        let download = asset["browser_download_url"].as_str().ok_or("no download address")?;
        let response = ureq::get(download)
            .set("User-Agent", "forkstify")
            .timeout(std::time::Duration::from_secs(300))
            .call()
            .map_err(|e| e.to_string())?;
        let partial = target.with_extension("part");
        let mut file = std::fs::File::create(&partial).map_err(|e| e.to_string())?;
        std::io::copy(&mut response.into_reader(), &mut file).map_err(|e| e.to_string())?;
        drop(file);
        // read before it replaces the one in use: a broken download keeps
        // the old index
        let index = load(&partial)?;
        std::fs::rename(&partial, &target).map_err(|e| e.to_string())?;
        stamp.updated = updated;
        Some(index)
    };
    if let Ok(text) = serde_json::to_string(&stamp) {
        let _ = std::fs::write(stamp_path(), text);
    }
    Ok(fresh)
}

// --- built from the dump, by the maintainer ---

pub(crate) fn rows(path: &Path) -> Result<impl Iterator<Item = String>, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(std::io::BufReader::with_capacity(1 << 20, file).lines().map_while(Result::ok))
}

/// A field of the dump, PostgreSQL's COPY text: `\N` is empty here, and
/// a tab or a newline inside becomes a space — the index's own separators.
fn clean(field: &str) -> String {
    if field == "\\N" {
        return String::new();
    }
    field.replace("\\t", " ").replace("\\n", " ").replace("\\\\", "\\").replace(['\t', '\n', '|'], " ")
}

pub(crate) fn number(field: &str) -> usize {
    field.parse().unwrap_or(0)
}

/// A name in Latin script only: a European keyboard types it (0088 §2).
pub(crate) fn latin(name: &str) -> bool {
    name.chars().filter(|c| c.is_alphabetic()).all(|c| {
        let c = c as u32;
        c < 0x250 || (0x1E00..0x1F00).contains(&c) || (0x300..0x370).contains(&c)
    })
}

/// An artist's fame (0088 §1): 3·ln(1 + editions of its most-issued
/// record) + ln(1 + records issued three times or more) + ln(1 + external
/// links) — its records being its albums and EPs credited to it alone,
/// no secondary type but remix or mixtape. The hub's names use it too
/// (0093), to order homonyms.
pub(crate) fn fame(most_issued: u16, reissued: u32, links: u32) -> f32 {
    3.0 * (most_issued as f32).ln_1p() + (reissued as f32).ln_1p() + (links as f32).ln_1p()
}

/// The areas climbed up to a country: an artist's area may be a city.
pub(crate) struct Countries {
    part_of: HashMap<u32, u32>,
    iso: HashMap<u32, String>,
}

impl Countries {
    pub(crate) fn read(dump: &Path) -> Result<Countries, String> {
        let table = |name: &str| rows(&dump.join(name));
        let mut part_of: HashMap<u32, u32> = HashMap::new();
        // link type 356: an area part of another
        let part_links: HashSet<String> = table("link")?
            .filter_map(|line| {
                let f: Vec<&str> = line.splitn(3, '\t').collect();
                (f.get(1) == Some(&"356")).then(|| f[0].to_string())
            })
            .collect();
        for line in table("l_area_area")? {
            let f: Vec<&str> = line.splitn(5, '\t').collect();
            if f.len() >= 4 && part_links.contains(f[1]) {
                part_of.insert(number(f[3]) as u32, number(f[2]) as u32);
            }
        }
        let mut iso: HashMap<u32, String> = HashMap::new();
        for line in table("iso_3166_1")? {
            let f: Vec<&str> = line.split('\t').collect();
            if f.len() >= 2 {
                iso.insert(number(f[0]) as u32, f[1].to_lowercase());
            }
        }
        Ok(Countries { part_of, iso })
    }

    /// ISO 3166-1, lower case; empty when no country is found.
    pub(crate) fn of(&self, mut area: u32) -> String {
        for _ in 0..8 {
            if let Some(code) = self.iso.get(&area) {
                return code.clone();
            }
            match self.part_of.get(&area) {
                Some(&up) => area = up,
                None => break,
            }
        }
        String::new()
    }
}

/// What the build wrote.
pub struct Built {
    pub artists: usize,
    pub cards_added: usize,
    pub albums: usize,
    pub bytes: u64,
}

/// Build the index from the dump's tables in `dump`: the `top` most known
/// artists and the cards' (`cards`, their MBIDs), into `out`.
pub fn build(dump: &Path, cards: &HashSet<String>, top: usize, out: &Path) -> Result<Built, String> {
    let table = |name: &str| rows(&dump.join(name));
    let say = |what: &str| println!("  {what}");

    // the credits of one artist alone
    say("credits");
    let mut single: HashMap<u32, u32> = HashMap::new();
    for line in table("artist_credit")? {
        let f: Vec<&str> = line.split('\t').collect();
        if f.get(2) == Some(&"1") {
            single.insert(number(f[0]) as u32, 0);
        }
    }
    for line in table("artist_credit_name")? {
        let f: Vec<&str> = line.splitn(4, '\t').collect();
        if let Some(artist) = single.get_mut(&(number(f[0]) as u32)) {
            *artist = number(f[2]) as u32;
        }
    }

    // the release groups: album or EP of one artist, and their secondary types
    say("release groups");
    struct Group {
        artist: u32,
        ep: bool,
        /// A secondary type outside remix and mixtape: not a record for
        /// fame. Outside soundtrack and remix: not an album of the index.
        unfamed: bool,
        unlisted: bool,
        editions: u16,
        year: u16,
        title: String,
    }
    let mut groups: HashMap<u32, Group> = HashMap::new();
    for line in table("release_group")? {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 5 || !(f[4] == "1" || f[4] == "3") {
            continue;
        }
        let Some(&artist) = single.get(&(number(f[3]) as u32)) else { continue };
        if artist == 0 {
            continue;
        }
        groups.insert(
            number(f[0]) as u32,
            Group { artist, ep: f[4] == "3", unfamed: false, unlisted: false, editions: 0, year: 0, title: clean(f[2]) },
        );
    }
    drop(single);
    for line in table("release_group_secondary_type_join")? {
        let f: Vec<&str> = line.split('\t').collect();
        if let Some(group) = groups.get_mut(&(number(f[0]) as u32)) {
            let kind = f.get(1).copied().unwrap_or("");
            // 2 soundtrack, 7 remix, 9 mixtape/street
            group.unfamed |= !(kind == "7" || kind == "9");
            group.unlisted |= !(kind == "2" || kind == "7");
        }
    }

    // the official editions, and their years
    say("releases");
    let mut official: HashMap<u32, u32> = HashMap::new();
    for line in table("release")? {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 6 || f[5] != "1" {
            continue;
        }
        let group = number(f[4]) as u32;
        if let Some(g) = groups.get_mut(&group) {
            g.editions = g.editions.saturating_add(1);
            official.insert(number(f[0]) as u32, group);
        }
    }
    for (name, at) in [("release_country", 2), ("release_unknown_country", 1)] {
        for line in table(name)? {
            let f: Vec<&str> = line.split('\t').collect();
            let (Some(group), Some(year)) = (official.get(&(number(f[0]) as u32)), f.get(at).and_then(|y| y.parse::<u16>().ok())) else {
                continue;
            };
            if let Some(g) = groups.get_mut(group) {
                if g.year == 0 || year < g.year {
                    g.year = year;
                }
            }
        }
    }
    drop(official);

    // the links: how many per artist, and the Spotify ones
    say("links");
    let mut spotify_urls: HashMap<u32, String> = HashMap::new();
    for line in table("url")? {
        let f: Vec<&str> = line.splitn(4, '\t').collect();
        if let Some(id) = f.get(2).and_then(|u| crate::generate::parse_spotify_artist(u)) {
            spotify_urls.insert(number(f[0]) as u32, id);
        }
    }
    let mut links: HashMap<u32, u32> = HashMap::new();
    let mut spotify: HashMap<u32, String> = HashMap::new();
    for line in table("l_artist_url")? {
        let f: Vec<&str> = line.splitn(5, '\t').collect();
        let artist = number(f[2]) as u32;
        *links.entry(artist).or_insert(0) += 1;
        if let Some(id) = spotify_urls.get(&(number(f[3]) as u32)) {
            spotify.entry(artist).or_insert_with(|| id.clone());
        }
    }
    drop(spotify_urls);

    // fame: 3·ln(1 + editions of the most-issued record) + ln(1 + records
    // issued three times or more) + ln(1 + links)
    say("fame");
    let mut most: HashMap<u32, (u16, u32)> = HashMap::new();
    for g in groups.values().filter(|g| !g.unfamed) {
        let (max, reissued) = most.entry(g.artist).or_insert((0, 0));
        *max = (*max).max(g.editions);
        if g.editions >= 3 {
            *reissued += 1;
        }
    }
    let mut score: HashMap<u32, f32> = links.iter().map(|(&a, &n)| (a, fame(0, 0, n))).collect();
    for (&a, &(max, reissued)) in &most {
        *score.entry(a).or_insert(0.0) += fame(max, reissued, 0);
    }
    drop(most);
    drop(links);

    // the artists: the top, and the cards
    say("artists");
    let mut ranked: Vec<(u32, f32)> = score.iter().map(|(&a, &s)| (a, s)).collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut chosen: HashSet<u32> = ranked.iter().take(top).map(|(a, _)| *a).collect();
    drop(ranked);
    struct Row {
        id: u32,
        mbid: String,
        name: String,
        disambiguation: String,
        area: u32,
        kind: &'static str,
        year: String,
    }
    let mut picked: Vec<Row> = Vec::new();
    let mut cards_added = 0;
    for line in table("artist")? {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 14 {
            continue;
        }
        let id = number(f[0]) as u32;
        let card = cards.contains(f[1]);
        if !chosen.contains(&id) && !card {
            continue;
        }
        if card && chosen.insert(id) {
            cards_added += 1;
        }
        let kind = match f[10] {
            "1" => "P",
            "2" => "G",
            "5" => "O",
            "6" => "C",
            "\\N" => "",
            _ => "X",
        };
        let area = number(f[11]) as u32;
        picked.push(Row {
            id,
            mbid: f[1].to_string(),
            name: clean(f[2]),
            disambiguation: clean(f[13]),
            area,
            kind,
            year: clean(f[4]),
        });
    }

    // their aliases: artist names in Latin script
    say("aliases");
    let mut aliases: HashMap<u32, Vec<String>> = HashMap::new();
    for line in table("artist_alias")? {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 7 {
            continue;
        }
        let artist = number(f[1]) as u32;
        if !chosen.contains(&artist) || !(f[6] == "1" || f[6] == "\\N") {
            continue;
        }
        let name = clean(f[2]);
        if latin(&name) {
            aliases.entry(artist).or_default().push(name);
        }
    }

    // their countries: the area climbed up to one
    say("countries");
    let countries = Countries::read(dump)?;
    let country = |area: u32| countries.of(area);

    // the albums of the chosen, by artist
    let mut albums: HashMap<u32, Vec<&Group>> = HashMap::new();
    for g in groups.values() {
        if !g.unlisted && g.editions > 0 && chosen.contains(&g.artist) {
            albums.entry(g.artist).or_default().push(g);
        }
    }

    say("writing");
    picked.sort_by(|a, b| score.get(&b.id).unwrap_or(&0.0).total_cmp(score.get(&a.id).unwrap_or(&0.0)).then(a.mbid.cmp(&b.mbid)));
    let file = std::fs::File::create(out).map_err(|e| e.to_string())?;
    let mut gz = flate2::write::GzEncoder::new(std::io::BufWriter::new(file), flate2::Compression::best());
    let w = |gz: &mut flate2::write::GzEncoder<_>, text: String| gz.write_all(text.as_bytes()).map_err(|e: std::io::Error| e.to_string());
    w(&mut gz, format!("{FORMAT}\n"))?;
    for row in &picked {
        let mut kept: Vec<String> = Vec::new();
        let mut seen: HashSet<String> = HashSet::from([crate::generate::fold_text(&row.name)]);
        for alias in aliases.get(&row.id).map(Vec::as_slice).unwrap_or(&[]) {
            if seen.insert(crate::generate::fold_text(alias)) {
                kept.push(alias.clone());
            }
        }
        w(
            &mut gz,
            format!(
                "A\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.1}\n",
                row.mbid,
                row.name,
                kept.join("|"),
                row.disambiguation,
                country(row.area),
                row.kind,
                row.year,
                spotify.get(&row.id).map(String::as_str).unwrap_or(""),
                score.get(&row.id).unwrap_or(&0.0)
            ),
        )?;
    }
    let mut count = 0;
    for (line, row) in picked.iter().enumerate() {
        let mut own = albums.remove(&row.id).unwrap_or_default();
        own.sort_by(|a, b| a.year.cmp(&b.year).then_with(|| a.title.cmp(&b.title)));
        for g in own {
            let year = if g.year > 0 { g.year.to_string() } else { String::new() };
            w(&mut gz, format!("R\t{line}\t{}\t{year}\t{}\n", if g.ep { "e" } else { "a" }, g.title))?;
            count += 1;
        }
    }
    gz.finish().map_err(|e| e.to_string())?.flush().map_err(|e| e.to_string())?;
    let bytes = std::fs::metadata(out).map(|m| m.len()).unwrap_or(0);
    Ok(Built { artists: picked.len(), cards_added, albums: count, bytes })
}

/// `forkstify index [catalog] [--top <n>] [--out <file>]`: the index
/// built from the maintainer's dump with the catalog's cards.
pub fn run(catalog: &crate::catalog::Catalog, top: usize, out: &Path) -> Result<(), String> {
    let dump = crate::profile::shared_cache().join("mbdump").join("mbdump");
    if !dump.join("artist").exists() {
        return Err(format!("no MusicBrainz dump in {}", dump.display()));
    }
    let cards: HashSet<String> = catalog.cards.values().filter_map(|c| c.mbid.clone()).collect();
    println!("Building the names index: the top {top} by fame and {} cards, from {}", cards.len(), dump.display());
    let built = build(&dump, &cards, top, out)?;
    println!(
        "✓ {} artists ({} cards beyond the top), {} albums — {} ({:.1} MB)",
        built.artists,
        built.cards_added,
        built.albums,
        out.display(),
        built.bytes as f64 / 1e6
    );
    println!(
        "  publish: gh release upload {RELEASE} {} --clobber -R {}",
        out.display(),
        crate::install::REFERENCE_REPO
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "# forkstify names 1
A\tm1\tMolchat Doma\t\tBelarusian post-punk band\tby\tG\t2017\tsp1\t12.0
A\tm2\tKittin\tKittin Kat\tfka Miss Kittin, French DJ\tfr\tP\t1973\t\t11.0
A\tm3\tGenesis\t\tEnglish rock band\tgb\tG\t1967\tsp3\t20.0
A\tm4\tGenesis Owusu\t\t\tau\tP\t1998\tsp4\t9.0
R\t2\ta\t1973\tSelling England by the Pound
R\t0\ta\t2020\tМонумент
R\t1\te\t2001\tRadio Kittin
";

    fn index() -> Index {
        Index::parse(std::io::Cursor::new(TEXT)).expect("parses")
    }

    #[test]
    fn a_name_an_alias_or_the_disambiguation_finds_the_artist() {
        let index = index();
        assert_eq!(index.artists.len(), 4);
        assert_eq!(index.artists_matching("molchat", 5)[0].mbid, "m1");
        // Kittin says "fka Miss Kittin" only in her disambiguation
        assert_eq!(index.artists_matching("miss kittin", 5)[0].mbid, "m2");
        assert_eq!(index.artists_matching("kittin kat", 5)[0].mbid, "m2");
        // the name itself before a name that begins with it
        let genesis: Vec<&str> = index.artists_matching("genesis", 5).iter().map(|e| e.mbid.as_str()).collect();
        assert_eq!(genesis, ["m3", "m4"]);
        assert_eq!(index.artists[1].about(), "fka Miss Kittin, French DJ · FR · 1973");
    }

    #[test]
    fn the_free_search_takes_the_longest_name_the_query_holds() {
        let index = index();
        let found = index.search_artists("genesis owusu gold chains");
        assert_eq!(found[0].0, "m4", "{found:?}");
        assert_eq!(found[0].2, ["gold", "chains"]);
        assert_eq!(index.search_artists("genesis")[0].0, "m3");
        assert_eq!(index.spotify_of("m3"), Some(Some("sp3".to_string())));
        assert_eq!(index.spotify_of("m2"), Some(None));
    }

    #[test]
    fn an_album_is_found_by_its_title() {
        let index = index();
        let found = index.search_albums("selling england by the pound");
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].0.title.as_str(), found[0].0.kind.as_str(), found[0].0.date.as_str()), ("Selling England by the Pound", "album", "1973"));
        assert_eq!(found[0].1, "m3");
        assert_eq!(index.search_albums("radio kit")[0].0.kind, "ep");
        assert!(index.search_albums("nothing like it").is_empty());
    }

    #[test]
    fn only_latin_aliases_are_kept() {
        assert!(latin("Molchat Doma"));
        assert!(latin("Motörhead"));
        assert!(latin("Đorđe Balašević"));
        assert!(!latin("Молчат Дома"));
        assert!(!latin("坂本龍一"));
    }

    /// The release fetched for real, into an empty cache: run by hand
    /// (`bin/test -p forkstify-core names -- --ignored`).
    #[test]
    #[ignore]
    fn the_release_comes_down() {
        let cache = std::env::temp_dir().join(format!("forkstify-names-{}", std::process::id()));
        std::env::set_var("XDG_CACHE_HOME", &cache);
        let index = refresh().expect("fetched").expect("a new index");
        assert!(index.artists.len() > 50_000, "{}", index.artists.len());
        assert_eq!(index.search_artists("robert wyatt")[0].1, "Robert Wyatt");
        assert!(!index.search_albums("rock bottom").is_empty());
        // a week has not gone by: no second look
        assert!(refresh().expect("stamped").is_none());
        let _ = std::fs::remove_dir_all(cache);
    }

    #[test]
    fn another_version_is_refused() {
        assert!(Index::parse(std::io::Cursor::new("# forkstify names 2\n")).is_err());
    }
}

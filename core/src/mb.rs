//! **The hub's MusicBrainz files** (0091, 0093): a light copy of
//! MusicBrainz's CC0 core, static files read by key, so that a card is
//! born without asking MusicBrainz and its rate limit.
//!
//! Built from the dump ([`build`], `forkstify mb`), one directory per
//! build, one gzipped JSON object per bucket:
//!
//! ```text
//! latest.json                     {"build": "20261216", "builds": [...]}
//! <build>/artist/<4 hex>.json.gz  MBID → the artist, in the API's shape
//! <build>/name/<4 hex>.json.gz    name key → the artists it stands for
//! <build>/spotify/<3 hex>.json.gz Spotify artist id → MBIDs
//! <build>/discography/<4 hex>.json.gz MBID → its releases, as the harvest keeps them
//! <build>/manifest.tsv.gz         kind, key, hash — what the next build diffs
//! ```
//!
//! An artist is written in the shape of MusicBrainz's
//! `artist/<mbid>?inc=artist-rels+url-rels+aliases`, cut down to what the
//! core reads, so that one reading serves both.
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{Read, Write};
use std::path::Path;

use serde_json::{json, Map, Value};

use crate::names::{number, rows, Countries};

/// An artist's or a name's bucket: four hexadecimal characters.
pub fn artist_bucket(mbid: &str) -> &str {
    mbid.get(..4).unwrap_or(mbid)
}

/// A Spotify id's bucket: the top 12 bits of its FNV-1a hash, in hex —
/// not its first characters, which vary little (128 bits in base 62).
pub fn spotify_bucket(id: &str) -> String {
    format!("{:03x}", fnv32(id) >> 20)
}

/// A name key's bucket: the top 16 bits of its FNV-1a hash, in hex.
pub fn name_bucket(key: &str) -> String {
    format!("{:04x}", fnv32(key) >> 16)
}

fn fnv32(text: &str) -> u32 {
    text.bytes().fold(0x811c_9dc5, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193))
}

fn fnv64(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}

/// The key a name is looked up by: the slug's match key, as a card is
/// matched by its name (`generate::mbids_among`) — "The Cure" and
/// "cure" alike. A name with a letter outside the Latin script has no
/// slug: it is keyed by its Unicode fold, letters and digits kept (0093
/// §5). None for a name of punctuation only.
pub fn name_key(name: &str) -> Option<String> {
    let key = if crate::names::latin(name) {
        crate::generate::match_key(&crate::generate::slugify(name))
    } else {
        name.chars().flat_map(char::to_lowercase).filter(|c| c.is_alphanumeric()).collect()
    };
    (!key.is_empty()).then_some(key)
}

/// What a name found without its article loses in the names' order: it
/// comes after every artist named so exactly, whatever their fame.
const BARE: f32 = 1000.0;

/// The articles a name may open with, in the languages of the catalog's
/// artists; "the" is already left out of the key itself.
const ARTICLES: &[&str] = &["les", "le", "la", "l'", "l’", "los", "las", "el", "il", "lo", "gli", "die", "der", "das", "de", "het", "os", "as", "a", "an"];

/// A name without its leading article, when it opens with one and goes
/// on: "Les Frères Misère" gives "Frères Misère", "L'Impératrice"
/// "Impératrice".
fn without_article(name: &str) -> Option<String> {
    ARTICLES.iter().find_map(|article| {
        let at = name.char_indices().nth(article.chars().count()).map_or(name.len(), |(i, _)| i);
        if name[..at].to_lowercase() != *article {
            return None;
        }
        let elided = article.ends_with('\'') || article.ends_with('’');
        let rest = if elided { &name[at..] } else { name[at..].strip_prefix(' ')? };
        let rest = rest.trim();
        (!rest.is_empty()).then(|| rest.to_string())
    })
}

/// A field of the dump, PostgreSQL's COPY text unescaped; `\N` is None.
fn field(raw: &str) -> Option<String> {
    if raw == "\\N" {
        return None;
    }
    if !raw.contains('\\') {
        return Some(raw.to_string());
    }
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('t') => out.push('\t'),
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some(other) => out.push(other),
            None => {}
        }
    }
    Some(out)
}

/// A partial date of the dump: `1967`, `1967-03` or `1967-03-12`.
fn date(f: &[&str], at: usize) -> Option<String> {
    let year = f.get(at).and_then(|y| y.parse::<i32>().ok())?;
    let part = |i: usize| f.get(at + i).and_then(|v| v.parse::<u32>().ok());
    Some(match (part(1), part(2)) {
        (Some(m), Some(d)) => format!("{year:04}-{m:02}-{d:02}"),
        (Some(m), None) => format!("{year:04}-{m:02}"),
        _ => format!("{year:04}"),
    })
}

/// The build's passes over the discographies (0096, 2): its memory, cut
/// by as much, against as many readings of the track table.
const DISCOGRAPHY_PASSES: usize = 4;

/// The dump's tables a build reads — `Countries` included —, for the
/// workflow to take out of the archive and no more
/// (`forkstify mb --tables`).
pub const TABLES: &[&str] = &[
    "area",
    "artist",
    "artist_alias",
    "artist_alias_type",
    "artist_credit_name",
    "artist_gid_redirect",
    "artist_type",
    "iso_3166_1",
    "l_area_area",
    "l_artist_artist",
    "l_artist_url",
    "l_release_group_url",
    "l_release_url",
    "link",
    "link_type",
    "medium",
    "medium_format",
    "recording",
    "release",
    "release_country",
    "release_group",
    "release_group_secondary_type_join",
    "release_unknown_country",
    "track",
    "url",
];

/// What a build wrote.
pub struct Built {
    pub artists: usize,
    pub names: usize,
    pub spotify: usize,
    pub discographies: usize,
    pub files: usize,
    pub bytes: u64,
    /// The keys changed since the previous build, when one was given.
    pub changed: Option<usize>,
}

/// One artist kept, as read.
struct Artist {
    mbid: String,
    name: String,
    sort: String,
    kind: Option<String>,
    disambiguation: String,
    area: u32,
    begin_area: u32,
    begin: Option<String>,
    end: Option<String>,
    ended: bool,
    aliases: Vec<Value>,
    alias_names: Vec<String>,
    relations: Vec<Value>,
    spotify: Vec<String>,
    links: u32,
}

/// A release group of the dump: album (1), single (2) or EP (3).
#[derive(Default)]
struct Group {
    gid: String,
    title: String,
    credit: u32,
    kind: u8,
    secondary: Vec<u8>,
    /// The earliest date of any of its releases: the API's
    /// `first-release-date`.
    first: String,
    /// How many official releases, and the earliest of them (date, id).
    editions: u16,
    chosen: Option<(String, u32)>,
    /// Its own Spotify album link, else its earliest official release's.
    own_spotify: Option<String>,
    release_spotify: Option<(String, String)>,
}

impl Group {
    /// Kept by the harvest (0027, 0029, 0064) — the rule written here
    /// alone since 0096: no secondary type but
    /// soundtrack (2), or remix (7) on an album or an EP.
    fn harvested(&self) -> bool {
        self.secondary.iter().all(|&t| t == 2 || (t == 7 && self.kind != 2))
    }

    /// A record for fame (0088): an album or an EP, no secondary type but
    /// remix (7) or mixtape (9).
    fn famed(&self) -> bool {
        self.kind != 2 && self.secondary.iter().all(|&t| t == 7 || t == 9)
    }
}

/// A date that sorts as the harvest sorts it: an undated one last.
fn earlier(date: &str, than: &str) -> bool {
    (date.is_empty(), date) < (than.is_empty(), than)
}

/// A date earlier as MusicBrainz reckons a release's and a group's first
/// date: a missing month or day counts as later — 1997-05-21 before 1997.
fn sooner(date: &str, than: &str) -> bool {
    let pad = |d: &str| {
        let mut parts: Vec<String> = d.split('-').map(String::from).collect();
        while parts.len() < 3 {
            parts.push("99".into());
        }
        parts.join("-")
    };
    (date.is_empty(), pad(date)) < (than.is_empty(), pad(than))
}

fn uuid(text: &str) -> u128 {
    u128::from_str_radix(&text.replace('-', ""), 16).unwrap_or(0)
}

fn uuid_text(id: u128) -> String {
    let h = format!("{id:032x}");
    format!("{}-{}-{}-{}-{}", &h[..8], &h[8..12], &h[12..16], &h[16..20], &h[20..])
}

/// Build the files of `build` from the dump's tables in `dump` into
/// `out/<build>/`, then name it in `out/latest.json`. The artists kept
/// (0098): those credited on any release group, those linked to a
/// Spotify artist, and the cards' (`cards`, MBIDs). The discographies
/// (0096): every artist credited on a record the harvest keeps (album,
/// EP or single with an official release; no secondary type but
/// soundtrack, or remix on an album or an EP — 0029, 0064).
pub fn build(dump: &Path, cards: &HashSet<String>, out: &Path, build: &str, previous: Option<&Path>) -> Result<Built, String> {
    let table = |name: &str| rows(&dump.join(name));
    let say = |what: &str| println!("  {what}");

    say("release groups");
    let mut groups: HashMap<u32, Group> = HashMap::new();
    // every release group's credit, whatever its type: its artists are
    // kept, with or without a record harvested (0098)
    let mut every_credit: HashSet<u32> = HashSet::new();
    for line in table("release_group")? {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 5 {
            continue;
        }
        every_credit.insert(number(f[3]) as u32);
        let kind: u8 = match f[4] {
            "1" => 1,
            "2" => 2,
            "3" => 3,
            _ => continue,
        };
        groups.insert(
            number(f[0]) as u32,
            Group {
                gid: f[1].to_string(),
                title: field(f[2]).unwrap_or_default(),
                credit: number(f[3]) as u32,
                kind,
                secondary: Vec::new(),
                first: String::new(),
                editions: 0,
                chosen: None,
                own_spotify: None,
                release_spotify: None,
            },
        );
    }
    for line in table("release_group_secondary_type_join")? {
        let f: Vec<&str> = line.split('\t').collect();
        if let (Some(g), Ok(t)) = (groups.get_mut(&(number(f[0]) as u32)), f.get(1).unwrap_or(&"").parse::<u8>()) {
            g.secondary.push(t);
        }
    }
    groups.retain(|_, g| g.harvested() || g.famed());

    say("releases");
    // release → (its group, official)
    let mut releases: HashMap<u32, (u32, bool)> = HashMap::new();
    for line in table("release")? {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 6 {
            continue;
        }
        let group = number(f[4]) as u32;
        if let Some(g) = groups.get_mut(&group) {
            let official = f[5] == "1";
            if official {
                g.editions = g.editions.saturating_add(1);
            }
            releases.insert(number(f[0]) as u32, (group, official));
        }
    }
    let mut dated: HashMap<u32, String> = HashMap::new();
    for (name, at) in [("release_country", 2), ("release_unknown_country", 1)] {
        for line in table(name)? {
            let f: Vec<&str> = line.split('\t').collect();
            let release = number(f[0]) as u32;
            if !releases.contains_key(&release) {
                continue;
            }
            let Some(date) = date(&f, at) else { continue };
            let best = dated.entry(release).or_default();
            if sooner(&date, best) {
                *best = date;
            }
        }
    }
    // each group's first date, and its earliest official release (the
    // lowest id between two of the same day: one answer, build after build)
    let mut ordered: Vec<(&u32, &(u32, bool))> = releases.iter().collect();
    ordered.sort_by_key(|(id, _)| **id);
    for (id, &(group, official)) in ordered {
        let date = dated.get(id).cloned().unwrap_or_default();
        let Some(g) = groups.get_mut(&group) else { continue };
        if sooner(&date, &g.first) {
            g.first = date.clone();
        }
        if official && g.chosen.as_ref().is_none_or(|(best, _)| earlier(&date, best)) {
            g.chosen = Some((date, *id));
        }
    }

    say("credits");
    let wanted_credits: HashSet<u32> = groups.values().map(|g| g.credit).collect();
    let mut credited: HashMap<u32, Vec<u32>> = HashMap::new();
    // the artists kept, and each one's records for fame
    let mut kept: HashSet<u32> = HashSet::new();
    for line in table("artist_credit_name")? {
        let f: Vec<&str> = line.splitn(4, '\t').collect();
        if f.len() < 3 {
            continue;
        }
        let credit = number(f[0]) as u32;
        if wanted_credits.contains(&credit) {
            credited.entry(credit).or_default().push(number(f[2]) as u32);
        }
        if every_credit.contains(&credit) {
            kept.insert(number(f[2]) as u32);
        }
    }
    drop(wanted_credits);
    drop(every_credit);
    // the Spotify links, read once here: an artist linked to Spotify is
    // kept, credited or not — a featured singer, a producer (0098)
    say("Spotify links");
    let mut artist_urls: HashMap<u32, String> = HashMap::new();
    let mut album_urls: HashMap<u32, String> = HashMap::new();
    for line in table("url")? {
        let f: Vec<&str> = line.splitn(4, '\t').collect();
        let Some(url) = f.get(2) else { continue };
        if url.contains("open.spotify.com/artist/") {
            if let Some(id) = crate::generate::parse_spotify_artist(url) {
                artist_urls.insert(number(f[0]) as u32, id);
            }
        } else if url.contains("open.spotify.com/album/") {
            if let Some(id) = crate::releases::spotify_album(url) {
                album_urls.insert(number(f[0]) as u32, id);
            }
        }
    }
    for line in table("l_artist_url")? {
        let f: Vec<&str> = line.splitn(5, '\t').collect();
        if f.len() >= 4 && artist_urls.contains_key(&(number(f[3]) as u32)) {
            kept.insert(number(f[2]) as u32);
        }
    }
    let mut most: HashMap<u32, (u16, u32)> = HashMap::new();
    for g in groups.values() {
        let Some(artists) = credited.get(&g.credit) else { continue };
        if g.harvested() && g.chosen.is_some() {
            kept.extend(artists);
        }
        if let ([alone], true) = (artists.as_slice(), g.famed()) {
            let (max, reissued) = most.entry(*alone).or_insert((0, 0));
            *max = (*max).max(g.editions);
            if g.editions >= 3 {
                *reissued += 1;
            }
        }
    }

    say("relations");
    let mut kinds: HashMap<String, String> = HashMap::new();
    for line in table("link_type")? {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() >= 7 && f[4] == "artist" && f[5] == "artist" && crate::generate::relation_kind(f[6]).is_some() {
            kinds.insert(f[0].to_string(), f[6].to_string());
        }
    }
    // link → (its type's name, begin, end)
    let mut links: HashMap<u32, (String, Option<String>, Option<String>)> = HashMap::new();
    for line in table("link")? {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() >= 8 {
            if let Some(name) = kinds.get(f[1]) {
                links.insert(number(f[0]) as u32, (name.clone(), date(&f, 2), date(&f, 5)));
            }
        }
    }
    // (artist, link, other side, forward)
    let mut pairs: Vec<(u32, u32, u32, bool)> = Vec::new();
    let mut others: HashSet<u32> = HashSet::new();
    for line in table("l_artist_artist")? {
        let f: Vec<&str> = line.splitn(5, '\t').collect();
        if f.len() < 4 {
            continue;
        }
        let (link, a, b) = (number(f[1]) as u32, number(f[2]) as u32, number(f[3]) as u32);
        if !links.contains_key(&link) {
            continue;
        }
        if kept.contains(&a) {
            pairs.push((a, link, b, true));
            others.insert(b);
        }
        if kept.contains(&b) {
            pairs.push((b, link, a, false));
            others.insert(a);
        }
    }

    say("artists");
    let mut types: HashMap<String, String> = HashMap::new();
    for line in table("artist_type")? {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() >= 2 {
            types.insert(f[0].to_string(), f[1].to_string());
        }
    }
    let mut artists: HashMap<u32, Artist> = HashMap::new();
    // the other side of a relation: its MBID and name
    let mut named: HashMap<u32, (String, String)> = HashMap::new();
    for line in table("artist")? {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 17 {
            continue;
        }
        let id = number(f[0]) as u32;
        if cards.contains(f[1]) {
            kept.insert(id);
        }
        let name = field(f[2]).unwrap_or_default();
        if others.contains(&id) {
            named.insert(id, (f[1].to_string(), name.clone()));
        }
        if !kept.contains(&id) {
            continue;
        }
        artists.insert(
            id,
            Artist {
                mbid: f[1].to_string(),
                sort: field(f[3]).unwrap_or_default(),
                name,
                begin: date(&f, 4),
                end: date(&f, 7),
                kind: types.get(f[10]).cloned(),
                area: number(f[11]) as u32,
                disambiguation: field(f[13]).unwrap_or_default(),
                ended: f[16] == "t",
                begin_area: f.get(17).map_or(0, |v| number(v) as u32),
                aliases: Vec::new(),
                alias_names: Vec::new(),
                relations: Vec::new(),
                spotify: Vec::new(),
                links: 0,
            },
        );
    }
    drop(kept);
    drop(others);
    for (artist, link, other, forward) in pairs {
        let (Some(a), Some((mbid, name)), Some((kind, begin, end))) =
            (artists.get_mut(&artist), named.get(&other), links.get(&link))
        else {
            continue;
        };
        let mut relation = json!({
            "type": kind,
            "direction": if forward { "forward" } else { "backward" },
            "artist": { "id": mbid, "name": name },
        });
        if let Some(begin) = begin {
            relation["begin"] = json!(begin);
        }
        if let Some(end) = end {
            relation["end"] = json!(end);
        }
        a.relations.push(relation);
    }
    drop(named);
    drop(links);

    say("aliases");
    let mut alias_types: HashMap<String, String> = HashMap::new();
    for line in table("artist_alias_type")? {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() >= 2 {
            alias_types.insert(f[0].to_string(), f[1].to_string());
        }
    }
    for line in table("artist_alias")? {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 15 {
            continue;
        }
        let Some(a) = artists.get_mut(&(number(f[1]) as u32)) else { continue };
        let Some(name) = field(f[2]) else { continue };
        let mut alias = json!({ "name": name, "primary": f[14] == "t" });
        if let Some(locale) = field(f[3]) {
            alias["locale"] = json!(locale);
        }
        if let Some(kind) = alias_types.get(f[6]) {
            alias["type"] = json!(kind);
        }
        a.aliases.push(alias);
        a.alias_names.push(name);
        if let Some(sort) = field(f[7]) {
            a.alias_names.push(sort);
        }
    }

    say("artists' links");
    let mut spotify: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for line in table("l_artist_url")? {
        let f: Vec<&str> = line.splitn(5, '\t').collect();
        if f.len() < 4 {
            continue;
        }
        let Some(a) = artists.get_mut(&(number(f[2]) as u32)) else { continue };
        a.links += 1;
        if let Some(id) = artist_urls.get(&(number(f[3]) as u32)) {
            if !a.spotify.contains(id) {
                a.spotify.push(id.clone());
                spotify.entry(id.clone()).or_default().push(a.mbid.clone());
            }
        }
    }
    drop(artist_urls);
    for line in table("l_release_group_url")? {
        let f: Vec<&str> = line.splitn(5, '\t').collect();
        if f.len() < 4 {
            continue;
        }
        if let (Some(g), Some(id)) = (groups.get_mut(&(number(f[2]) as u32)), album_urls.get(&(number(f[3]) as u32))) {
            g.own_spotify.get_or_insert_with(|| id.clone());
        }
    }
    for line in table("l_release_url")? {
        let f: Vec<&str> = line.splitn(5, '\t').collect();
        if f.len() < 4 {
            continue;
        }
        let release = number(f[2]) as u32;
        let (Some(&(group, true)), Some(id)) = (releases.get(&release), album_urls.get(&(number(f[3]) as u32))) else {
            continue;
        };
        let date = dated.get(&release).cloned().unwrap_or_default();
        if let Some(g) = groups.get_mut(&group) {
            if g.release_spotify.as_ref().is_none_or(|(best, _)| earlier(&date, best)) {
                g.release_spotify = Some((date, id.clone()));
            }
        }
    }
    drop(album_urls);
    drop(releases);
    drop(dated);

    // the discographies (0096, 2): every artist credited on a group kept
    let mut by_artist: HashMap<u32, Vec<u32>> = HashMap::new();
    for (&id, g) in &groups {
        if !g.harvested() || g.chosen.is_none() {
            continue;
        }
        for artist in credited.get(&g.credit).map(Vec::as_slice).unwrap_or(&[]) {
            if artists.contains_key(artist) {
                by_artist.entry(*artist).or_default().push(id);
            }
        }
    }
    drop(credited);
    let mut video: HashSet<String> = HashSet::new();
    for line in table("medium_format")? {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() >= 2 && crate::releases::VIDEO_FORMATS.iter().any(|v| f[1].contains(v)) {
            video.insert(f[0].to_string());
        }
    }

    let dir = out.join(build);
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let mut manifest: Vec<String> = Vec::new();
    let mut files = 0;
    let mut bytes = 0u64;
    let mut write = |path: &Path, text: &str| -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        let file = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut gz = flate2::write::GzEncoder::new(file, flate2::Compression::best());
        gz.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
        gz.finish().map_err(|e| e.to_string())?;
        files += 1;
        bytes += std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
        Ok(())
    };
    let object = |entries: Vec<(String, String)>| {
        let inner: Vec<String> = entries.into_iter().map(|(k, v)| format!("{}:{v}", Value::String(k))).collect();
        format!("{{{}}}", inner.join(","))
    };

    // in passes over the artists by their MBID's first character, a
    // bucket whole in one pass: the tracks of every discography at once
    // outgrow a hosted runner's memory
    let discographies = by_artist.len();
    for pass in 0..DISCOGRAPHY_PASSES {
        say(&format!("tracks, pass {} of {DISCOGRAPHY_PASSES}", pass + 1));
        let of_pass = |artist: &u32| {
            let first = artists[artist].mbid.chars().next().and_then(|c| c.to_digit(16)).unwrap_or(0) as usize;
            first * DISCOGRAPHY_PASSES / 16 == pass
        };
        let chosen: HashSet<u32> = by_artist
            .iter()
            .filter(|(artist, _)| of_pass(artist))
            .flat_map(|(_, ids)| ids.iter())
            .filter_map(|g| groups[g].chosen.as_ref().map(|(_, r)| *r))
            .collect();
        // medium → (release, position)
        let mut media: HashMap<u32, (u32, u32)> = HashMap::new();
        for line in table("medium")? {
            let f: Vec<&str> = line.splitn(6, '\t').collect();
            if f.len() >= 4 && chosen.contains(&(number(f[1]) as u32)) && !video.contains(f[3]) {
                media.insert(number(f[0]) as u32, (number(f[1]) as u32, number(f[2]) as u32));
            }
        }
        drop(chosen);
        // medium → its tracks (position, title, recording)
        let mut tracks: HashMap<u32, Vec<(u32, String, u32)>> = HashMap::new();
        let mut recordings: HashMap<u32, u128> = HashMap::new();
        for line in table("track")? {
            let f: Vec<&str> = line.splitn(8, '\t').collect();
            if f.len() < 7 {
                continue;
            }
            let medium = number(f[3]) as u32;
            if !media.contains_key(&medium) {
                continue;
            }
            let recording = number(f[2]) as u32;
            recordings.insert(recording, 0);
            tracks.entry(medium).or_default().push((number(f[4]) as u32, field(f[6]).unwrap_or_default(), recording));
        }
        for line in table("recording")? {
            let f: Vec<&str> = line.splitn(3, '\t').collect();
            if f.len() >= 2 {
                if let Some(gid) = recordings.get_mut(&(number(f[0]) as u32)) {
                    *gid = uuid(f[1]);
                }
            }
        }
        // release → its media in order: a disc number only when several
        let mut discs: HashMap<u32, Vec<(u32, u32)>> = HashMap::new();
        for (&medium, &(release, position)) in &media {
            discs.entry(release).or_default().push((position, medium));
        }
        for list in discs.values_mut() {
            list.sort();
        }
        drop(media);

        // the discographies, as the harvest writes them
        let mut discography_buckets: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
        for (artist, ids) in by_artist.iter().filter(|(artist, _)| of_pass(artist)) {
            let mbid = artists[artist].mbid.clone();
            let mut list: Vec<crate::releases::Release> = Vec::new();
            for id in ids {
                let g = &groups[id];
                let Some((_, release)) = g.chosen else { continue };
                let media = discs.get(&release).map(Vec::as_slice).unwrap_or(&[]);
                let several = media.len() > 1;
                let mut own: Vec<crate::releases::Track> = Vec::new();
                for (index, (_, medium)) in media.iter().enumerate() {
                    for (n, title, recording) in tracks.get(medium).map(Vec::as_slice).unwrap_or(&[]) {
                        own.push(crate::releases::Track {
                            disc: several.then_some(index as u32 + 1),
                            n: *n,
                            title: title.clone(),
                            mbid: uuid_text(recordings.get(recording).copied().unwrap_or(0)),
                        });
                    }
                }
                list.push(crate::releases::Release {
                    mbid: g.gid.clone(),
                    title: g.title.clone(),
                    kind: match g.kind {
                        1 => "album",
                        3 => "ep",
                        _ => "single",
                    }
                    .to_string(),
                    date: g.first.clone(),
                    spotify: g.own_spotify.clone().or_else(|| g.release_spotify.as_ref().map(|(_, id)| id.clone())),
                    by_hand: false,
                    tracks: own,
                });
            }
            crate::releases::sort(&mut list);
            let text = serde_json::to_string(&list).map_err(|e| e.to_string())?;
            manifest.push(format!("discography\t{mbid}\t{:016x}", fnv64(&text)));
            discography_buckets.entry(artist_bucket(&mbid).to_string()).or_default().push((mbid, text));
        }
        drop(tracks);
        drop(recordings);
        drop(discs);
        for (bucket, mut entries) in discography_buckets {
            entries.sort();
            write(&dir.join("discography").join(format!("{bucket}.json.gz")), &object(entries))?;
        }
    }
    drop(by_artist);
    drop(groups);
    say("writing");

    say("areas");
    let countries = Countries::read(dump)?;
    let wanted: HashSet<u32> = artists.values().map(|a| a.begin_area).filter(|&a| a != 0).collect();
    let mut area_names: HashMap<u32, String> = HashMap::new();
    for line in table("area")? {
        let f: Vec<&str> = line.splitn(4, '\t').collect();
        let id = number(f[0]) as u32;
        if f.len() >= 3 && wanted.contains(&id) {
            area_names.insert(id, field(f[2]).unwrap_or_default());
        }
    }

    say("artists and names");
    let mut artist_buckets: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    let mut names: BTreeMap<String, Vec<(f32, Value)>> = BTreeMap::new();
    let mut ids: Vec<&u32> = artists.keys().collect();
    ids.sort_by(|a, b| artists[a].mbid.cmp(&artists[b].mbid));
    for id in ids {
        let a = &artists[id];
        let country = countries.of(a.area);
        let mut body = Map::new();
        body.insert("id".into(), json!(a.mbid));
        body.insert("name".into(), json!(a.name));
        body.insert("sort-name".into(), json!(a.sort));
        if let Some(kind) = &a.kind {
            body.insert("type".into(), json!(kind));
        }
        if !a.disambiguation.is_empty() {
            body.insert("disambiguation".into(), json!(a.disambiguation));
        }
        if !country.is_empty() {
            body.insert("country".into(), json!(country.to_uppercase()));
        }
        if let Some(name) = area_names.get(&a.begin_area) {
            body.insert("begin-area".into(), json!({ "name": name }));
        }
        let mut life = json!({ "ended": a.ended });
        if let Some(begin) = &a.begin {
            life["begin"] = json!(begin);
        }
        if let Some(end) = &a.end {
            life["end"] = json!(end);
        }
        body.insert("life-span".into(), life);
        if !a.aliases.is_empty() {
            body.insert("aliases".into(), Value::Array(a.aliases.clone()));
        }
        let mut relations = a.relations.clone();
        for id in &a.spotify {
            relations.push(json!({
                "type": "free streaming",
                "url": { "resource": format!("https://open.spotify.com/artist/{id}") },
            }));
        }
        if !relations.is_empty() {
            body.insert("relations".into(), Value::Array(relations));
        }
        let text = Value::Object(body).to_string();
        manifest.push(format!("artist\t{}\t{:016x}", a.mbid, fnv64(&text)));
        artist_buckets.entry(artist_bucket(&a.mbid).to_string()).or_default().push((a.mbid.clone(), text));

        // the names: what tells homonyms apart, the Spotify link, the fame
        let (max, reissued) = most.get(id).copied().unwrap_or((0, 0));
        let score = (crate::names::fame(max, reissued, a.links) * 10.0).round() / 10.0;
        let mut entry = json!({ "id": a.mbid, "name": a.name, "score": score });
        if !a.disambiguation.is_empty() {
            entry["disambiguation"] = json!(a.disambiguation);
        }
        if !country.is_empty() {
            entry["country"] = json!(country.to_uppercase());
        }
        if let Some(year) = a.begin.as_deref().and_then(|b| b.get(..4)) {
            entry["year"] = json!(year);
        }
        if let Some(kind) = &a.kind {
            entry["type"] = json!(kind);
        }
        if let Some(id) = a.spotify.first() {
            entry["spotify"] = json!(id);
        }
        let keys: HashSet<String> = std::iter::once(&a.name)
            .chain(std::iter::once(&a.sort))
            .chain(a.alias_names.iter())
            .filter_map(|n| name_key(n))
            .collect();
        // the name without its leading article too — Les Frères Misère
        // for "Frères Misère" —, behind every artist really named so
        let bare: HashSet<String> = std::iter::once(&a.name)
            .chain(a.alias_names.iter())
            .filter_map(|n| without_article(n))
            .filter_map(|n| name_key(&n))
            .filter(|k| !keys.contains(k))
            .collect();
        for key in keys {
            names.entry(key).or_default().push((score, entry.clone()));
        }
        for key in bare {
            names.entry(key).or_default().push((score - BARE, entry.clone()));
        }
    }
    let artists_count = artists.len();
    let mbid_of: HashMap<u32, String> = artists.iter().map(|(&id, a)| (id, a.mbid.clone())).collect();
    drop(artists);
    for (bucket, entries) in artist_buckets {
        write(&dir.join("artist").join(format!("{bucket}.json.gz")), &object(entries))?;
    }
    let names_count = names.len();
    let mut name_buckets: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for (key, mut entries) in names {
        // the best known first: a homonym is drawn in that order
        entries.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1["id"].as_str().cmp(&b.1["id"].as_str())));
        let text = Value::Array(entries.into_iter().map(|(_, e)| e).collect()).to_string();
        manifest.push(format!("name\t{key}\t{:016x}", fnv64(&text)));
        name_buckets.entry(name_bucket(&key)).or_default().push((key, text));
    }
    for (bucket, entries) in name_buckets {
        write(&dir.join("name").join(format!("{bucket}.json.gz")), &object(entries))?;
    }
    let spotify_count = spotify.len();
    let mut spotify_buckets: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for (id, mbids) in spotify {
        let text = json!(mbids).to_string();
        manifest.push(format!("spotify\t{id}\t{:016x}", fnv64(&text)));
        spotify_buckets.entry(spotify_bucket(&id)).or_default().push((id, text));
    }
    for (bucket, entries) in spotify_buckets {
        write(&dir.join("spotify").join(format!("{bucket}.json.gz")), &object(entries))?;
    }
    manifest.sort();
    write(&dir.join("manifest.tsv.gz"), &format!("{MANIFEST} {build}\n{}\n", manifest.join("\n")))?;

    // what changed since the previous build (0091 §5)
    let mut changed_count = None;
    if let Some(previous) = previous {
        say("changes");
        let (from, before) = read_manifest(previous)?;
        let mut changed: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut now: HashSet<(&str, &str)> = HashSet::new();
        for line in &manifest {
            let f: Vec<&str> = line.split('\t').collect();
            now.insert((f[0], f[1]));
            if before.get(&(f[0].to_string(), f[1].to_string())).map(String::as_str) != Some(f[2]) {
                changed.entry(f[0].to_string()).or_default().push(f[1].to_string());
            }
        }
        let mut removed: HashSet<String> = HashSet::new();
        for (kind, key) in before.keys() {
            if !now.contains(&(kind.as_str(), key.as_str())) {
                if kind == "artist" {
                    removed.insert(key.clone());
                } else {
                    changed.entry(kind.clone()).or_default().push(key.clone());
                }
            }
        }
        // an artist gone: merged into another, whose MBID it now answers to
        let mut gone: BTreeMap<String, Value> = removed.iter().map(|k| (k.clone(), Value::Null)).collect();
        for line in table("artist_gid_redirect")? {
            let f: Vec<&str> = line.splitn(3, '\t').collect();
            if f.len() >= 2 && removed.contains(f[0]) {
                if let Some(mbid) = mbid_of.get(&(number(f[1]) as u32)) {
                    gone.insert(f[0].to_string(), json!(mbid));
                }
            }
        }
        changed_count = Some(changed.values().map(Vec::len).sum::<usize>() + gone.len());
        let text = json!({ "from": from, "to": build, "changed": changed, "gone": gone }).to_string();
        let path = out.join("changes").join(format!("{build}.json"));
        std::fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
        std::fs::write(&path, text + "\n").map_err(|e| format!("{}: {e}", path.display()))?;
    }

    // latest.json: this build first, the one before kept (0093 §2)
    let latest = out.join("latest.json");
    let mut builds: Vec<String> = std::fs::read_to_string(&latest)
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v["builds"].as_array().cloned())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|b| b.as_str().map(String::from))
        .filter(|b| b != build)
        .collect();
    builds.insert(0, build.to_string());
    builds.truncate(2);
    let text = json!({ "build": build, "builds": builds }).to_string();
    std::fs::write(&latest, text + "\n").map_err(|e| format!("{}: {e}", latest.display()))?;

    Ok(Built {
        artists: artists_count,
        names: names_count,
        spotify: spotify_count,
        discographies,
        files,
        bytes,
        changed: changed_count,
    })
}

/// The first line of a manifest, before the build's name.
const MANIFEST: &str = "# forkstify mb";

/// A previous build's manifest: its build's name, and each key's hash.
fn read_manifest(path: &Path) -> Result<(String, HashMap<(String, String), String>), String> {
    let file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut text = String::new();
    flate2::read::GzDecoder::new(file).read_to_string(&mut text).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut lines = text.lines();
    let build = lines
        .next()
        .and_then(|head| head.strip_prefix(MANIFEST))
        .map(|b| b.trim().to_string())
        .ok_or_else(|| format!("{}: not a manifest of the hub's files", path.display()))?;
    let mut keys = HashMap::new();
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() == 3 {
            keys.insert((f[0].to_string(), f[1].to_string()), f[2].to_string());
        }
    }
    Ok((build, keys))
}

/// `forkstify mb [catalog] [--out <dir>] [--build <name>]`: the hub's
/// files built from the maintainer's dump, the catalog's cards kept
/// whatever their records. The build is named by the dump's date
/// (`mbdump-<date>.tar.bz2` beside the tables) unless given.
pub fn run(catalog: &crate::catalog::Catalog, out: &Path, build: Option<String>, previous: Option<&Path>) -> Result<(), String> {
    let root = crate::profile::shared_cache().join("mbdump");
    let dump = root.join("mbdump");
    if !dump.join("artist").exists() {
        return Err(format!("no MusicBrainz dump in {}", dump.display()));
    }
    let build = match build {
        Some(build) => build,
        None => std::fs::read_dir(&root)
            .map_err(|e| e.to_string())?
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .filter_map(|n| n.strip_prefix("mbdump-")?.strip_suffix(".tar.bz2").map(String::from))
            .max()
            .ok_or("no mbdump-<date>.tar.bz2 to name the build by: --build <name>")?,
    };
    let cards: HashSet<String> = catalog.cards.values().filter_map(|c| c.mbid.clone()).collect();
    println!("Building the hub's MusicBrainz files, build {build}, from {}", dump.display());
    let built = self::build(&dump, &cards, out, &build, previous)?;
    println!(
        "✓ {} artists, {} name keys, {} Spotify ids, {} discographies — {} files, {:.1} MB, in {}",
        built.artists,
        built.names,
        built.spotify,
        built.discographies,
        built.files,
        built.bytes as f64 / 1e6,
        out.join(&build).display()
    );
    if let Some(changed) = built.changed {
        println!("  {changed} keys changed since the previous build — {}", out.join("changes").join(format!("{build}.json")).display());
    }
    Ok(())
}

// --- read by the app ---

/// forkstify's own hub, whose files every profile reads by default.
pub const DEFAULT_FILES: &str = "https://hub.forkstify.app/mb/";

/// A failed `latest.json` is asked again after this long.
const RETRY: std::time::Duration = std::time::Duration::from_secs(600);

/// A build known is checked against `latest.json` again after this long:
/// a session open for days follows the builds.
const RECHECK: std::time::Duration = std::time::Duration::from_secs(3600);

/// Why nothing came, when the files did not answer (0096, 5).
pub const OFF: &str = "the MusicBrainz files are turned off ([musicbrainz] files = \"off\")";
pub const UNREACHABLE: &str = "the hub's MusicBrainz files cannot be reached — try again later";

/// The listener asks: a hub that did not answer is tried at once, without
/// waiting for `RETRY`.
pub fn try_again() {
    if let Some(reader) = READER.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        reader.failed = None;
    }
}

/// The buckets kept in memory, before they are forgotten all at once.
const KEPT: usize = 512;

/// The files' address (0093 §4): `[musicbrainz] files`, else the
/// profile's hub's `/mb/`, else forkstify's. None when turned `off`.
pub fn address() -> Option<String> {
    let text = std::fs::read_to_string(crate::profile::config_dir().join("config.toml")).unwrap_or_default();
    let set = toml::from_str::<crate::config::Config>(&text).map(|c| c.musicbrainz.files).unwrap_or_default();
    let set = set.trim();
    if set == "off" {
        return None;
    }
    let base = if !set.is_empty() {
        set.to_string()
    } else if let crate::store::Store::Hub { address } = crate::store::active() {
        format!("{address}/mb/")
    } else {
        DEFAULT_FILES.to_string()
    };
    Some(if base.ends_with('/') { base } else { format!("{base}/") })
}

#[derive(Default)]
struct Reader {
    base: String,
    /// The current build; None while unknown.
    build: Option<String>,
    /// When it was read.
    read: Option<std::time::Instant>,
    /// The last build read, kept while `build` is read again.
    build_seen: Option<String>,
    /// When `latest.json` last failed: the files are not asked until RETRY.
    failed: Option<std::time::Instant>,
    buckets: HashMap<String, std::sync::Arc<Map<String, Value>>>,
}

static READER: std::sync::Mutex<Option<Reader>> = std::sync::Mutex::new(None);

fn fetch(url: &str) -> Option<Vec<u8>> {
    let response = ureq::get(url)
        .set("User-Agent", crate::generate::AGENT)
        .timeout(std::time::Duration::from_secs(10))
        .call()
        .ok()?;
    let mut bytes = Vec::new();
    std::io::Read::read_to_end(&mut response.into_reader().take(32 << 20), &mut bytes).ok()?;
    Some(bytes)
}


/// A bucket of the current build: `Some` of its keys when the files
/// answered — an absent bucket is an empty one —, None when they did not.
fn bucket(kind: &str, name: &str) -> Result<std::sync::Arc<Map<String, Value>>, String> {
    let base = address().ok_or(OFF)?;
    let mut guard = READER.lock().unwrap_or_else(|e| e.into_inner());
    let reader = guard.get_or_insert_with(Reader::default);
    if reader.base != base {
        *reader = Reader { base: base.clone(), ..Reader::default() };
    }
    if reader.failed.is_some_and(|at| at.elapsed() < RETRY) {
        return Err(UNREACHABLE.to_string());
    }
    if reader.read.is_some_and(|at| at.elapsed() >= RECHECK) {
        reader.build = None;
    }
    if reader.build.is_none() {
        let latest = fetch(&format!("{base}latest.json"))
            .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
            .and_then(|v| v["build"].as_str().map(String::from));
        match latest {
            Some(build) => {
                if reader.build_seen.as_deref() != Some(build.as_str()) {
                    reader.buckets.clear();
                }
                reader.build_seen = Some(build.clone());
                reader.build = Some(build);
                reader.read = Some(std::time::Instant::now());
                reader.failed = None;
            }
            None => {
                reader.failed = Some(std::time::Instant::now());
                return Err(UNREACHABLE.to_string());
            }
        }
    }
    let path = format!("{}/{kind}/{name}.json.gz", reader.build.as_deref().unwrap_or_default());
    if let Some(kept) = reader.buckets.get(&path) {
        return Ok(kept.clone());
    }
    let url = format!("{base}{path}");
    let map = match ureq::get(&url).set("User-Agent", crate::generate::AGENT).timeout(std::time::Duration::from_secs(10)).call() {
        Ok(response) => {
            let mut gz = flate2::read::GzDecoder::new(response.into_reader().take(32 << 20));
            let mut text = String::new();
            gz.read_to_string(&mut text).map_err(|_| UNREACHABLE.to_string())?;
            serde_json::from_str::<Map<String, Value>>(&text).map_err(|_| UNREACHABLE.to_string())?
        }
        // a bucket nobody fell into is not written
        Err(ureq::Error::Status(404, _)) => Map::new(),
        Err(_) => {
            // the build may have gone: read latest.json again next time
            reader.build = None;
            return Err(UNREACHABLE.to_string());
        }
    };
    if reader.buckets.len() >= KEPT {
        reader.buckets.clear();
    }
    let map = std::sync::Arc::new(map);
    reader.buckets.insert(path, map.clone());
    Ok(map)
}

/// The build the files serve now, once they have been read.
pub fn current_build() -> Option<String> {
    READER.lock().ok()?.as_ref()?.build_seen.clone()
}

/// The artist, in the shape of MusicBrainz's `artist/<mbid>` with its
/// relations and aliases: `Ok(None)` when the files do not hold it.
pub fn artist(mbid: &str) -> Result<Option<Value>, String> {
    Ok(bucket("artist", artist_bucket(mbid))?.get(mbid).cloned())
}

/// The MBIDs MusicBrainz links a Spotify artist id to; empty when none.
pub fn linked(spotify: &str) -> Result<Vec<String>, String> {
    let map = bucket("spotify", &spotify_bucket(spotify))?;
    Ok(map
        .get(spotify)
        .and_then(Value::as_array)
        .map(|ids| ids.iter().filter_map(|id| id.as_str().map(String::from)).collect())
        .unwrap_or_default())
}

/// The artists a name stands for — `id`, `name`, `disambiguation`,
/// `country`, `year`, `type`, `spotify`, `score` —, the most known first;
/// empty when none.
pub fn named(name: &str) -> Result<Vec<Value>, String> {
    let Some(key) = name_key(name) else { return Ok(Vec::new()) };
    let map = bucket("name", &name_bucket(&key))?;
    Ok(map.get(&key).and_then(Value::as_array).cloned().unwrap_or_default())
}

/// An artist's releases as the harvest keeps them — written for every
/// artist with a release kept (0096, 2): `Ok(None)` when it has none.
pub fn discography(mbid: &str) -> Result<Option<Vec<crate::releases::Release>>, String> {
    let Some(value) = bucket("discography", artist_bucket(mbid))?.get(mbid).cloned() else { return Ok(None) };
    serde_json::from_value(value).map(Some).map_err(|e| format!("a discography in the files does not read ({e})"))
}

/// `forkstify mb --look <name> [--spotify <id>]`: the card that would
/// be born and its discography, written nowhere — the files checked from
/// the app's side.
pub fn look(catalog: &crate::catalog::Catalog, name: &str, spotify: Option<&str>) -> Result<(), String> {
    println!("files: {}", address().unwrap_or_else(|| "off".into()));
    let started = std::time::Instant::now();
    let known = crate::generate::Known::of(catalog);
    let draft = crate::generate::draft(&crate::generate::slugify(name), Some(name), None, spotify, &known, None)?;
    println!("{}", draft.toml.trim_end());
    for caveat in &draft.caveats {
        println!("! {caveat}");
    }
    println!("— {} in {:.1} s", draft.mbid, started.elapsed().as_secs_f64());
    let started = std::time::Instant::now();
    let discography = crate::releases::harvest(&draft.mbid)?;
    for release in &discography.releases {
        let spotify = if release.spotify.is_some() { " · spotify" } else { "" };
        println!("  {} {} ({}, {} tracks{spotify})", release.date, release.title, release.kind, release.tracks.len());
    }
    let projects = crate::releases::projects_of(&discography);
    if !projects.is_empty() {
        println!("  with {}", projects.join(", "));
    }
    println!("— {} release(s) in {:.1} s", discography.releases.len(), started.elapsed().as_secs_f64());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_keyed_as_a_card_is_matched() {
        assert_eq!(name_key("The Cure").as_deref(), Some("cure"));
        assert_eq!(name_key("Destiny's Child"), name_key("destinys child"));
        assert_eq!(name_key("Simon & Garfunkel"), name_key("Simon and Garfunkel"));
        assert_eq!(name_key("Motörhead").as_deref(), Some("motorhead"));
    }

    #[test]
    fn a_name_in_another_script_keeps_its_letters() {
        assert_eq!(name_key("Молчат Дома").as_deref(), Some("молчатдома"));
        assert_eq!(name_key("DJ Молот").as_deref(), Some("djмолот"));
        assert_eq!(name_key("!!!"), None);
        assert_eq!(without_article("Les Frères Misère").as_deref(), Some("Frères Misère"));
        assert_eq!(without_article("L’Impératrice").as_deref(), Some("Impératrice"));
        assert_eq!(without_article("La"), None);
        assert_eq!(without_article("Lady Gaga"), None);
        assert_eq!(without_article("Ana Moura"), None);
    }

    #[test]
    fn buckets_are_stable() {
        assert_eq!(artist_bucket("8538e728-ca0b-4321-b7e5-cff6565dd4c0"), "8538");
        assert_eq!(spotify_bucket("4QtHE540B0R3NREWskQJcA").len(), 3);
        // FNV-1a of "cure": the app and the build must agree for good
        assert_eq!(fnv32(""), 0x811c_9dc5);
        assert_eq!(fnv32("a"), 0xe40c_292c);
        assert_eq!(name_bucket("cure").len(), 4);
    }

    /// Every table the build opens is one the workflow takes out.
    #[test]
    fn the_tables_read_are_listed() {
        let source = include_str!("mb.rs");
        for part in source.split("table(\"").skip(1) {
            let name = part.split('"').next().unwrap();
            assert!(TABLES.contains(&name), "{name} is read but not in TABLES");
        }
        for name in ["release_country", "release_unknown_country", "link", "l_area_area", "iso_3166_1"] {
            assert!(TABLES.contains(&name), "{name}");
        }
    }

    /// The harvest's rule (0027, 0029, 0064), the files' alone since 0096:
    /// soundtracks kept, compilations and lives not, a remix record kept
    /// on an album or an EP, never as a single. Secondary types: 1
    /// compilation, 2 soundtrack, 6 live, 7 remix.
    #[test]
    fn soundtracks_and_remix_records_are_kept_compilations_lives_and_remix_singles_are_not() {
        let group = |kind: u8, secondary: &[u8]| Group { kind, secondary: secondary.to_vec(), ..Group::default() };
        assert!(group(1, &[]).harvested());
        assert!(group(2, &[]).harvested());
        assert!(group(1, &[2]).harvested());
        assert!(group(1, &[7]).harvested());
        assert!(group(3, &[7]).harvested());
        assert!(!group(2, &[7]).harvested());
        assert!(!group(1, &[6]).harvested());
        assert!(!group(1, &[1, 2]).harvested());
    }

    #[test]
    fn a_precise_date_comes_before_a_bare_year() {
        assert!(sooner("1997-05-21", "1997"));
        assert!(sooner("1996", "1997-01-01"));
        assert!(sooner("1997", ""));
        assert!(earlier("1997", "1997-05-21"), "the edition is chosen as the API harvest does");
    }

    #[test]
    fn a_dump_field_unescapes() {
        assert_eq!(field("\\N"), None);
        assert_eq!(field("a\\tb\\\\c").as_deref(), Some("a\tb\\c"));
        let f = ["x", "1967", "3", "\\N"];
        assert_eq!(date(&f, 1).as_deref(), Some("1967-03"));
    }
}

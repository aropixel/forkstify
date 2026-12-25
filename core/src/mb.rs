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

/// What a build wrote.
pub struct Built {
    pub artists: usize,
    pub names: usize,
    pub spotify: usize,
    pub files: usize,
    pub bytes: u64,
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
}

/// Build the files of `build` from the dump's tables in `dump` into
/// `out/<build>/`, then name it in `out/latest.json`. The artists kept:
/// those credited on a record the harvest keeps (album, EP or single
/// with an official release; no secondary type but soundtrack, or remix
/// on an album or an EP — 0029, 0064), and the cards' (`cards`, MBIDs).
pub fn build(dump: &Path, cards: &HashSet<String>, out: &Path, build: &str) -> Result<Built, String> {
    let table = |name: &str| rows(&dump.join(name));
    let say = |what: &str| println!("  {what}");

    say("release groups");
    // id → (artist credit, primary type)
    let mut groups: HashMap<u32, (u32, u8)> = HashMap::new();
    for line in table("release_group")? {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 5 {
            continue;
        }
        let kind: u8 = match f[4] {
            "1" => 1,
            "2" => 2,
            "3" => 3,
            _ => continue,
        };
        groups.insert(number(f[0]) as u32, (number(f[3]) as u32, kind));
    }
    for line in table("release_group_secondary_type_join")? {
        let f: Vec<&str> = line.split('\t').collect();
        let id = number(f[0]) as u32;
        let Some(&(_, kind)) = groups.get(&id) else { continue };
        // 2 soundtrack; 7 remix, on an album (1) or an EP (3)
        let kept = match f.get(1).copied() {
            Some("2") => true,
            Some("7") => kind != 2,
            _ => false,
        };
        if !kept {
            groups.remove(&id);
        }
    }
    say("official releases");
    let mut credits: HashSet<u32> = HashSet::new();
    for line in table("release")? {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() >= 6 && f[5] == "1" {
            if let Some(&(credit, _)) = groups.get(&(number(f[4]) as u32)) {
                credits.insert(credit);
            }
        }
    }
    drop(groups);
    let mut kept: HashSet<u32> = HashSet::new();
    for line in table("artist_credit_name")? {
        let f: Vec<&str> = line.splitn(4, '\t').collect();
        if f.len() >= 3 && credits.contains(&(number(f[0]) as u32)) {
            kept.insert(number(f[2]) as u32);
        }
    }
    drop(credits);

    say("relations");
    let mut kinds: HashMap<String, String> = HashMap::new();
    for line in table("link_type")? {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() >= 7 && f[4] == "artist" && f[5] == "artist" {
            if crate::generate::relation_kind(f[6]).is_some() {
                kinds.insert(f[0].to_string(), f[6].to_string());
            }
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
        let card = cards.contains(f[1]);
        if card {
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

    say("Spotify links");
    let mut urls: HashMap<u32, String> = HashMap::new();
    for line in table("url")? {
        let f: Vec<&str> = line.splitn(4, '\t').collect();
        if let Some(id) = f.get(2).filter(|u| u.contains("open.spotify.com/artist/")).and_then(|u| crate::generate::parse_spotify_artist(u)) {
            urls.insert(number(f[0]) as u32, id);
        }
    }
    let mut spotify: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for line in table("l_artist_url")? {
        let f: Vec<&str> = line.splitn(5, '\t').collect();
        if f.len() < 4 {
            continue;
        }
        let (Some(id), Some(a)) = (urls.get(&(number(f[3]) as u32)), artists.get_mut(&(number(f[2]) as u32))) else {
            continue;
        };
        if !a.spotify.contains(id) {
            a.spotify.push(id.clone());
            spotify.entry(id.clone()).or_default().push(a.mbid.clone());
        }
    }
    drop(urls);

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

    say("writing");
    let dir = out.join(build);
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let mut manifest: Vec<String> = Vec::new();
    let mut artist_buckets: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    let mut names: BTreeMap<String, Vec<Value>> = BTreeMap::new();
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

        // the names: what tells homonyms apart, and the Spotify link
        let mut entry = json!({ "id": a.mbid, "name": a.name });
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
        for key in keys {
            names.entry(key).or_default().push(entry.clone());
        }
    }
    let artists_count = artists.len();
    drop(artists);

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
    for (bucket, entries) in artist_buckets {
        write(&dir.join("artist").join(format!("{bucket}.json.gz")), &object(entries))?;
    }
    let names_count = names.len();
    let mut name_buckets: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for (key, entries) in names {
        let text = Value::Array(entries).to_string();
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
    write(&dir.join("manifest.tsv.gz"), &(manifest.join("\n") + "\n"))?;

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

    Ok(Built { artists: artists_count, names: names_count, spotify: spotify_count, files, bytes })
}

/// `forkstify mb [catalog] [--out <dir>] [--build <name>]`: the hub's
/// files built from the maintainer's dump, the catalog's cards kept
/// whatever their records. The build is named by the dump's date
/// (`mbdump-<date>.tar.bz2` beside the tables) unless given.
pub fn run(catalog: &crate::catalog::Catalog, out: &Path, build: Option<String>) -> Result<(), String> {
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
    let built = self::build(&dump, &cards, out, &build)?;
    println!(
        "✓ {} artists, {} name keys, {} Spotify ids — {} files, {:.1} MB, in {}",
        built.artists,
        built.names,
        built.spotify,
        built.files,
        built.bytes as f64 / 1e6,
        out.join(&build).display()
    );
    Ok(())
}

// --- read by the app ---

/// forkstify's own hub, whose files every profile reads by default.
pub const DEFAULT_FILES: &str = "https://hub.forkstify.app/mb/";

/// A failed `latest.json` is asked again after this long.
const RETRY: std::time::Duration = std::time::Duration::from_secs(600);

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
fn bucket(kind: &str, name: &str) -> Option<std::sync::Arc<Map<String, Value>>> {
    let base = address()?;
    let mut guard = READER.lock().unwrap_or_else(|e| e.into_inner());
    let reader = guard.get_or_insert_with(Reader::default);
    if reader.base != base {
        *reader = Reader { base: base.clone(), ..Reader::default() };
    }
    if reader.failed.is_some_and(|at| at.elapsed() < RETRY) {
        return None;
    }
    if reader.build.is_none() {
        let latest = fetch(&format!("{base}latest.json"))
            .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
            .and_then(|v| v["build"].as_str().map(String::from));
        match latest {
            Some(build) => reader.build = Some(build),
            None => {
                reader.failed = Some(std::time::Instant::now());
                return None;
            }
        }
    }
    let path = format!("{}/{kind}/{name}.json.gz", reader.build.as_deref().unwrap_or_default());
    if let Some(kept) = reader.buckets.get(&path) {
        return Some(kept.clone());
    }
    let url = format!("{base}{path}");
    let map = match ureq::get(&url).set("User-Agent", crate::generate::AGENT).timeout(std::time::Duration::from_secs(10)).call() {
        Ok(response) => {
            let mut gz = flate2::read::GzDecoder::new(response.into_reader().take(32 << 20));
            let mut text = String::new();
            gz.read_to_string(&mut text).ok()?;
            serde_json::from_str::<Map<String, Value>>(&text).ok()?
        }
        // a bucket nobody fell into is not written
        Err(ureq::Error::Status(404, _)) => Map::new(),
        Err(_) => {
            // the build may have gone: read latest.json again next time
            reader.build = None;
            return None;
        }
    };
    if reader.buckets.len() >= KEPT {
        reader.buckets.clear();
    }
    let map = std::sync::Arc::new(map);
    reader.buckets.insert(path, map.clone());
    Some(map)
}

/// The artist, in the shape of MusicBrainz's `artist/<mbid>` with its
/// relations and aliases; None when the files do not answer or do not
/// hold it.
pub fn artist(mbid: &str) -> Option<Value> {
    bucket("artist", artist_bucket(mbid))?.get(mbid).cloned()
}

/// The MBIDs MusicBrainz links a Spotify artist id to: `Some(empty)`
/// when the files answered without it, None when they did not answer.
pub fn linked(spotify: &str) -> Option<Vec<String>> {
    let map = bucket("spotify", &spotify_bucket(spotify))?;
    Some(
        map.get(spotify)
            .and_then(Value::as_array)
            .map(|ids| ids.iter().filter_map(|id| id.as_str().map(String::from)).collect())
            .unwrap_or_default(),
    )
}

/// The artists a name stands for — `id`, `name`, `disambiguation`,
/// `country`, `year`, `type`, `spotify` —: `Some(empty)` when the files
/// answered without it, None when they did not answer.
pub fn named(name: &str) -> Option<Vec<Value>> {
    let Some(key) = name_key(name) else { return Some(Vec::new()) };
    let map = bucket("name", &name_bucket(&key))?;
    Some(map.get(&key).and_then(Value::as_array).cloned().unwrap_or_default())
}

/// `forkstify mb --look <name> [--spotify <id>]`: the card that would
/// be born, written nowhere, and how many calls MusicBrainz's API took —
/// the files checked from the app's side.
pub fn look(catalog: &crate::catalog::Catalog, name: &str, spotify: Option<&str>) -> Result<(), String> {
    println!("files: {}", address().unwrap_or_else(|| "off".into()));
    let started = std::time::Instant::now();
    let known = crate::generate::Known::of(catalog);
    let draft = crate::generate::draft(&crate::generate::slugify(name), Some(name), None, spotify, &known)?;
    let calls = crate::generate::MB_CALLS.load(std::sync::atomic::Ordering::Relaxed);
    println!("{}", draft.toml.trim_end());
    for caveat in &draft.caveats {
        println!("! {caveat}");
    }
    println!("— {} in {:.1} s, {calls} call(s) to MusicBrainz's API", draft.mbid, started.elapsed().as_secs_f64());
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

    #[test]
    fn a_dump_field_unescapes() {
        assert_eq!(field("\\N"), None);
        assert_eq!(field("a\\tb\\\\c").as_deref(), Some("a\tb\\c"));
        let f = ["x", "1967", "3", "\\N"];
        assert_eq!(date(&f, 1).as_deref(), Some("1967-03"));
    }
}

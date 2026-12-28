//! **An artist's releases, from MusicBrainz** — the discography as catalog
//! material ([0027](../docs/decisions/0027-the-discography-is-catalog-material.md),
//! [0028](../docs/decisions/0028-the-discography-file-and-its-match.md),
//! [0029](../docs/decisions/0029-soundtracks-and-several-artists-in-a-discography.md)).
//!
//! `discography/<slug>.toml` says what exists: one `[[release]]` per release
//! group that is an album, an EP or a single, with no secondary type but
//! `Soundtrack` — or `Remix` on an album or an EP (0064) —, its tracks taken from the group's earliest official
//! release — a group with none (promos, bootlegs) is left out. MusicBrainz
//! data only — what plays it on Spotify is matched on
//! each machine, never written here (`discography.rs` keeps that cache).
//!
//! `forkstify discography [catalog]` harvests every card that has no file
//! yet, and commits by batches of 25. A card with nothing kept gets no
//! file, so the next harvest tries it again.
//!
//! Everything here blocks, at MusicBrainz's one request per second.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// Artists written per commit (0028 §2).
const BATCH: usize = 25;

/// A medium that is not a disc of music: the bonus DVD of a deluxe edition
/// is not part of the album.
pub(crate) const VIDEO_FORMATS: [&str; 4] = ["DVD", "Blu-ray", "VHS", "Video"];

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Track {
    /// Only on a release with more than one disc (0028 §1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disc: Option<u32>,
    pub n: u32,
    pub title: String,
    pub mbid: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Release {
    /// The release group's.
    pub mbid: String,
    pub title: String,
    /// `album`, `ep` or `single`.
    #[serde(rename = "type")]
    pub kind: String,
    /// The group's first release date, as precise as MusicBrainz has it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub date: String,
    /// A Spotify album id: MusicBrainz's link, or one pasted by hand
    /// (0059) — which a harvest never takes away (`keep_albums`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spotify: Option<String>,
    /// Added by hand (0101): a record the harvest leaves out — a
    /// compilation, a live — and never takes away (`keep_albums`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub by_hand: bool,
    #[serde(default)]
    pub tracks: Vec<Track>,
}

/// What a file says, as the player reads it: the releases. `artists` is
/// the harvest's business.
#[derive(Deserialize)]
struct File {
    #[serde(default)]
    release: Vec<Release>,
}

/// An artist's releases from the catalog — `None` when the card has no
/// file yet, or one that does not read.
pub fn read(catalog: &Path, slug: &str) -> Option<Vec<Release>> {
    parse(&std::fs::read_to_string(path_of(catalog, slug)).ok()?)
}

/// A file's releases, from its text — `None` when it does not read.
pub fn parse(text: &str) -> Option<Vec<Release>> {
    toml::from_str::<File>(text).ok().map(|f| f.release)
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Discography {
    /// The MusicBrainz artists gathered, `(mbid, name)`: the card's first,
    /// then its projects (0029 §2).
    pub artists: Vec<(String, String)>,
    pub releases: Vec<Release>,
}

pub fn path_of(catalog: &Path, slug: &str) -> PathBuf {
    catalog.join("discography").join(format!("{slug}.toml"))
}

/// The bands an artist is a member of whose name begins with the
/// artist's — *Michel Cloup Duo* for Michel Cloup (0029 §3). From an
/// `artist/{mbid}?inc=artist-rels` lookup.
pub(crate) fn projects(artist: &Value) -> Vec<(String, String)> {
    let own = crate::generate::fold_text(artist["name"].as_str().unwrap_or(""));
    if own.is_empty() {
        return Vec::new();
    }
    let mut found: Vec<(String, String)> = artist["relations"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or(&[])
        .iter()
        .filter(|r| r["type"].as_str() == Some("member of band") && r["direction"].as_str() == Some("forward"))
        .filter_map(|r| {
            let band = &r["artist"];
            let name = band["name"].as_str()?;
            let id = band["id"].as_str()?;
            let folded = crate::generate::fold_text(name);
            (folded != own && folded.starts_with(&own)).then(|| (id.to_string(), name.to_string()))
        })
        .collect();
    found.sort();
    found.dedup();
    found
}

/// `https://open.spotify.com/album/<id>?si=…` → `<id>`.
pub(crate) fn spotify_album(url: &str) -> Option<String> {
    let id = url.split("open.spotify.com/album/").nth(1)?;
    let id = id.split(['?', '/', '#']).next()?;
    crate::generate::is_spotify_id(id).then(|| id.to_string())
}

/// A date that sorts: an undated release after every dated one.
fn date_key(date: &str) -> (bool, &str) {
    (date.is_empty(), date)
}

/// What MusicBrainz says an artist released, their projects gathered,
/// read in the hub's files. `Err` is files that would not answer: nothing
/// is written, the next harvest tries again.
pub fn harvest(mbid: &str) -> Result<Discography, String> {
    // the hub's files alone (0096): the artist, its projects, their
    // discographies — every artist with a release kept is written there
    let Some(artist) = crate::mb::artist(mbid)? else { return Ok(Discography::default()) };
    let mut artists = vec![(mbid.to_string(), artist["name"].as_str().unwrap_or("").to_string())];
    artists.extend(projects(&artist));
    let mut releases: Vec<Release> = Vec::new();
    for (id, _) in &artists {
        for group in crate::mb::discography(id)?.unwrap_or_default() {
            if !releases.iter().any(|r| r.mbid == group.mbid) {
                releases.push(group);
            }
        }
    }
    sort(&mut releases);
    Ok(Discography { artists, releases })
}

/// 0027 §5: by date, then title — so two forks write the same lines.
pub(crate) fn sort(releases: &mut [Release]) {
    releases.sort_by(|a, b| {
        date_key(&a.date)
            .cmp(&date_key(&b.date))
            .then_with(|| a.title.cmp(&b.title))
            .then_with(|| a.mbid.cmp(&b.mbid))
    });
    for release in releases.iter_mut() {
        release.tracks.sort_by_key(|t| (t.disc, t.n));
    }
}

fn quoted(text: &str) -> String {
    toml::Value::String(text.to_string()).to_string()
}

/// The file's text, deterministic: a fixed field order, `artists` only
/// when projects are gathered (0029 §2), one track per line.
pub fn to_toml(discography: &Discography) -> String {
    let mut out = String::from("format = 1\n");
    if discography.artists.len() > 1 {
        out.push_str("artists = [\n");
        for (mbid, name) in &discography.artists {
            out.push_str(&format!("  {},  # {name}\n", quoted(mbid)));
        }
        out.push_str("]\n");
    }
    for release in &discography.releases {
        out.push('\n');
        out.push_str(&block(release));
    }
    out
}

/// One release's `[[release]]` table.
fn block(release: &Release) -> String {
    let mut out = String::from("[[release]]\n");
    out.push_str(&format!("mbid = {}\n", quoted(&release.mbid)));
    out.push_str(&format!("title = {}\n", quoted(&release.title)));
    out.push_str(&format!("type = {}\n", quoted(&release.kind)));
    if !release.date.is_empty() {
        out.push_str(&format!("date = {}\n", quoted(&release.date)));
    }
    if release.by_hand {
        out.push_str("by_hand = true\n");
    }
    if let Some(spotify) = &release.spotify {
        out.push_str(&format!("spotify = {}\n", quoted(spotify)));
    }
    out.push_str("tracks = [\n");
    for track in &release.tracks {
        let disc = track.disc.map(|d| format!("disc = {d}, ")).unwrap_or_default();
        out.push_str(&format!(
            "  {{ {disc}n = {}, title = {}, mbid = {} }},\n",
            track.n,
            quoted(&track.title),
            quoted(&track.mbid)
        ));
    }
    out.push_str("]\n");
    out
}

/// A file's text with one more release, where the order puts it (0027 §5)
/// and nothing else moved. `Err` when the file holds it already.
pub fn insert(text: &str, release: &Release) -> Result<String, String> {
    let held = parse(text).ok_or("the discography file does not read")?;
    if held.iter().any(|r| r.mbid == release.mbid) {
        return Err("it is already in the discography".into());
    }
    let key = |r: &Release| (r.date.is_empty(), r.date.clone(), r.title.clone(), r.mbid.clone());
    // the first release that goes after it: its table, by its rank
    let rank = held.iter().position(|r| key(r) > key(release)).unwrap_or(held.len());
    let mut at = 0;
    let mut seen = 0;
    for line in text.split_inclusive('\n') {
        if line.trim() == "[[release]]" {
            if seen == rank {
                return Ok(format!("{}{}\n{}", &text[..at], block(release), &text[at..]));
            }
            seen += 1;
        }
        at += line.len();
    }
    Ok(format!("{}\n\n{}", text.trim_end(), block(release)))
}

/// Write a file whole or not at all: a harvest cut mid-write must not
/// leave a half file the next one would take for done.
fn write(path: &Path, text: &str) -> Result<(), String> {
    std::fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    let partial = path.with_extension("toml.partial");
    std::fs::write(&partial, text).map_err(|e| e.to_string())?;
    std::fs::rename(&partial, path).map_err(|e| e.to_string())
}

/// Write an artist's discography into the catalog; the path, for the
/// commit that carries it.
pub fn write_file(catalog: &Path, slug: &str, discography: &Discography) -> Result<PathBuf, String> {
    let path = path_of(catalog, slug);
    write(&path, &to_toml(discography)).map_err(|e| format!("discography not written ({e})"))?;
    Ok(path)
}

/// A harvest written over an existing file keeps the Spotify albums the
/// file holds (0059 §4): MusicBrainz only fills an empty `spotify`, a
/// pasted one stays. Matched by the release group's MBID. The records
/// added by hand stay too (0101) — one the harvest now finds by itself is
/// the harvest's.
pub fn keep_albums(discography: &mut Discography, old: &[Release]) {
    for release in &mut discography.releases {
        if let Some(id) = old.iter().find(|o| o.mbid == release.mbid).and_then(|o| o.spotify.clone()) {
            release.spotify = Some(id);
        }
    }
    let missing: Vec<Release> =
        old.iter().filter(|o| o.by_hand && !discography.releases.iter().any(|r| r.mbid == o.mbid)).cloned().collect();
    if !missing.is_empty() {
        discography.releases.extend(missing);
        sort(&mut discography.releases);
    }
}

/// The names of the projects gathered beside the card's artist.
pub fn projects_of(discography: &Discography) -> Vec<String> {
    discography.artists.iter().skip(1).map(|(_, name)| name.clone()).collect()
}

/// `ad` on a card with no file yet (0029 §4), or a card's discography
/// asked for again (0064): the file, committed alone with `Forkstify:
/// discography`. `Ok(None)` when nothing is kept.
pub fn commit_one(catalog: &Path, slug: &str, discography: &Discography) -> Result<Option<usize>, String> {
    if discography.releases.is_empty() {
        return Ok(None);
    }
    let again = path_of(catalog, slug).exists();
    write_file(catalog, slug, discography)?;
    let projects = projects_of(discography);
    let with = if projects.is_empty() { String::new() } else { format!(" — with {}", projects.join(", ")) };
    let body = format!("- {slug} · {} release(s){with}", discography.releases.len());
    let subject = if again { format!("Harvest the discography of {slug} again") } else { format!("Add the discography of {slug}") };
    crate::sync::commit_folder(catalog, "discography", &subject, Some(&body), "discography")?;
    Ok(Some(discography.releases.len()))
}

/// One written file, as the commit's body lists it.
struct Written {
    slug: String,
    releases: usize,
    projects: Vec<String>,
}

fn commit(dir: &Path, batch: &[Written]) -> Result<(), String> {
    let subject = match batch {
        [one] => format!("Add the discography of {}", one.slug),
        _ => format!("Add the discographies of {} artists", batch.len()),
    };
    let body: Vec<String> = batch
        .iter()
        .map(|w| {
            let with = if w.projects.is_empty() { String::new() } else { format!(" — with {}", w.projects.join(", ")) };
            format!("- {} · {} release(s){with}", w.slug, w.releases)
        })
        .collect();
    crate::sync::commit_folder(dir, "discography", &subject, Some(&body.join("\n")), "discography").map(|_| ())
}

/// `forkstify discography [catalog] [--artist <slug>]…`: harvest every card
/// with no file yet, commit by batches. The cards named are harvested even
/// over their file (0064), keeping the Spotify albums it holds (0059 §4).
pub fn run(dir: &Path, only: &[String]) -> Result<(), String> {
    let catalog = crate::catalog::Catalog::load(dir).map_err(|e| e.to_string())?;
    // what an interrupted harvest wrote and did not commit: it is
    // skipped below as done, so it goes in first
    if crate::sync::commit_folder(dir, "discography", "Add the discographies left by an interrupted harvest", None, "discography")? {
        println!("✓ committed what an interrupted harvest had written");
    }
    let mut slugs: Vec<&String> = catalog
        .cards
        .keys()
        .filter(|slug| only.is_empty() || only.contains(slug))
        .filter(|slug| !only.is_empty() || !path_of(dir, slug).exists())
        .collect();
    slugs.sort();
    for wanted in only {
        if !catalog.cards.contains_key(wanted) {
            eprintln!("  ⏹ {wanted}: no such card");
        }
    }
    if only.is_empty() {
        println!("{} card(s) without a discography", slugs.len());
    } else {
        println!("{} card(s) to harvest", slugs.len());
    }

    let (mut batch, mut written, mut empty) = (Vec::new(), 0, 0);
    let mut stopped = None;
    for slug in slugs {
        let Some(mbid) = catalog.cards[slug].mbid.as_deref() else {
            println!("  ~ {slug}: no mbid");
            continue;
        };
        let old = read(dir, slug);
        let discography = match harvest(mbid) {
            Ok(mut d) => {
                if let Some(old) = &old {
                    keep_albums(&mut d, old);
                }
                d
            }
            Err(why) => {
                stopped = Some(why);
                break;
            }
        };
        if discography.releases.is_empty() {
            empty += 1;
            println!("  · {slug}: nothing kept — no file, tried again next time");
            continue;
        }
        write_file(dir, slug, &discography)?;
        // harvested again: the Spotify match is made anew on the new file
        if old.is_some() {
            crate::discography::forget_match(slug);
        }
        let projects = projects_of(&discography);
        let with = if projects.is_empty() { String::new() } else { format!(" — with {}", projects.join(", ")) };
        println!("  ✓ {slug}: {} release(s){with}", discography.releases.len());
        batch.push(Written { slug: slug.clone(), releases: discography.releases.len(), projects });
        written += 1;
        if batch.len() == BATCH {
            commit(dir, &batch)?;
            println!("  ✓ {} committed", batch.len());
            batch.clear();
        }
    }
    if !batch.is_empty() {
        commit(dir, &batch)?;
        println!("  ✓ {} committed", batch.len());
    }
    println!("✓ {written} discography(ies) written, {empty} artist(s) with nothing kept");
    match stopped {
        Some(why) => Err(format!("stopped — {why}; run it again to resume")),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_project_is_a_band_whose_name_begins_with_the_artists() {
        let artist = json!({ "name": "Michel Cloup", "relations": [
            { "type": "member of band", "direction": "forward", "artist": { "id": "duo", "name": "Michel Cloup Duo" } },
            { "type": "member of band", "direction": "forward", "artist": { "id": "dia", "name": "Diabologum" } },
            { "type": "member of band", "direction": "backward", "artist": { "id": "x", "name": "Michel Cloup Trio" } },
            { "type": "collaboration", "direction": "forward", "artist": { "id": "y", "name": "Michel Cloup & Friends" } },
        ]});
        assert_eq!(projects(&artist), [("duo".to_string(), "Michel Cloup Duo".to_string())]);
    }

    fn release(mbid: &str, title: &str, date: &str) -> Release {
        Release {
            mbid: mbid.into(),
            title: title.into(),
            kind: "album".into(),
            date: date.into(),
            spotify: None,
            by_hand: false,
            tracks: vec![
                Track { disc: Some(2), n: 1, title: "Dust of Ages".into(), mbid: "r3".into() },
                Track { disc: Some(1), n: 2, title: "Say \"Hi\"".into(), mbid: "r2".into() },
                Track { disc: Some(1), n: 1, title: "Theme".into(), mbid: "r1".into() },
            ],
        }
    }

    #[test]
    fn the_file_is_written_the_same_whatever_the_order_found() {
        let mut releases = vec![release("z", "Undated", ""), release("b", "Blinking Lights", "2005-04-26"), release("a", "Beautiful Freak", "1996")];
        sort(&mut releases);
        let discography = Discography {
            artists: vec![("m1".into(), "Eels".into()), ("m2".into(), "Eels Duo".into())],
            releases,
        };
        let text = to_toml(&discography);
        let mut shuffled = discography.releases.clone();
        shuffled.reverse();
        sort(&mut shuffled);
        assert_eq!(to_toml(&Discography { artists: discography.artists.clone(), releases: shuffled }), text);
        assert!(text.starts_with("format = 1\nartists = [\n  \"m1\",  # Eels\n  \"m2\",  # Eels Duo\n]\n"), "{text}");
        let titles: Vec<&str> = text.lines().filter(|l| l.starts_with("title = ")).collect();
        assert_eq!(titles, ["title = \"Beautiful Freak\"", "title = \"Blinking Lights\"", "title = \"Undated\""]);
        assert!(text.contains("  { disc = 1, n = 1, title = \"Theme\", mbid = \"r1\" },\n  { disc = 1, n = 2,"), "{text}");
        // and it reads back as TOML, quotes included
        let table: toml::Table = toml::from_str(&text).expect("valid TOML");
        assert_eq!(table["release"].as_array().unwrap().len(), 3);
    }

    /// `ad` on a card with no file: the file, alone in its commit, with
    /// the `discography` trailer — and nothing for an artist with nothing.
    #[test]
    fn a_discography_is_committed_alone() {
        let root = crate::git::tests::scratch("releases");
        let dir = root.join("catalog");
        crate::git::tests::seeded(&dir, &[("cards/eels.toml", "format = 1\n")]);
        // something else in progress stays out of the commit
        std::fs::write(dir.join("cards/eels.toml"), "format = 1\nname = \"Eels\"\n").unwrap();

        let nothing = Discography { artists: vec![("m1".into(), "Eels".into())], releases: Vec::new() };
        assert_eq!(commit_one(&dir, "eels", &nothing), Ok(None));
        assert!(!path_of(&dir, "eels").exists());

        let eels = Discography { artists: vec![("m1".into(), "Eels".into())], releases: vec![release("a", "Beautiful Freak", "1996")] };
        assert_eq!(commit_one(&dir, "eels", &eels), Ok(Some(1)));
        let repo = crate::git::open(&dir).unwrap();
        let head = repo.head().unwrap().peel_to_commit().unwrap();
        let message = head.message().unwrap().to_string();
        assert!(message.starts_with("Add the discography of eels"), "{message}");
        assert!(message.contains(&crate::sync::trailer("discography")), "{message}");
        let changed = crate::git::changes(&dir, &head.parent_id(0).unwrap().to_string(), Some("HEAD"), "").unwrap();
        assert_eq!(changed, vec![('A', "discography/eels.toml".to_string())]);
        assert!(crate::git::dirty(&dir, "cards"), "the card in progress stays out");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_harvest_keeps_the_albums_the_file_holds() {
        let mut pasted = release("a", "Baiser", "1997");
        pasted.spotify = Some("6ZXjvcWZlVuR3QffDcdjvh".into());
        let mut linked = release("b", "Boire", "1995");
        linked.spotify = Some("0000000000000000000001".into());
        let mut fresh = Discography { artists: Vec::new(), releases: vec![release("a", "Baiser", "1997"), release("b", "Boire", "1995"), release("c", "Brûle", "2001")] };
        fresh.releases[1].spotify = Some("0000000000000000000009".into());
        fresh.releases[2].spotify = Some("0000000000000000000003".into());
        keep_albums(&mut fresh, &[pasted, linked]);
        let ids: Vec<Option<&str>> = fresh.releases.iter().map(|r| r.spotify.as_deref()).collect();
        assert_eq!(ids, [Some("6ZXjvcWZlVuR3QffDcdjvh"), Some("0000000000000000000001"), Some("0000000000000000000003")]);
    }

    #[test]
    fn a_record_goes_in_at_its_date_and_nothing_else_moves() {
        let mut all = vec![release("a", "First", "1991"), release("c", "Last", "1999"), release("b", "Between", "1996")];
        sort(&mut all);
        let artists = vec![("m1".to_string(), "Eels".to_string()), ("m2".to_string(), "Eels Duo".to_string())];
        let whole = to_toml(&Discography { artists: artists.clone(), releases: all.clone() });
        for left_out in 0..3 {
            let mut others = all.clone();
            let one = others.remove(left_out);
            let text = to_toml(&Discography { artists: artists.clone(), releases: others });
            assert_eq!(insert(&text, &one).as_deref(), Ok(whole.as_str()), "release {left_out}");
            assert!(insert(&whole, &one).is_err(), "twice");
        }
        assert!(!whole.contains("by_hand"));
        assert!(block(&Release { by_hand: true, ..all[0].clone() }).contains("date = \"1991\"\nby_hand = true\ntracks"));
    }

    #[test]
    fn a_harvest_keeps_the_records_added_by_hand() {
        let by_hand = |mbid: &str, date: &str| Release { by_hand: true, ..release(mbid, "A record", date) };
        let mut fresh = Discography { artists: Vec::new(), releases: vec![release("a", "First", "1991"), release("c", "Last", "1999")] };
        // b by hand stays, in its place; c is the harvest's own by now; d,
        // which nobody added by hand, goes with the harvest
        keep_albums(&mut fresh, &[by_hand("b", "1996"), by_hand("c", "1999"), release("d", "Gone", "1995")]);
        let kept: Vec<(&str, bool)> = fresh.releases.iter().map(|r| (r.mbid.as_str(), r.by_hand)).collect();
        assert_eq!(kept, [("a", false), ("b", true), ("c", false)]);
    }

    #[test]
    fn a_written_file_reads_back() {
        let dir = std::env::temp_dir().join(format!("forkstify-read-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut freak = release("a", "Beautiful Freak", "1996");
        freak.spotify = Some("4LH4d3cOWNNsVw41Gqt2kv".into());
        let discography = Discography { artists: vec![("m1".into(), "Eels".into())], releases: vec![freak.clone()] };
        write_file(&dir, "eels", &discography).expect("written");
        let mut read_back = read(&dir, "eels").expect("read");
        sort(&mut read_back);
        let mut expected = vec![freak];
        sort(&mut expected);
        assert_eq!(read_back, expected);
        assert!(read(&dir, "nobody").is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn one_artist_alone_writes_no_artists_field() {
        let discography = Discography { artists: vec![("m1".into(), "Eels".into())], releases: vec![release("a", "A", "1996")] };
        assert!(!to_toml(&discography).contains("artists"));
    }
}

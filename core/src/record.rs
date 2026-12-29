//! **A record added by hand** ([0101](../docs/decisions/0101-a-record-added-by-hand.md)):
//! one the harvest leaves out — a compilation, a live —, named by its
//! MusicBrainz page. The hub's files do not hold it, so this is the one
//! place the application asks MusicBrainz's API (0096): three or four
//! calls, for one record, when the listener asks.

use crate::releases::{Discography, Release, Track, VIDEO_FORMATS};
use serde_json::Value;
use std::path::Path;
use std::time::Duration;

const API: &str = "https://musicbrainz.org/ws/2";
/// Tries of one call while MusicBrainz says it is busy, and the wait
/// between two — its rate is one call a second.
const TRIES: usize = 6;
const WAIT: Duration = Duration::from_secs(3);
const PACE: Duration = Duration::from_millis(1100);

const UNKNOWN: &str = "MusicBrainz has no such record";

/// What was pasted: a release group's page, or one of its editions'.
#[derive(Debug, Clone, PartialEq)]
pub enum Page {
    Group(String),
    Edition(String),
}

/// What comes back: the record, and the artist's discography when the
/// card had no file yet.
pub struct Found {
    pub release: Release,
    pub discography: Option<Discography>,
}

/// A record out of what was pasted: its MusicBrainz page, an edition's, or
/// a bare id, taken for the record's. An artist's page is none.
pub fn parse(text: &str) -> Option<Page> {
    let text = text.trim();
    let id_after = |kind: &str| {
        let id = text.split_once(kind)?.1.split(['/', '?', '#', ' ']).next()?;
        crate::generate::is_mbid(id).then(|| id.to_lowercase())
    };
    if crate::generate::is_mbid(text) {
        return Some(Page::Group(text.to_lowercase()));
    }
    id_after("musicbrainz.org/release-group/").map(Page::Group).or_else(|| id_after("musicbrainz.org/release/").map(Page::Edition))
}

/// The record of `page`, read on MusicBrainz, credited to the artist
/// `mbid` or to one of the projects its file at `path` gathers.
pub fn fetch(page: &Page, mbid: &str, path: &Path) -> Result<Found, String> {
    let (discography, artists) = match std::fs::read_to_string(path) {
        Ok(text) => (None, artists_of(&text, mbid)),
        Err(_) => {
            let d = crate::releases::harvest(mbid)?;
            let mut artists: Vec<String> = d.artists.iter().map(|(id, _)| id.clone()).collect();
            artists.push(mbid.to_string());
            (Some(d), artists)
        }
    };
    let id = match page {
        Page::Group(id) => id.clone(),
        Page::Edition(id) => {
            let edition = get(&format!("release/{id}?inc=release-groups&fmt=json"))?;
            edition["release-group"]["id"].as_str().ok_or(UNKNOWN)?.to_string()
        }
    };
    let group = get(&format!("release-group/{id}?inc=artist-credits+url-rels&fmt=json"))?;
    credited(&group, &artists)?;
    let id = group["id"].as_str().unwrap_or(&id);
    let editions = get(&format!("release?release-group={id}&status=official&inc=url-rels+media&limit=100&fmt=json"))?;
    let chosen = earliest(&editions).ok_or(NO_EDITION)?;
    let edition = get(&format!("release/{chosen}?inc=recordings&fmt=json"))?;
    Ok(Found { release: compose(&group, &editions, &edition)?, discography })
}

const NO_EDITION: &str = "MusicBrainz lists no official edition of it with its tracks";

/// The artists a file gathers (0029 §2): the card's, then its projects.
fn artists_of(text: &str, mbid: &str) -> Vec<String> {
    let mut artists = vec![mbid.to_string()];
    if let Some(list) = text.parse::<toml::Table>().ok().and_then(|t| t.get("artists").and_then(|a| a.as_array().cloned())) {
        artists.extend(list.iter().filter_map(|v| v.as_str().map(String::from)));
    }
    artists
}

fn list<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value[key].as_array().map(Vec::as_slice).unwrap_or(&[])
}

fn credited(group: &Value, artists: &[String]) -> Result<(), String> {
    let known = list(group, "artist-credit").iter().any(|c| c["artist"]["id"].as_str().is_some_and(|id| artists.iter().any(|a| a == id)));
    if known { Ok(()) } else { Err("MusicBrainz credits it to someone else".into()) }
}

/// The official editions, the earliest first, the undated last.
fn by_date(editions: &Value) -> Vec<&Value> {
    let mut all: Vec<&Value> = list(editions, "releases").iter().collect();
    all.sort_by_key(|r| {
        let date = r["date"].as_str().unwrap_or("");
        (date.is_empty(), date.to_string())
    });
    all
}

/// The earliest edition with a disc to listen to: a DVD dated "2001" sorts
/// before the CD of "2001-05", and has no track to give.
fn earliest(editions: &Value) -> Option<String> {
    let heard = |r: &&Value| r["media"].as_array().is_none_or(|discs| discs.iter().any(|m| !is_video(m)));
    by_date(editions).into_iter().find(heard).and_then(|r| r["id"].as_str()).map(String::from)
}

fn is_video(disc: &Value) -> bool {
    disc["format"].as_str().is_some_and(|f| VIDEO_FORMATS.iter().any(|v| f.contains(v)))
}

fn spotify_of(entity: &Value) -> Option<String> {
    list(entity, "relations").iter().find_map(|r| crate::releases::spotify_album(r["url"]["resource"].as_str()?))
}

/// The release as the harvest would have written it (0028 §1), marked as
/// added by hand.
fn compose(group: &Value, editions: &Value, edition: &Value) -> Result<Release, String> {
    let discs: Vec<&Value> = list(edition, "media")
        .iter()
        .filter(|m| !is_video(m))
        .collect();
    let mut tracks = Vec::new();
    for (i, disc) in discs.iter().enumerate() {
        for track in list(disc, "tracks") {
            let (Some(n), Some(title), Some(mbid)) = (track["position"].as_u64(), track["title"].as_str(), track["recording"]["id"].as_str())
            else {
                continue;
            };
            // a track before the first is no track of the format (from 1)
            if n > 0 {
                tracks.push(Track { disc: (discs.len() > 1).then_some(i as u32 + 1), n: n as u32, title: title.into(), mbid: mbid.into() });
            }
        }
    }
    if tracks.is_empty() {
        return Err(NO_EDITION.into());
    }
    Ok(Release {
        mbid: group["id"].as_str().ok_or(UNKNOWN)?.to_string(),
        title: group["title"].as_str().ok_or(UNKNOWN)?.to_string(),
        kind: match group["primary-type"].as_str() {
            Some("EP") => "ep",
            Some("Single") => "single",
            _ => "album",
        }
        .to_string(),
        date: group["first-release-date"].as_str().unwrap_or("").to_string(),
        spotify: spotify_of(group).or_else(|| by_date(editions).into_iter().find_map(spotify_of)),
        by_hand: true,
        tracks,
    })
}

/// One call, tried again while MusicBrainz is busy or slow to answer.
fn get(path: &str) -> Result<Value, String> {
    let mut why = "";
    for tried in 0..TRIES {
        std::thread::sleep(if tried == 0 { PACE } else { WAIT });
        match ureq::get(&format!("{API}/{path}")).set("User-Agent", crate::generate::AGENT).timeout(Duration::from_secs(20)).call() {
            Ok(answer) => match answer.into_json() {
                Ok(value) => return Ok(value),
                Err(_) => why = "MusicBrainz could not be reached",
            },
            Err(ureq::Error::Status(400 | 404, _)) => return Err(UNKNOWN.into()),
            Err(ureq::Error::Status(..)) => why = "MusicBrainz is busy — try again in a moment",
            Err(_) => why = "MusicBrainz could not be reached",
        }
    }
    Err(why.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const ID: &str = "c47dc2fd-322f-3fe3-b03e-ed07fd575d29";

    #[test]
    fn a_record_is_read_from_its_page() {
        assert_eq!(parse(&format!(" https://musicbrainz.org/release-group/{ID} ")), Some(Page::Group(ID.into())));
        assert_eq!(parse(&format!("https://beta.musicbrainz.org/release/{ID}/cover-art?x=1")), Some(Page::Edition(ID.into())));
        assert_eq!(parse(&ID.to_uppercase()), Some(Page::Group(ID.into())));
        assert_eq!(parse(&format!("https://musicbrainz.org/artist/{ID}")), None);
        assert_eq!(parse("Národ psích vojáků"), None);
    }

    #[test]
    fn a_compilation_becomes_a_release_marked_by_hand() {
        let group = json!({ "id": ID, "title": "Národ psích vojáků", "primary-type": "Album", "secondary-types": ["Compilation"],
            "first-release-date": "1996", "artist-credit": [{ "artist": { "id": "psi" } }], "relations": [] });
        assert_eq!(credited(&group, &["psi".into()]), Ok(()));
        assert!(credited(&group, &["other".into()]).is_err());
        let editions = json!({ "releases": [
            { "id": "undated", "date": "" },
            { "id": "again", "date": "2004", "relations": [{ "url": { "resource": "https://open.spotify.com/album/6ZXjvcWZlVuR3QffDcdjvh" } }] },
            { "id": "first", "date": "1996" },
        ]});
        assert_eq!(earliest(&editions).as_deref(), Some("first"));
        let edition = json!({ "media": [
            { "format": "CD", "tracks": [{ "position": 1, "title": "Žiju", "recording": { "id": "r1" } }] },
            { "format": "DVD-Video", "tracks": [{ "position": 1, "title": "A film", "recording": { "id": "r2" } }] },
        ]});
        let release = compose(&group, &editions, &edition).expect("a release");
        assert_eq!((release.kind.as_str(), release.date.as_str(), release.by_hand), ("album", "1996", true));
        assert_eq!(release.spotify.as_deref(), Some("6ZXjvcWZlVuR3QffDcdjvh"));
        assert_eq!(release.tracks, [Track { disc: None, n: 1, title: "Žiju".into(), mbid: "r1".into() }]);
        assert!(compose(&group, &editions, &json!({ "media": [] })).is_err());
    }

    #[test]
    fn an_edition_all_in_video_is_passed_over() {
        let dvd = json!({ "id": "dvd", "date": "2001", "media": [{ "format": "DVD-Video" }] });
        let cd = json!({ "id": "cd", "date": "2001-05", "media": [{ "format": "CD" }, { "format": "DVD-Video" }] });
        assert_eq!(earliest(&json!({ "releases": [cd, dvd.clone()] })).as_deref(), Some("cd"));
        assert_eq!(earliest(&json!({ "releases": [dvd] })), None);
    }

    #[test]
    fn the_projects_of_a_file_count_as_the_artist() {
        assert_eq!(artists_of("format = 1\nartists = [\n  \"a\",  # A\n  \"b\",  # B\n]\n", "a"), ["a", "a", "b"]);
        assert_eq!(artists_of("format = 1\n", "a"), ["a"]);
    }

    /// The real page, on MusicBrainz: `cargo test -- --ignored the_real`.
    #[test]
    #[ignore = "asks MusicBrainz"]
    fn the_real_record_of_psi_vojaci() {
        let dir = std::env::temp_dir().join(format!("forkstify-record-{}", std::process::id()));
        let artist = "0fa8a4f6-a6d4-4012-9d30-8ce0b5bb2a62";
        std::fs::create_dir_all(dir.join("discography")).unwrap();
        let path = crate::releases::path_of(&dir, "psi-vojaci");
        std::fs::write(&path, "format = 1\n").unwrap();
        let found = fetch(&Page::Group(ID.into()), artist, &path).expect("read");
        crate::edit::add_record(&dir, "psi-vojaci", "Psí vojáci", &found).expect("written");
        println!("{}", std::fs::read_to_string(&path).unwrap());
        assert_eq!(crate::releases::read(&dir, "psi-vojaci").unwrap()[0].tracks.len(), 14);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

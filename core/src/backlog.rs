//! What the hub's files could not give, asked of them again behind (0094,
//! 0096): an artist of the library they do not identify, a discography
//! they could not be read for. One file in the profile's state directory,
//! `backlog.toml` — a cache of this machine, like the library it comes
//! from (0030) —, so that a restart loses nothing. The session takes one
//! item at a time; files that do not answer are asked again later, a
//! longer wait each time; an artist they do not know is looked up again
//! every six hours — the files' next build may have it.
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// The first wait after a failure, doubled at each one, and its ceiling.
const FIRST_WAIT: u64 = 60;
const LONGEST_WAIT: u64 = 6 * 3600;

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
pub struct Backlog {
    /// Artists of the library with no card yet.
    #[serde(default, rename = "artist")]
    pub artists: Vec<Wanted>,
    /// Cards with no discography file yet, by slug.
    #[serde(default, rename = "discography")]
    pub discographies: Vec<Wanted>,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
pub struct Wanted {
    /// The artist's name (an artist), or the card's slug (a discography).
    pub key: String,
    /// The library's Spotify id, an artist's identification.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub spotify: String,
    #[serde(default)]
    pub tries: u32,
    /// Not before this time (seconds since the epoch).
    #[serde(default)]
    pub next: u64,
    /// The files do not know it: listed to identify by hand (0094, 5),
    /// looked up again every six hours (0096, 4).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unknown: bool,
    /// Why the last try failed.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub why: String,
}

/// One item to fetch.
#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    Artist { name: String, spotify: String },
    Discography { slug: String },
}

pub fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn path() -> PathBuf {
    crate::profile::state_dir().join("backlog.toml")
}

impl Backlog {
    pub fn load() -> Backlog {
        Self::load_at(&path())
    }

    fn load_at(file: &Path) -> Backlog {
        std::fs::read_to_string(file).ok().and_then(|text| toml::from_str(&text).ok()).unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), String> {
        self.save_at(&path())
    }

    fn save_at(&self, file: &Path) -> Result<(), String> {
        if self.artists.is_empty() && self.discographies.is_empty() {
            return match std::fs::remove_file(file) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
                _ => Ok(()),
            };
        }
        let text = toml::to_string(self).map_err(|e| e.to_string())?;
        let tmp = file.with_extension("toml.tmp");
        std::fs::write(&tmp, text).and_then(|_| std::fs::rename(&tmp, file)).map_err(|e| e.to_string())
    }

    fn list(&mut self, item: &Item) -> (&mut Vec<Wanted>, String) {
        match item {
            Item::Artist { name, .. } => (&mut self.artists, name.clone()),
            Item::Discography { slug } => (&mut self.discographies, slug.clone()),
        }
    }

    /// Put an item in, once: one already there keeps its tries.
    pub fn add(&mut self, item: Item) {
        let spotify = match &item {
            Item::Artist { spotify, .. } => spotify.clone(),
            Item::Discography { .. } => String::new(),
        };
        let (list, key) = self.list(&item);
        if !list.iter().any(|w| w.key == key) {
            list.push(Wanted { key, spotify, ..Wanted::default() });
        }
    }

    /// The next item due at `now`: the discographies first — their cards
    /// are on the map already, waiting for their records —, then the
    /// artists, each list in its order.
    pub fn due(&self, now: u64) -> Option<Item> {
        if let Some(w) = self.discographies.iter().find(|w| w.next <= now) {
            return Some(Item::Discography { slug: w.key.clone() });
        }
        self.artists.iter().find(|w| w.next <= now).map(|w| Item::Artist { name: w.key.clone(), spotify: w.spotify.clone() })
    }

    /// When the next item is due, if one is waiting.
    pub fn next_due(&self) -> Option<u64> {
        self.discographies.iter().chain(&self.artists).map(|w| w.next).min()
    }

    /// The item is done: found, or no longer wanted.
    pub fn done(&mut self, item: &Item) {
        let (list, key) = self.list(item);
        list.retain(|w| w.key != key);
    }

    /// It failed: tried again later, a wait twice the last.
    pub fn later(&mut self, item: &Item, why: &str, now: u64) {
        let (list, key) = self.list(item);
        if let Some(w) = list.iter_mut().find(|w| w.key == key) {
            w.tries += 1;
            w.next = now + (FIRST_WAIT << (w.tries - 1).min(20)).min(LONGEST_WAIT);
            w.why = why.to_string();
        }
    }

    /// The files do not know it: listed, looked up again in six hours.
    pub fn unknown(&mut self, item: &Item, why: &str, now: u64) {
        let (list, key) = self.list(item);
        if let Some(w) = list.iter_mut().find(|w| w.key == key) {
            w.unknown = true;
            w.next = now + LONGEST_WAIT;
            w.why = why.to_string();
        }
    }

    /// The artists to identify by hand, with why.
    pub fn to_identify(&self) -> Vec<(String, String)> {
        self.artists.iter().filter(|w| w.unknown).map(|w| (w.key.clone(), w.why.clone())).collect()
    }

    /// How many items wait to be fetched — the artists to identify by
    /// hand apart.
    pub fn waiting(&self) -> usize {
        self.discographies.iter().chain(&self.artists).filter(|w| !w.unknown).count()
    }
}

/// What an item brought back.
pub enum Backfill {
    /// An artist's card, drafted with its discography when MusicBrainz
    /// gave it.
    Card(crate::generate::Draft),
    /// A card's discography (its MBID given).
    Discography(crate::releases::Discography),
}

/// Fetch one item from the hub's files (0096). Blocking: a few buckets
/// read.
pub fn fetch(item: &Item, mbid: Option<&str>, known: &crate::generate::Known) -> Result<Backfill, String> {
    match item {
        Item::Discography { slug } => {
            let mbid = mbid.ok_or_else(|| format!("{slug} has no MBID"))?;
            crate::releases::harvest(mbid).map(Backfill::Discography)
        }
        Item::Artist { name, spotify } => {
            let spotify = (!spotify.is_empty()).then_some(spotify.as_str());
            let mut draft = crate::generate::draft(&crate::generate::slugify(name), Some(name), None, spotify, known)?;
            if let Ok(d) = crate::releases::harvest(&draft.mbid) {
                draft.discography = (!d.releases.is_empty()).then_some(d);
            }
            Ok(Backfill::Card(draft))
        }
    }
}

/// A failure that waiting will not mend before the files' next build:
/// they answered, and the artist is not there, or not this one.
pub fn is_final(why: &str) -> bool {
    why.contains("not found on MusicBrainz") || why.contains("is somebody else")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn artist(name: &str) -> Item {
        Item::Artist { name: name.into(), spotify: "x".into() }
    }

    #[test]
    fn an_item_goes_in_once_and_keeps_its_tries() {
        let mut b = Backlog::default();
        b.add(artist("Lo'Jo"));
        b.later(&artist("Lo'Jo"), "busy", 100);
        b.add(artist("Lo'Jo"));
        assert_eq!(b.artists.len(), 1);
        assert_eq!(b.artists[0].tries, 1);
    }

    #[test]
    fn the_wait_doubles_up_to_its_ceiling() {
        let mut b = Backlog::default();
        let item = Item::Discography { slug: "arno".into() };
        b.add(item.clone());
        b.later(&item, "busy", 0);
        assert_eq!(b.discographies[0].next, 60);
        b.later(&item, "busy", 0);
        assert_eq!(b.discographies[0].next, 120);
        for _ in 0..30 {
            b.later(&item, "busy", 0);
        }
        assert_eq!(b.discographies[0].next, LONGEST_WAIT);
        assert_eq!(b.due(59), None);
        assert_eq!(b.due(LONGEST_WAIT), Some(item));
    }

    #[test]
    fn discographies_come_first_and_the_unknown_in_six_hours() {
        let mut b = Backlog::default();
        b.add(artist("Moondai"));
        b.add(Item::Discography { slug: "arno".into() });
        assert_eq!(b.due(0), Some(Item::Discography { slug: "arno".into() }));
        b.done(&Item::Discography { slug: "arno".into() });
        b.unknown(&artist("Moondai"), "\"Moondai\" not found on MusicBrainz", 0);
        assert_eq!(b.due(LONGEST_WAIT - 1), None);
        assert_eq!(b.due(LONGEST_WAIT), Some(artist("Moondai")));
        assert_eq!(b.waiting(), 0);
        assert_eq!(b.to_identify().len(), 1);
    }

    #[test]
    fn it_is_kept_on_disk_and_gone_when_empty() {
        let dir = std::env::temp_dir().join(format!("backlog-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("backlog.toml");
        let mut b = Backlog::default();
        b.add(artist("Moondai"));
        b.save_at(&file).unwrap();
        assert_eq!(Backlog::load_at(&file), b);
        b.done(&artist("Moondai"));
        b.save_at(&file).unwrap();
        assert!(!file.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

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
    /// The MBID the listener gave by hand (0097, 2): the artist is drafted
    /// from it, and asked again with it while the files lack it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub mbid: String,
    /// Set aside by the listener (0097, 3): no card wanted — never fetched,
    /// never counted missing, until taken back.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ignored: bool,
}

/// An artist to identify by hand, as the interfaces list it (0097).
#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ToIdentify {
    /// The name in the library.
    pub name: String,
    /// The library's Spotify id, when it has one.
    pub spotify: Option<String>,
    pub why: Unidentified,
    /// The MBID given by hand, still waiting for the files.
    pub mbid: Option<String>,
    /// Set aside: no card wanted.
    pub ignored: bool,
}

/// Why an artist is still to identify, as a code each interface words
/// (0033).
#[derive(Serialize, Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Unidentified {
    /// No artist of that name in the files.
    NotFound,
    /// The artists of that name are linked to another Spotify id.
    SomebodyElse,
    /// Artists of that name, none proven: MusicBrainz links them to no
    /// Spotify artist, and they share no title with this one (0099).
    Unproven,
    /// The MBID given is not in the files yet: tried again at their next
    /// build.
    NotInFilesYet,
    /// Set aside before any try, or a failure of another kind.
    Other,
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

/// Held from a read of the backlog to its write: the setup's coverage
/// writes it from its own thread, beside the session. Never taken twice
/// by one caller.
static WRITING: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub fn hold() -> std::sync::MutexGuard<'static, ()> {
    WRITING.lock().unwrap_or_else(|e| e.into_inner())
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

    /// One change, read and written in one go.
    pub fn update<R>(change: impl FnOnce(&mut Backlog) -> R) -> Result<R, String> {
        let _held = hold();
        let mut backlog = Backlog::load();
        let was = backlog.clone();
        let out = change(&mut backlog);
        if backlog != was {
            backlog.save()?;
        }
        Ok(out)
    }

    /// An artist of the coverage that could not be made: one the files do
    /// not know is to identify by hand at once, another is fetched behind.
    /// Says why, as a code: `Other` is what forkstify looks for again.
    pub fn uncovered(&mut self, name: &str, spotify: &str, why: &str, now: u64) -> Unidentified {
        let item = Item::Artist { name: name.to_string(), spotify: spotify.to_string() };
        self.add(item.clone());
        if !is_final(why) {
            return Unidentified::Other;
        }
        self.unknown(&item, why, now);
        why_code(why, self.mbid_of(name).is_some())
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
        self.artists
            .iter()
            .find(|w| !w.ignored && w.next <= now)
            .map(|w| Item::Artist { name: w.key.clone(), spotify: w.spotify.clone() })
    }

    /// When the next item is due, if one is waiting.
    pub fn next_due(&self) -> Option<u64> {
        self.discographies.iter().chain(self.artists.iter().filter(|w| !w.ignored)).map(|w| w.next).min()
    }

    /// The MBID given by hand for an artist, if any.
    pub fn mbid_of(&self, name: &str) -> Option<String> {
        self.artists.iter().find(|w| w.key == name && !w.mbid.is_empty()).map(|w| w.mbid.clone())
    }

    /// The listener named the artist's MBID (0097, 2): kept, and asked at
    /// once. An artist not in the list comes in.
    pub fn identified(&mut self, name: &str, spotify: &str, mbid: &str) {
        self.add(Item::Artist { name: name.to_string(), spotify: spotify.to_string() });
        if let Some(at) = self.artists.iter().position(|w| w.key == name) {
            // first in line: the listener waits on it
            let mut w = self.artists.remove(at);
            w.mbid = mbid.to_string();
            if !spotify.is_empty() {
                w.spotify = spotify.to_string();
            }
            w.ignored = false;
            w.next = 0;
            self.artists.insert(0, w);
        }
    }

    /// Set aside, or taken back (0097, 3).
    pub fn ignore(&mut self, name: &str, ignored: bool) {
        if let Some(w) = self.artists.iter_mut().find(|w| w.key == name) {
            w.ignored = ignored;
            if !ignored {
                w.next = 0;
            }
        }
    }

    /// The artists set aside, by name.
    pub fn ignored(&self) -> std::collections::HashSet<String> {
        self.artists.iter().filter(|w| w.ignored).map(|w| w.key.clone()).collect()
    }

    /// A card was born for this MBID, or under this slug: the artist it
    /// was wanted for is done, however it came.
    pub fn carded(&mut self, slug: &str, mbid: &str) {
        self.artists.retain(|w| !(w.mbid == mbid && !mbid.is_empty()) && crate::generate::slugify(&w.key) != slug);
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

    /// The artists to identify by hand (0097, 1), those set aside last.
    pub fn to_identify(&self) -> Vec<ToIdentify> {
        let mut list: Vec<ToIdentify> = self
            .artists
            .iter()
            .filter(|w| w.unknown || w.ignored)
            .map(|w| ToIdentify {
                name: w.key.clone(),
                spotify: (!w.spotify.is_empty()).then(|| w.spotify.clone()),
                why: why_code(&w.why, !w.mbid.is_empty()),
                mbid: (!w.mbid.is_empty()).then(|| w.mbid.clone()),
                ignored: w.ignored,
            })
            .collect();
        list.sort_by_key(|i| i.ignored);
        list
    }

    /// How many items wait to be fetched — the artists to identify by
    /// hand, and those set aside, apart.
    pub fn waiting(&self) -> usize {
        self.discographies.iter().chain(&self.artists).filter(|w| !w.unknown && !w.ignored).count()
    }
}

fn why_code(why: &str, named: bool) -> Unidentified {
    if named && why.contains("does not know the id") {
        Unidentified::NotInFilesYet
    } else if why.contains("is somebody else") {
        Unidentified::SomebodyElse
    } else if why.contains("shares no title") {
        Unidentified::Unproven
    } else if why.contains("not found on MusicBrainz") {
        Unidentified::NotFound
    } else {
        Unidentified::Other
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
pub fn fetch(item: &Item, mbid: Option<&str>, known: &crate::generate::Known, heard: crate::generate::Heard) -> Result<Backfill, String> {
    match item {
        Item::Discography { slug } => {
            let mbid = mbid.ok_or_else(|| format!("{slug} has no MBID"))?;
            crate::releases::harvest(mbid).map(Backfill::Discography)
        }
        Item::Artist { name, spotify } => {
            let spotify = (!spotify.is_empty()).then_some(spotify.as_str());
            let mut draft = crate::generate::draft(&crate::generate::slugify(name), Some(name), mbid, spotify, known, Some(heard))?;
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
    why.contains("not found on MusicBrainz") || why.contains("is somebody else") || why.contains("shares no title") || why.contains("does not know the id")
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
    fn the_coverage_lists_the_unknown_at_once_and_queues_the_rest() {
        let mut b = Backlog::default();
        assert_eq!(b.uncovered("BLC", "x", "\"BLC\" not found on MusicBrainz", 0), Unidentified::NotFound);
        assert_eq!(b.uncovered("Arno", "y", "the hub's files did not answer", 0), Unidentified::Other);
        assert_eq!(b.to_identify().iter().map(|a| a.name.as_str()).collect::<Vec<_>>(), ["BLC"]);
        assert_eq!(b.waiting(), 1);
        let why = "\"Motivés\" on MusicBrainz shares no title with this Spotify artist";
        assert_eq!(b.uncovered("Motivés", "z", why, 0), Unidentified::Unproven);
        let why = "\"Fauve\" could not be compared with Spotify (no session)";
        assert_eq!(b.uncovered("Fauve", "f", why, 0), Unidentified::Other, "asked again behind");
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
    fn an_artist_set_aside_is_never_due_nor_waiting_until_taken_back() {
        let mut b = Backlog::default();
        b.add(artist("Various Artists"));
        b.ignore("Various Artists", true);
        assert_eq!(b.due(u64::MAX), None);
        assert_eq!(b.next_due(), None);
        assert_eq!(b.waiting(), 0);
        assert!(b.ignored().contains("Various Artists"));
        assert_eq!(b.to_identify()[0].ignored, true);
        b.ignore("Various Artists", false);
        assert_eq!(b.due(0), Some(artist("Various Artists")));
    }

    #[test]
    fn an_mbid_given_by_hand_is_asked_at_once_and_its_card_ends_it() {
        let mut b = Backlog::default();
        b.add(artist("Frères Misère"));
        b.unknown(&artist("Frères Misère"), "\"Frères Misère\" not found on MusicBrainz", 0);
        assert_eq!(b.to_identify()[0].why, Unidentified::NotFound);
        let mbid = "26aa023d-e03b-4ed6-92ff-c73279a59065";
        b.identified("Frères Misère", "x", mbid);
        assert_eq!(b.due(0), Some(artist("Frères Misère")));
        assert_eq!(b.mbid_of("Frères Misère").as_deref(), Some(mbid));
        b.unknown(&artist("Frères Misère"), &format!("MusicBrainz does not know the id {mbid}"), 0);
        assert_eq!(b.to_identify()[0].why, Unidentified::NotInFilesYet);
        b.carded("les-freres-misere", mbid);
        assert!(b.artists.is_empty());
        b.add(artist("Moondai"));
        b.carded("moondai", "");
        assert!(b.artists.is_empty());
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

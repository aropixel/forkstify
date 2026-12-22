//! **An artist's top tracks as Spotify has them**, for the cards born raw
//! (0085): a card made here carries no tops until `forkstify qualify` gives
//! it some (0086), and the engine proposes no artist without tops. Until
//! then its tops are Spotify's, read through the session
//! (`Reader::top_titles`) and kept **on this machine only** — Spotify
//! Content, never written into the catalog (0030). Shared by every profile,
//! like the resolution cache (0034).
//!
//! They are a card's **defaults** only where the card itself has none: the
//! learned layer is laid over them as over a card's own (0057), and the
//! day the card gets tops of its own, they win.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// How many of Spotify's tops a raw card plays, as many as the reference's
/// cards carry.
pub const KEPT: usize = 5;

/// Read again after this long: an artist's tops move slowly.
const FRESH_DAYS: u64 = 30;

#[derive(Serialize, Deserialize, Clone)]
struct Entry {
    titles: Vec<String>,
    /// Seconds since the epoch, when they were read.
    at: u64,
}

/// The tops read so far, by the artist's Spotify id.
#[derive(Serialize, Deserialize, Default)]
pub struct SpotifyTops {
    by_artist: HashMap<String, Entry>,
}

fn path() -> PathBuf {
    crate::profile::shared_cache().join("spotify-tops.json")
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

impl SpotifyTops {
    pub fn load() -> SpotifyTops {
        std::fs::read_to_string(path()).ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default()
    }

    fn save(&self) {
        if let Ok(text) = serde_json::to_string(self) {
            let _ = std::fs::write(path(), text);
        }
    }

    /// The tops of this Spotify artist, stale or not: an old answer plays
    /// better than none.
    pub fn of(&self, id: &str) -> Option<Vec<String>> {
        self.by_artist.get(id).map(|e| e.titles.iter().take(KEPT).cloned().collect())
    }

    /// Whether they are worth reading (again): never read, or long ago.
    pub fn stale(&self, id: &str) -> bool {
        self.by_artist.get(id).is_none_or(|e| now().saturating_sub(e.at) > FRESH_DAYS * 86_400)
    }

    /// Keep what was read, and write it down. An empty answer is kept
    /// too: it is not asked again before it goes stale.
    pub fn put(&mut self, id: &str, titles: Vec<String>) {
        self.by_artist.insert(id.to_string(), Entry { titles, at: now() });
        self.save();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_read_answer_is_fresh_and_bounded() {
        let mut tops = SpotifyTops::default();
        assert!(tops.stale("a"), "never read");
        assert_eq!(tops.of("a"), None);
        tops.by_artist.insert("a".into(), Entry { titles: (1..=8).map(|n| format!("t{n}")).collect(), at: now() });
        assert!(!tops.stale("a"));
        assert_eq!(tops.of("a").map(|t| t.len()), Some(KEPT));
        tops.by_artist.insert("b".into(), Entry { titles: vec!["x".into()], at: now() - (FRESH_DAYS + 1) * 86_400 });
        assert!(tops.stale("b"), "read long ago");
        assert_eq!(tops.of("b"), Some(vec!["x".to_string()]), "an old answer still plays");
    }
}

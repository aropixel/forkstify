//! A journey's start and its keeping (0033, slice 5): the seed it starts
//! from, and the save that lets "resume" bring it back — history, what was
//! playing, what was still to come.
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// What a journey starts from. Either (Joel's call, 05/09/2026): an artist
/// starts a segment on itself, a track plays then branches from its artist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Seed {
    Artist(String),
    /// `uri`: the exact recording, when the search showed which one.
    Track { slug: String, title: String, uri: Option<String> },
}

impl Seed {
    pub fn slug(&self) -> &str {
        match self {
            Seed::Artist(slug) | Seed::Track { slug, .. } => slug,
        }
    }
}

/// The last journey, to "resume". It lives in the cache, not in the
/// catalog: it is a session, not knowledge.
#[derive(Serialize, Deserialize, Clone)]
pub struct Saved {
    pub slug: String,
    pub name: String,
    pub title: String,
    /// When it was kept, in seconds since 1970 (0061): what "paused 2
    /// days ago" is said from. It was "just now" for ever.
    #[serde(default)]
    pub paused: Option<i64>,
    /// The whole journey, so "resume" brings back the history and what was
    /// still to come, not only the last track (Joel, 14/09/2026).
    #[serde(default)]
    pub past: Vec<crate::engine::Stop>,
    #[serde(default)]
    pub current: Option<crate::engine::Stop>,
    #[serde(default)]
    pub queue: Vec<crate::engine::Stop>,
    #[serde(default)]
    pub rounds: Vec<crate::session::Round>,
    /// A journey by album keeps its rhythm, resumed too (0063).
    #[serde(default)]
    pub by_album: bool,
    #[serde(default)]
    pub albums: Vec<crate::session::AlbumHeard>,
    /// A journey framed by a patch stays so, resumed (0073).
    #[serde(default)]
    pub frame: Option<crate::session::Frame>,
}

/// The active profile's journey (0034).
fn saved_path() -> PathBuf {
    crate::profile::state_dir().join("last.json")
}

pub fn save(saved: &Saved) {
    let path = saved_path();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(text) = serde_json::to_string(saved) {
        let _ = std::fs::write(path, text);
    }
}

/// Now, in seconds since 1970.
pub fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

pub fn recall() -> Option<Saved> {
    serde_json::from_str(&std::fs::read_to_string(saved_path()).ok()?).ok()
}

/// A journey started, kept on this machine for "start again from" on the
/// empty listening screen (board "Listening, nothing playing", Joel,
/// 2026-12-19): from whom, when, and how many tracks it played through.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Started {
    pub slug: String,
    /// Seconds since 1970.
    pub at: i64,
    pub tracks: u32,
}

/// How many starts are kept: the screen shows three, the rest is slack
/// for the ones whose card went away.
const STARTS_KEPT: usize = 10;

fn starts_path() -> PathBuf {
    crate::profile::state_dir().join("starts.json")
}

/// The journeys started here, the most recent first, one per artist.
pub fn starts() -> Vec<Started> {
    std::fs::read_to_string(starts_path()).ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default()
}

fn keep_starts(starts: &[Started]) {
    let path = starts_path();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(text) = serde_json::to_string(starts) {
        let _ = std::fs::write(path, text);
    }
}

/// A journey begins from this artist: first in the list, once.
pub fn begun(slug: &str) {
    let mut all = starts();
    all.retain(|s| s.slug != slug);
    all.insert(0, Started { slug: slug.to_string(), at: now(), tracks: 0 });
    all.truncate(STARTS_KEPT);
    keep_starts(&all);
}

/// A track played through, counted to the journey begun last.
pub fn heard_one() {
    let mut all = starts();
    if let Some(first) = all.first_mut() {
        first.tracks += 1;
        keep_starts(&all);
    }
}

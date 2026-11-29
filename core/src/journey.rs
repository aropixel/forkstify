//! A journey's start and its keeping (0033, slice 5): the seed it starts
//! from, and the save that lets "resume" bring it back — history, what was
//! playing, what was still to come.
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// What a journey starts from. Either (Joel's call, 05/09/2026): an artist
/// starts a segment on itself, a track plays then branches from its artist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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
    pub at: String,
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
}

fn saved_path() -> PathBuf {
    let base = std::env::var("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".cache"));
    base.join("forkstify").join("last.json")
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

pub fn recall() -> Option<Saved> {
    serde_json::from_str(&std::fs::read_to_string(saved_path()).ok()?).ok()
}

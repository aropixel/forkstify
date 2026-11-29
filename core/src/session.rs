//! A listening session: everything a journey needs that is not a screen
//! (0033, slice 1) — the catalog it reads and edits, the learned layer, the
//! harvested discographies, the web API, the sound, the timeline, the
//! branches on offer and the comfort.
//!
//! The terminal used to hold all of it beside its own screen state. It now
//! holds a `Session`; the methods follow, one at a time, until the
//! terminal only sends commands and reads the state. Its fields are public
//! while that happens.
use crate::catalog::Catalog;
use crate::discography::Tail;
use crate::engine::{Branch, Comfort, Missing};
use crate::learned::Learned;
use crate::sound::Sound;
use crate::spotify::WebApi;
use crate::timeline::Timeline;
use rand::rngs::ThreadRng;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;

/// One chosen branch: the artists it walked (empty for an encore) and the
/// tracks it played. `u` pops a whole round.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Round {
    pub artists: Vec<String>,
    pub tracks: Vec<String>,
}

/// The engine state derived from the journey so far: the context (last
/// non-empty branch), the current artist, the universe/visited artists and
/// the played tracks. Shared by the dry navigator and the live listener.
///
/// With no round yet — the home, nothing played — everything is empty: it
/// used to unwrap, and a connection accepted from the home brought the
/// whole program down.
pub fn state_of(rounds: &[Round]) -> (Vec<String>, String, Vec<String>, HashSet<String>, HashSet<String>) {
    let context: Vec<String> = rounds
        .iter()
        .rev()
        .find(|round| !round.artists.is_empty())
        .map(|round| round.artists.clone())
        .unwrap_or_default();
    let current = context.last().cloned().unwrap_or_default();
    let mut universe: Vec<String> = Vec::new();
    for slug in rounds.iter().flat_map(|round| round.artists.iter()) {
        if !universe.contains(slug) {
            universe.push(slug.clone());
        }
    }
    let visited: HashSet<String> = universe.iter().cloned().collect();
    let played: HashSet<String> = rounds.iter().flat_map(|round| round.tracks.iter().cloned()).collect();
    (context, current, universe, visited, played)
}

pub struct Session {
    /// **The session owns its catalog** since 09/09/2026: a generated card
    /// must exist for the engine at once, not at the next launch
    /// (`docs/design/on-the-fly-generation.md`).
    pub catalog: Catalog,
    /// Where the cards live: an edit modifies and commits them (0013).
    pub catalog_dir: PathBuf,
    pub learned: Learned,
    /// The long tail, harvested on demand (0012 §1, fourth source).
    pub tail: Tail,
    pub sound: Sound,
    /// The web API, shared with the background tasks: a lock serializes
    /// the calls, which is also what Spotify's quota asks for.
    pub web: Arc<Mutex<WebApi>>,
    pub rng: ThreadRng,
    pub rounds: Vec<Round>,
    pub timeline: Timeline,
    /// The librespot play request currently on air, to filter stale events.
    pub current_request_id: Option<u64>,
    pub paused: bool,
    /// The comfort dial (0001).
    pub comfort: Comfort,
    /// What the Web API last answered. A file on disk cannot say it.
    pub web_ok: bool,
    /// The current track ended **while paused**, and the end was not acted
    /// on — a paused player has no business moving on (Joel, 2026-09-23).
    /// What it was: `(finished, refused)`.
    pub over_while_paused: Option<(bool, bool)>,
    /// A reconnection to librespot being backed off: when the last attempt
    /// was, and how long to wait before the next. `None` while the session
    /// holds (Joel, 2026-09-29).
    pub sound_retry: Option<(std::time::Instant, std::time::Duration)>,
    /// The wait to apply if the attempt now out comes back a failure.
    pub sound_next_wait: std::time::Duration,
    /// A `fw` stands: `Some(None)` a bare wander, `Some(Some(slug))` one
    /// aimed at an artist (Joel, 28/09/2026).
    pub wandering: Option<Option<String>>,
    /// The branches on offer at the next fork.
    pub branches: Vec<Branch>,
    /// Links towards artists with no card yet — the gaps (0016).
    pub missing: Vec<Missing>,
    /// Cards being generated, by slug.
    pub generating: HashSet<String>,
    /// The current track is being resolved: it is the current one, nothing
    /// sounds yet.
    pub loading: bool,
    /// Spotify discographies being harvested right now, so a second `ad`
    /// or `e<n>` does not launch the same job twice.
    pub harvesting: HashMap<String, bool>,
    /// The cards whose `discography/` file is being harvested from
    /// MusicBrainz, so a second `ad` does not ask again.
    pub releasing: HashSet<String>,
}

//! What the session has to say (0033 §4): a code and its parameters, never
//! a sentence. Each interface words them — the terminal in English, the
//! desktop app in the profile's language. Variants arrive with the methods
//! that move into the session.
use crate::engine::Source;

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Notice {
    /// A track was passed over, and why.
    Skipped { source: Source, title: String, artist: String, why: Skip },
    /// Playback stopped on a fault that has nothing to do with the tracks;
    /// the head of the queue is kept. `sound_alive`: whether librespot's
    /// session still holds — if not, it opens again by itself.
    Interrupted { why: String, sound_alive: bool },
    /// "Previous" with nothing before.
    AtFirstTrack,
    /// So many branches in a row went silent that the walk stops.
    NothingWouldPlay { branches: u32 },
    /// No branch and no gap: nowhere to go.
    DeadEnd,
    /// No branch to play right away, only gaps whose card must be made.
    OnlyGaps { count: usize },
    /// librespot lost its session; it is being opened again.
    SoundLost,
    /// Opening the session again failed; another try comes after a wait.
    SoundRetry { why: String, wait_secs: u64 },
    /// The session is back; `paused` if the music waits for a gesture.
    SoundBack { paused: bool },
}

/// Why a track was passed over.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Skip {
    /// Its Spotify address could not be read.
    UnreadableUri,
    /// Spotify has no such track.
    NotOnSpotify,
    /// Spotify would not play it here — a region, a right.
    Refused,
    /// It started and nothing came out.
    Silent,
}

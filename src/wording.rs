//! The terminal's words for what the core says (0033 §4): a notice is a
//! code and its parameters; here is how the terminal puts it, in English,
//! one line per entry.
use forkstify_core::notice::{Notice, Skip};

pub fn notice(notice: &Notice) -> Vec<String> {
    match notice {
        Notice::Skipped { source, title, artist, why } => {
            let heading = format!("▶ {} {title} — {artist}", source.mark());
            vec![match why {
                Skip::UnreadableUri => format!("{heading} — unreadable uri, skipping"),
                Skip::NotOnSpotify => format!("{heading} — not found on Spotify, skipping"),
                Skip::Refused => format!("\n⏹ {title} — {artist}: Spotify would not play it here, skipped"),
                Skip::Silent => format!("\n⏹ {title} — {artist}: nothing came out, skipped"),
            }]
        }
        Notice::Interrupted { why, sound_alive } => {
            let mut lines = vec![
                format!("\n⏹ playback interrupted: {why}."),
                "   The track stays at the head of the queue — j to retry.".to_string(),
            ];
            if *sound_alive {
                lines.push("   If it persists: q then relaunch — the Spotify".to_string());
                lines.push("   authorization is asked again by itself if it expired.".to_string());
            } else {
                lines.push("   The session opens again by itself and the walk".to_string());
                lines.push("   picks up here — nothing to relaunch.".to_string());
            }
            lines
        }
        Notice::AtFirstTrack => vec!["(already at the first track)".to_string()],
        Notice::NothingWouldPlay { branches } => vec![
            format!("\n(nothing would play — {branches} branches in a row went silent."),
            "   Tracks may be unavailable in your region. f<n> to pick, or q.)".to_string(),
        ],
        Notice::DeadEnd => vec!["\n(dead end — u to go back, q to quit)".to_string()],
        Notice::OnlyGaps { count } => {
            vec![format!("\n(nothing to play right away — {count} card(s) to generate, f1 to f{count})")]
        }
        Notice::SoundLost => vec!["\n⟳ librespot — session lost, opening it again…".to_string()],
        Notice::SoundRetry { why, wait_secs } => {
            vec![format!("⏹ librespot — {why}; trying again in {wait_secs}s")]
        }
        Notice::SoundBack { paused: true } => vec!["✓ librespot — session back (paused: p starts again)".to_string()],
        Notice::SoundBack { paused: false } => vec!["✓ librespot — session back".to_string()],
        Notice::BranchesAlwaysShown => vec!["the branches are always shown, on the right".to_string()],
        Notice::UnreadableUri => vec!["unreadable uri, not playing".to_string()],
        Notice::Playing { source, title, artist } => vec![format!("\n▶ {} {title} — {artist}", source.mark())],
        Notice::Stopped => vec!["\n⏹ stopped".to_string()],
        Notice::OnlyQueuedMoves => vec!["(only what is up next can be moved)".to_string()],
        Notice::OnlyQueuedRemoves => vec!["(only what is up next can be removed)".to_string()],
        Notice::OffCatalog => {
            vec!["(off-catalog — the branches will start again from the last known artist)".to_string()]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use forkstify_core::engine::Source;

    /// The terminal says what it said before the notices were structured.
    #[test]
    fn the_terminal_keeps_its_words() {
        let skipped = Notice::Skipped { source: Source::Top, title: "A Forest".into(), artist: "The Cure".into(), why: Skip::NotOnSpotify };
        assert_eq!(notice(&skipped), ["▶ ♪ A Forest — The Cure — not found on Spotify, skipping"]);
        let lost = notice(&Notice::Interrupted { why: "timeout".into(), sound_alive: false });
        assert_eq!(lost.len(), 4);
        assert_eq!(lost[0], "\n⏹ playback interrupted: timeout.");
        assert!(lost[2].contains("opens again by itself"));
        assert_eq!(notice(&Notice::OnlyGaps { count: 2 }), ["\n(nothing to play right away — 2 card(s) to generate, f1 to f2)"]);
    }
}

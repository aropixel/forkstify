//! The core's frontier (0032, 0033): what an interface may ask of a
//! session, and what it may read of it. Slice 1 — playback and the queue.
//!
//! A command is an intention, never a key; its target is a row of the
//! axis, which the interface highlights and the core resolves. What the
//! session says comes back as notices; what it is, as the `State`.
use crate::engine::Stop;
use crate::session::Session;
use crate::timeline::Refused;

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Command {
    /// Pause if it plays, play if it is paused.
    TogglePause,
    /// Play — repeating it changes nothing.
    Play,
    /// Pause — repeating it changes nothing.
    Pause,
    /// Stop the sound; the timeline stays.
    Stop,
    /// The next track: a branch chosen during this one starts now.
    Next,
    /// Back to the start of the track, or to the previous one when at its
    /// start.
    Previous,
    /// Play the track on this row; what preceded it in the queue is
    /// skipped into the past.
    JumpTo { row: usize },
    /// Swap a queued row with its neighbour, `step` rows away.
    MoveQueued { row: usize, step: isize },
    /// Take a queued row out of the queue.
    RemoveQueued { row: usize },
}

/// What a command did, when the interface needs to follow it — a moved
/// row takes the highlight with it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Applied {
    Done,
    Moved { row: usize },
    /// Refused; a notice says why.
    Refused,
}

/// What an interface draws of the playback: the axis, and the needle.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct State {
    pub past: Vec<Stop>,
    pub current: Option<Stop>,
    pub queue: Vec<Stop>,
    pub paused: bool,
    /// The current track is on screen but still being looked up: nothing
    /// sounds yet.
    pub loading: bool,
    /// Where the needle is, and the track's length, in milliseconds.
    pub needle: Option<(u32, u32)>,
}

impl State {
    /// What plays — `None` at rest, or while it is still looked up.
    pub fn playing(&self) -> bool {
        self.current.is_some() && !self.paused && !self.loading
    }
}

impl Session {
    pub async fn handle(&mut self, command: Command) -> Applied {
        match command {
            Command::TogglePause => self.play_pause().await,
            Command::Play => self.set_paused(false).await,
            Command::Pause => self.set_paused(true).await,
            Command::Stop => {
                self.paused = true;
                self.sound.stop();
                // the Stopped event this causes must not be read as a track
                // ending, which would advance
                self.current_request_id = None;
                self.tell(crate::notice::Notice::Stopped);
            }
            Command::Next => self.next().await,
            Command::Previous => self.back().await,
            Command::JumpTo { row } => self.play_at(row).await,
            Command::MoveQueued { row, step } => {
                return match self.timeline.move_queued(row, step) {
                    Ok(row) => Applied::Moved { row },
                    Err(Refused::NotQueued) => {
                        self.tell(crate::notice::Notice::OnlyQueuedMoves);
                        Applied::Refused
                    }
                    Err(Refused::AtEnd) => Applied::Refused,
                }
            }
            Command::RemoveQueued { row } => {
                if self.timeline.remove_queued(row).is_err() {
                    self.tell(crate::notice::Notice::OnlyQueuedRemoves);
                    return Applied::Refused;
                }
            }
        }
        Applied::Done
    }

    pub fn state(&self) -> State {
        State {
            past: self.timeline.past.clone(),
            current: self.timeline.current.clone(),
            queue: self.timeline.queue.iter().cloned().collect(),
            paused: self.paused,
            loading: self.loading,
            needle: self.progress.as_ref().map(crate::session::Progress::now),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0032: everything that crosses the frontier is serializable — what a
    /// daemon will carry as is.
    #[test]
    fn commands_cross_as_data() {
        let command = Command::MoveQueued { row: 4, step: -1 };
        let wire = serde_json::to_string(&command).unwrap();
        assert_eq!(serde_json::from_str::<Command>(&wire).unwrap(), command);
        let applied = serde_json::to_string(&Applied::Moved { row: 3 }).unwrap();
        assert_eq!(serde_json::from_str::<Applied>(&applied).unwrap(), Applied::Moved { row: 3 });
    }

    #[test]
    fn nothing_plays_while_it_is_looked_up() {
        let mut state = State { past: vec![], current: None, queue: vec![], paused: false, loading: false, needle: None };
        assert!(!state.playing());
        state.current = Some(Stop {
            slug: "a".into(),
            artist: "A".into(),
            title: "t".into(),
            source: crate::engine::Source::Top,
            head: None,
            encore: false,
            uri: None,
        });
        assert!(state.playing());
        state.loading = true;
        assert!(!state.playing());
    }
}

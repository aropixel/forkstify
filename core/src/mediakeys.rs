//! MPRIS D-Bus interface, so the desktop's media keys (⏮ ⏭ ⏯) and tools
//! like playerctl drive forkstify. The keys are captured by the desktop and
//! forwarded to the active MPRIS player; here we register as one and turn
//! each call into a Control, which `command` makes a frontier command —
//! MPRIS is a client like the others (0033 §6). Shared by the terminal and
//! the desktop app: `Mirror` tells the desktop what plays, from the state.
//!
//! The mpris-server Player keeps its callbacks in a RefCell (single-thread),
//! so this runs on the current-thread runtime via spawn_local; the callbacks
//! only forward a Control over a channel, keeping D-Bus off the audio path.

pub use mpris_server::Player;
use mpris_server::{LoopStatus, Metadata, PlaybackStatus, Time, TrackId};
use std::rc::Rc;
use tokio::sync::mpsc::UnboundedSender;

#[derive(Clone, Copy, Debug)]
pub enum Control {
    Next,
    Previous,
    /// `PlayPause` — the only one that toggles.
    PlayPause,
    /// `Play` and `Pause` are **not** the toggle, and MPRIS means them to
    /// be idempotent: `Play` on a player already playing does nothing.
    /// Both were wired to the toggle until 2026-09-30, so anything on the
    /// desktop that says "play" — a bar reacting to a track change, a
    /// `playerctl play`, a media key a compositor maps to Play rather
    /// than PlayPause — **paused** forkstify instead (Joel: the list
    /// stopped dead the moment it reached the tracks he had added).
    Play,
    Pause,
    Stop,
    /// `LoopStatus` written by the desktop (`playerctl loop Track`): on for
    /// `Track`, off for `None` (0036). `Playlist` is not a loop forkstify
    /// has — a journey branches, it does not come back round — and is
    /// ignored.
    Loop(bool),
}

/// Register the MPRIS player and spawn its D-Bus task. Returns the Player,
/// which must be kept alive (dropping it unregisters the interface) and lets
/// us push the playback status back to the desktop.
pub async fn start(tx: UnboundedSender<Control>) -> Result<Player, Box<dyn std::error::Error>> {
    let player = Player::builder("forkstify")
        .identity("forkstify")
        .can_play(true)
        .can_pause(true)
        .can_go_next(true)
        .can_go_previous(true)
        .can_control(true)
        // nothing on air until the mirror says so — declared "playing"
        // here, the bar danced during a :search (Joel, 10/09/2026)
        .playback_status(PlaybackStatus::Stopped)
        .build()
        .await?;

    let forward = |tx: UnboundedSender<Control>, control: Control| {
        move |_: &Player| {
            let _ = tx.send(control);
        }
    };
    player.connect_next(forward(tx.clone(), Control::Next));
    player.connect_previous(forward(tx.clone(), Control::Previous));
    player.connect_play_pause(forward(tx.clone(), Control::PlayPause));
    player.connect_play(forward(tx.clone(), Control::Play));
    player.connect_pause(forward(tx.clone(), Control::Pause));
    player.connect_stop(forward(tx.clone(), Control::Stop));
    player.connect_set_loop_status(move |_, status| {
        let on = match status {
            LoopStatus::Track => true,
            LoopStatus::None => false,
            LoopStatus::Playlist => return,
        };
        let _ = tx.send(Control::Loop(on));
    });

    tokio::task::spawn_local(player.run());
    Ok(player)
}

/// What the desktop is told about the track (0021): the same state the
/// screen draws, pushed by the listen loop whenever it changes. `next` is
/// "title — artist" of the queue's head, the one thing MPRIS has no word
/// for — it travels as the custom key `forkstify:next`.
#[derive(Clone, PartialEq, Default)]
pub struct Shown {
    pub title: String,
    pub artist: String,
    pub next: String,
    pub length_ms: u32,
    /// Some(true) plays, Some(false) is paused, None: nothing on air.
    pub playing: Option<bool>,
    /// Counts the tracks, so `mpris:trackid` changes with each one.
    pub serial: u64,
    /// What plays loops (0036): `LoopStatus` says `Track`, else `None`.
    pub repeat: bool,
}

/// Push a track and its state to the desktop. The D-Bus calls are async
/// and the Player is single-thread: they run as a local task, off the
/// caller's path. Errors are the desktop's problem, not the music's.
/// `Seeked` is how MPRIS says the needle jumped — a start, a resume, a
/// new track: without it a desktop keeps the position it read at
/// discovery, zero, and its bar never moves (Joel, 10/09/2026).
pub fn publish(player: &Rc<Player>, shown: &Shown, track_changed: bool, position_ms: u32) {
    let player = player.clone();
    let shown = shown.clone();
    tokio::task::spawn_local(async move {
        if track_changed {
            let trackid = TrackId::try_from(format!("/org/forkstify/track/{}", shown.serial))
                .unwrap_or(TrackId::NO_TRACK);
            let mut metadata = Metadata::builder()
                .trackid(trackid)
                .title(shown.title.clone())
                .artist([shown.artist.clone()])
                .length(Time::from_millis(i64::from(shown.length_ms)))
                .build();
            metadata.set("forkstify:next", Some(shown.next.clone()));
            let _ = player.set_metadata(metadata).await;
        }
        let status = match shown.playing {
            Some(true) => PlaybackStatus::Playing,
            Some(false) => PlaybackStatus::Paused,
            None => PlaybackStatus::Stopped,
        };
        let _ = player.set_playback_status(status).await;
        let looping = if shown.repeat { LoopStatus::Track } else { LoopStatus::None };
        let _ = player.set_loop_status(looping).await;
        let position = Time::from_millis(i64::from(position_ms));
        player.set_position(position);
        let _ = player.seeked(position).await;
    });
}

/// What a control asks of the session. `Play` and `Pause` are not the
/// toggle: they say which one they want, and repeating them changes
/// nothing.
pub fn command(control: Control) -> crate::frontier::Command {
    use crate::frontier::Command;
    match control {
        Control::Next => Command::Next,
        Control::Previous => Command::Previous,
        Control::PlayPause => Command::TogglePause,
        Control::Play => Command::Play,
        Control::Pause => Command::Pause,
        Control::Stop => Command::Stop,
        Control::Loop(on) => Command::Repeat { on },
    }
}

/// What the desktop was last told, so it is told only what changed.
#[derive(Default)]
pub struct Mirror {
    shown: Shown,
    sampled: Option<std::time::Instant>,
}

impl Mirror {
    /// Tell the desktop what plays (0021). Derived from the state, pushed
    /// only when it changed; the needle at every call, it is one stored
    /// value. `sampled`: when the session last sampled the needle — a new
    /// sample with nothing else changed is a jump to say (`Seeked`).
    pub fn update(&mut self, player: &Rc<Player>, state: &crate::frontier::State, sampled: Option<std::time::Instant>) {
        let (position_ms, length_ms) = state.needle.unwrap_or((0, 0));
        let mut shown = Shown {
            title: state.current.as_ref().map(|s| s.title.clone()).unwrap_or_default(),
            artist: state.current.as_ref().map(|s| s.artist.clone()).unwrap_or_default(),
            next: state.queue.first().map(|s| format!("{} — {}", s.title, s.artist)).unwrap_or_default(),
            length_ms,
            playing: state.current.as_ref().map(|_| state.playing()),
            serial: self.shown.serial,
            repeat: state.repeat,
        };
        let same_track = shown.title == self.shown.title && shown.artist == self.shown.artist;
        if !same_track {
            shown.serial += 1;
        }
        position(player, position_ms);
        if shown != self.shown {
            let track_changed =
                !same_track || shown.next != self.shown.next || shown.length_ms != self.shown.length_ms;
            publish(player, &shown, track_changed, position_ms);
            self.shown = shown;
        } else if sampled != self.sampled {
            seeked(player, position_ms);
        }
        self.sampled = sampled;
    }
}

/// The needle, for the desktop's progress bar. Cheap: a stored value the
/// desktop reads when it asks.
pub fn position(player: &Rc<Player>, position_ms: u32) {
    player.set_position(Time::from_millis(i64::from(position_ms)));
}

/// The needle jumped without anything else changing — `h` restarting
/// the track, a correction from librespot: say so, or the desktop's bar
/// keeps counting from where it was.
pub fn seeked(player: &Rc<Player>, position_ms: u32) {
    let player = player.clone();
    tokio::task::spawn_local(async move {
        let position = Time::from_millis(i64::from(position_ms));
        player.set_position(position);
        let _ = player.seeked(position).await;
    });
}

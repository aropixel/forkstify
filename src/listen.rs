//! `forkstify listen` — the dry navigator, but it plays. Same engine and
//! menus as `journey`; here the segments actually sound, track by track,
//! and the keys act on the ongoing playback. The engine stays untouched:
//! it produces stops, this module resolves and plays them.
//!
//! Line-based input for now (Enter after each key); real-time single-key
//! and auto-on-silence belong to the TUI step. Music plays in the
//! background (librespot task), the menu is shown while it plays, and a
//! finished segment auto-advances so it never stops.

use crate::catalog::Catalog;
use crate::keys::{self, Cmd, When};
use crate::tui::{Tui, View};

/// What the session says on screen. A log line, not a print: from the
/// TUI there is no stream left to write to — there is an area.
macro_rules! say {
    ($self:ident, $($arg:tt)*) => {
        $self.notice(format!($($arg)*))
    };
}
use crate::engine::Comfort;
use crate::discography::Tail;
use crate::home::{Choice, Home, LastSession, Outcome};
use crate::learned::Learned;
use crate::mediakeys::{self, Control, Shown};
use std::rc::Rc;
use crate::session::Session;
use crate::timeline::{Refused, Timeline};
use crate::sound::{request_started, track_finished, track_over, track_unavailable, Sound};
use crate::spotify::{Resolved, WebApi};
use std::sync::Arc;
use tokio::sync::Mutex;
use librespot_playback::player::{PlayerEvent, PlayerEventChannel};
use crate::session::{state_of, Round};
use librespot_core::SpotifyUri;
use rand::distributions::WeightedIndex;
use rand::prelude::*;
use std::collections::{HashMap, HashSet};

#[allow(clippy::too_many_arguments)]
pub fn run(
    choice: Option<Choice>,
    learned: Learned,
    tail: Tail,
    comfort: Comfort,
    rx: &mut tokio::sync::mpsc::UnboundedReceiver<Cmd>,
    tui: &mut Tui,
    catalog_dir: &std::path::Path,
    status: Vec<(String, bool)>,
) -> anyhow::Result<Option<crate::setup::Replay>> {
    // current-thread runtime + LocalSet: the MPRIS Player is !Send (RefCell
    // callbacks) and must be driven with spawn_local. librespot's own tasks
    // run fine here (as in spike-play).
    // raw mode for the whole session (0015); the guard puts the terminal
    // back even if we leave through an error or a panic
    let _raw = keys::RawMode::enable();
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
    let local = tokio::task::LocalSet::new();
    local
        .block_on(&rt, async_run(choice, learned, tail, comfort, rx, tui, catalog_dir, status))
        .map_err(|e| anyhow::anyhow!(e.to_string()))
}

#[allow(clippy::too_many_arguments)]
async fn async_run(
    choice: Option<Choice>,
    learned: Learned,
    tail: Tail,
    comfort: Comfort,
    rx: &mut tokio::sync::mpsc::UnboundedReceiver<Cmd>,
    tui: &mut Tui,
    catalog_dir: &std::path::Path,
    status: Vec<(String, bool)>,
) -> Result<Option<crate::setup::Replay>, Box<dyn std::error::Error>> {
    // the alternate screen belongs to the TUI: the steps are drawn on it,
    // not printed
    tui.clear();
    // loaded here, no longer lent by the caller: the session will make it
    // grow (0016), so it must own it
    let mut catalog = Catalog::load(catalog_dir)?;
    // the listener's own connections join the graph the engine walks; the
    // cards on disk keep to themselves (2026-09-23)
    learned.weave_into(&mut catalog);
    let census = format!(
        "learned: {} artist(s) played, {} with starting familiarity, {} discography(ies) cached",
        learned.known(),
        learned.seeded(),
        tail.known()
    );
    let mut steps = vec![(census, true), ("connecting to spotify…".to_string(), false)];
    let _ = tui.splash(&steps);
    let config = crate::config::Config::load();
    let sound = Sound::connect().await?;
    steps[1] = ("sound: librespot connected".to_string(), true);
    steps.push(("web api authorization — the browser opens if needed…".to_string(), false));
    let _ = tui.splash(&steps);
    let web = WebApi::new(config.playback.prefer_studio).await?;
    steps[2] = ("tracks: web api authorized".to_string(), true);
    let _ = tui.splash(&steps);

    // MPRIS: let the desktop's media keys (⏮ ⏭ ⏯) drive us
    let (ctrl_tx, mut ctrl_rx) = tokio::sync::mpsc::unbounded_channel::<Control>();
    let mpris = match mediakeys::start(ctrl_tx).await {
        Ok(player) => {
            steps.push(("media keys active (mpris)".to_string(), true));
            Some(Rc::new(player))
        }
        Err(e) => {
            steps.push((format!("mpris unavailable ({e}) — media keys inactive"), true));
            None
        }
    };
    let _ = tui.splash(&steps);

    // 0017: the learned commits itself — every ten minutes if it moved, on
    // exit, and on `:sync`; the push happens in the background
    let (sync_tx, mut sync_rx) = tokio::sync::mpsc::unbounded_channel::<Result<String, String>>();
    let (jobs_tx, mut jobs_rx) = tokio::sync::mpsc::unbounded_channel::<Job>();
    let mut autosave = tokio::time::interval(std::time::Duration::from_secs(600));
    autosave.tick().await;

    let mut live = Live {
        session: Session {
            catalog,
            catalog_dir: catalog_dir.to_path_buf(),
            learned,
            tail,
            sound,
            web: Arc::new(Mutex::new(web)),
            rng: thread_rng(),
            rounds: Vec::new(),
            timeline: Timeline::default(),
            current_request_id: None,
            paused: false,
            comfort,
            web_ok: true,
            over_while_paused: None,
            sound_retry: None,
            sound_next_wait: RECONNECT_FIRST_WAIT,
            wandering: None,
            branches: Vec::new(),
            missing: Vec::new(),
            generating: HashSet::new(),
            loading: false,
            harvesting: HashMap::new(),
            releasing: HashSet::new(),
        },
        notices: std::cell::RefCell::new(Vec::new()),
        tui,
        selection: None,
        comfort_before: None,
        overlay: None,
        overlay_scroll: 0,
        typed: String::new(),
        warm_requested: false,
        wander_requested: None,
        link_pending: None,
        suggest: None,
        suggestions: crate::suggest::Store::load(),
        suggesting: HashMap::new(),
        start_requested: None,
        album_requested: None,
        search_requested: None,
        finder: None,
        size: 3,
        progress: None,
        help_open: false,
        help_auto: false,
        explore: None,
        explore_requested: false,
        album_wanted: false,
        sync_tx,
        jobs_tx,
        dry_advances: 0,
        dry_tracks: 0,
        warming: None,
        warm_next: std::time::Instant::now() + std::time::Duration::from_secs(60),
        spotify_used: std::cell::Cell::new(std::time::Instant::now()),
        screen: Screen::Home,
        home: Home::default(),
        status,
        leave: None,
        pending_proposal: None,
        conflicts: Vec::new(),
        catalog_busy: false,
        toast: std::cell::RefCell::new(None),
        pending_seed: None,
        mpris,
        mpris_shown: Shown::default(),
        mpris_sampled: None,
    };
    let mut events = live.session.sound.events();
    // one tick per second moves the progress bar; it only repaints when
    // something is playing
    let mut tick = tokio::time::interval(std::time::Duration::from_secs(1));

    // the key reader is the home's: two threads on stdin would steal each
    // other's bytes

    // a given seed starts right away; otherwise the home, with the session
    // underneath ready to play (Joel, 08/09/2026)
    match choice {
        Some(choice) => live.start_journey(choice).await,
        None => live.tui.clear(),
    }
    live.prefetch_next().await;
    live.paint();

    loop {
        tokio::select! {
            event = events.recv() => match event {
                Some(ref ev) => {
                    // remember which track is really current…
                    if let Some(id) = request_started(ev) {
                        live.session.current_request_id = Some(id);
                        // a fresh track: the end kept from a paused one is
                        // not about this one
                        live.session.over_while_paused = None;
                    // …and only react to the end of THAT track, not stray
                    // events from one we already skipped past — and never
                    // while paused: losing the output, a bluetooth speaker
                    // walking away, makes librespot stop the stream, which
                    // read as "the track ended" and started the next one on
                    // its own (Joel, 2026-09-23). A paused player has no
                    // business moving on.
                    } else if live.session.current_request_id.is_some()
                        && track_over(ev) == live.session.current_request_id
                    {
                        if live.session.paused {
                            // a paused player has no business moving on
                            // (Joel, 2026-09-23) — but the end must not be
                            // lost either: `p` acts on it (2026-09-30)
                            live.session.over_while_paused =
                                Some((track_finished(ev), track_unavailable(ev)));
                            live.paint();
                        } else {
                            live.on_track_over(track_finished(ev), track_unavailable(ev)).await;
                            live.prefetch_next().await;
                            live.paint();
                        }
                    } else if live.follow_needle(ev) {
                        live.paint();
                    }
                }
                None => break,
            },
            _ = tick.tick() => {
                // a lost session is opened again by itself, off the loop
                live.watch_sound();
                live.warm();
                if live.progress.as_ref().is_some_and(|p| p.running) || live.toast_active() {
                    live.paint();
                }
            }
            job = jobs_rx.recv() => {
                if let Some(job) = job {
                    // the reconnection is answered here, not in `on_job`:
                    // it hands back the new player's event channel, which
                    // only the loop can swap in
                    match job {
                        Job::Reconnected(result) => {
                            if let Some(fresh) = live.reconnected(*result).await {
                                events = fresh;
                            }
                        }
                        job => live.on_job(job).await,
                    }
                    live.prefetch_next().await;
                    live.paint();
                }
            }
            _ = autosave.tick() => live.autosave(),
            report = sync_rx.recv() => {
                if let Some(report) = report {
                    match report {
                        Ok(word) => say!(live, "✓ {word}"),
                        // refused: the fork moved meanwhile — the
                        // reference's bot regenerates the index after each
                        // merge — and every push after it was refused until
                        // the next start: a day of learned stayed here
                        // (Joel, 2026-11-03). Brought in and pushed again
                        // at once, as :sync does.
                        Err(_) => live.resync(),
                    }
                    live.paint();
                }
            }
            cmd = rx.recv() => match cmd {
                Some(cmd) => {
                    if !live.on_cmd(cmd).await {
                        live.remember();
                        break;
                    }
                    live.prefetch_next().await;
                    live.paint();
                }
                None => break,
            },
            control = ctrl_rx.recv() => match control {
                Some(control) => {
                    live.on_control(control).await;
                    live.prefetch_next().await;
                    live.paint();
                }
                None => {}
            },
        }
    }

    live.session.sound.stop();
    // what was learned leaves with the session (0017) — said on screen
    // long enough to be read
    let report = match crate::sync::sync(&live.session.catalog_dir) {
        Ok(word) => (format!("✓ {word}"), true),
        Err(why) => (format!("⏹ learned not pushed — {why} (next launch)"), false),
    };
    let _ = live.tui.splash(&[report]);
    std::thread::sleep(std::time::Duration::from_millis(900));
    Ok(live.leave)
}

/// Past this point of the track, "previous" restarts it instead of going
/// back — three seconds, as players have learned to do.
const RESTART_AFTER_MS: u32 = 3_000;
/// How many branches may auto-advance in a row with nothing reaching the
/// speakers before the music stops and asks for a hand (Joel, 11/09/2026).
const MAX_DRY_ADVANCES: u32 = 4;
/// How many **tracks** may end in a row with nothing having come out before
/// the music stops and says so. The branch guard above counts branches, so
/// a single branch could still march twenty-eight tracks past in silence —
/// which is what a lost Spotify session looks like from inside (Joel,
/// 2026-09-25). Three: one unplayable track among playable ones is an
/// accident, three in a row is a wall.
const MAX_DRY_TRACKS: u32 = 3;

/// What each closeness means, from the farthest to the closest — the
/// words `ac` lays out while it asks (Joel, 2026-09-28). The **kinds** at
/// each level are not here: they belong to the catalog's own grid
/// ([0010](../docs/decisions/0010-revised-format-links-without-doors.md)),
/// which a fork may change, and are read from it.
const CLOSENESS: [(u8, &str); 5] = [
    (1, "a distant echo"),
    (2, "an influence, far back"),
    (3, "a family or a scene"),
    (4, "they go together"),
    (5, "almost the same universe"),
];

/// What a closeness means, in the words `ac` and `:suggest` lay out.
pub fn closeness_meaning(level: u8) -> &'static str {
    CLOSENESS.iter().find(|(at, _)| *at == level).map(|(_, words)| *words).unwrap_or("")
}

/// Whether to open the session again **now**, and with what wait if this
/// attempt fails in turn. `None` means hold: either an attempt is already
/// out — a zero wait marks it — or the backoff has not run out. Pure, so
/// the rhythm can be read without a Spotify session in the room.
fn next_attempt(
    retry: Option<(std::time::Instant, std::time::Duration)>,
    now: std::time::Instant,
) -> Option<std::time::Duration> {
    match retry {
        // one attempt at a time: the job that is out has to come back
        Some((_, wait)) if wait.is_zero() => None,
        Some((last, wait)) if now.duration_since(last) < wait => None,
        // it failed and the wait has run out: try again, and wait longer
        // next time
        Some((_, wait)) => Some((wait * 2).min(RECONNECT_MAX_WAIT)),
        // the first loss: at once
        None => Some(RECONNECT_FIRST_WAIT),
    }
}

/// How long to wait before opening the session again after a first
/// failure, and the ceiling the wait doubles up to: an access point that
/// is not coming back must not be asked once a second.
const RECONNECT_FIRST_WAIT: std::time::Duration = std::time::Duration::from_secs(5);
const RECONNECT_MAX_WAIT: std::time::Duration = std::time::Duration::from_secs(60);
/// How long one attempt is given. Without it a connection that never
/// answers would leave the retry marked "a job is out" for good, and the
/// session would never be tried again.
const RECONNECT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(20);

/// `fw` — how many far directions it proposes at once. Three, like the
/// branches it replaces in the column: the numbers stay the numbers.
const WANDER_BRANCHES: usize = 3;

/// `A` — how many tracks of an album get promoted at once. Four: an album
/// that carries the plays rarely has more that matter, and beyond that
/// nobody reads back what they just did.
const ALBUM_TOPS: usize = 4;

struct Live<'a> {
    /// Everything of the journey that is not this screen (0033).
    session: Session,
    /// What forkstify just said — cleared at every command, so a block (the
    /// leader, `?`) shows alone and whole.
    notices: std::cell::RefCell<Vec<String>>,
    tui: &'a mut Tui,
    /// The desktop's view of the player (MPRIS), and what it was last told
    /// — pushed from `paint`, like the screen (0021).
    mpris: Option<Rc<mpris_server::Player>>,
    mpris_shown: Shown,
    /// When the needle was last sampled by librespot, as last told: a new
    /// sample is a jump the desktop must hear about (`Seeked`).
    mpris_sampled: Option<std::time::Instant>,
    /// The axis is shown vertically: the arrows move a selection along it,
    /// and nothing changes until confirmed (Joel, 06/09/2026).
    /// Index in the axis: past, then the current track, then the queue.
    selection: Option<usize>,
    /// `c` opens the comfort dial; the previous value is kept so esc can
    /// give it back.
    comfort_before: Option<Comfort>,
    /// What is being typed: a half-done sequence, or a line after `/` or
    /// `:`. It is the only thing that moves at the bottom.
    typed: String,
    /// A block laid over the screen — the leader menu, `?`. It does not go
    /// down into the log: the bottom of the screen must not move.
    overlay: Option<(String, Vec<String>)>,
    /// The first line of the overlay shown — j/k, ↑↓, gg, G scroll it.
    overlay_scroll: usize,
    /// `:warm` asked for a harvest; the command handler is not async, the
    /// loop does it on the next turn.
    warm_requested: bool,
    /// `:wander [artist]` asked; the command handler is not async either.
    wander_requested: Option<String>,
    /// `ac` chose a target and now asks how close — or reopened a drawn
    /// connection to set it: the question stays until a digit, ⏎, `x` or
    /// esc (Joel, 2026-09-23).
    link_pending: Option<LinkPending>,
    /// `:suggest` — the screen of what the agent proposed, while open
    /// (2026-10-07). It takes the keyboard, like the `ac` question.
    suggest: Option<crate::suggest::Screen>,
    /// The waiting list, which is also the cache (local state).
    suggestions: crate::suggest::Store,
    /// The calls to the agent under way — by artist, or `*` for the
    /// orphans — with what they are about and since when: a second `aS`
    /// does not launch the same call again, and the toast stays up while
    /// one runs (Joel, 2026-10-07).
    suggesting: HashMap<String, (String, std::time::Instant)>,
    /// Enter on a track of the discography: a new seed, once the modal's
    /// sync handler has returned (Joel, 11/09/2026).
    start_requested: Option<Choice>,
    /// Enter on an album line of the discography: play the whole album as a
    /// new seed, once the modal's sync handler has returned (Joel, 14/09/2026).
    album_requested: Option<(String, String, Vec<(String, Option<String>)>)>,
    /// `:search <text>` asked for a search; same reason, same turn.
    search_requested: Option<String>,
    /// The search modal, when open.
    finder: Option<Finder>,
    size: usize,
    /// Where the needle is in the current track, as librespot last said it
    /// — extrapolated by the clock while it plays (maquette 2b).
    progress: Option<Progress>,
    /// The key helper is open: it follows the pending sequence level by
    /// level, and the key that completes a command closes it.
    help_open: bool,
    /// It opened on its own, because a namespace was typed — not on
    /// space. Then ⌫ closes it instead of going up to the entry level,
    /// which was never asked for (Joel, 23/09/2026).
    help_auto: bool,
    /// `ad` — the artist's discography, laid over the listening. It takes
    /// the keyboard while open: it is a modal, not a screen (Joel's call,
    /// 07/09/2026, maquette 1a).
    explore: Option<crate::explore::Explore>,
    /// Opening may ask for a harvest, and the keyboard is not async: the
    /// loop takes care of it on the next turn, as for `:warm`.
    explore_requested: bool,
    /// `:album` — `tA` spelled out, run by the loop (it is async).
    album_wanted: bool,
    /// Where a background push reports (0017): the loop says the result.
    sync_tx: tokio::sync::mpsc::UnboundedSender<Result<String, String>>,
    /// Where the network jobs report: a title resolved, a discography
    /// harvested. The screen shows first, the loop finishes the gesture
    /// when the answer comes (Joel, 08/09/2026).
    jobs_tx: tokio::sync::mpsc::UnboundedSender<Job>,
    /// Branches auto-chosen in a row without a single track reaching the
    /// speakers. A track that is region-locked ends the instant it starts,
    /// so a run of unplayable tracks would cycle branches forever without a
    /// sound (Joel, 11/09/2026). Reset the moment anything actually plays.
    dry_advances: u32,
    /// Tracks ended in a row with nothing played. Independent of
    /// `sound.alive()`, which librespot leaves false-negative when the
    /// connections to the access point drop quietly: the count is what the
    /// ear would notice, so it does not need the session to own up.
    dry_tracks: u32,
    /// The background warm-up (Joel, 2026-10-21): which artist it is
    /// matching, when it may take the next one, and the last time the
    /// player itself asked Spotify — the warm-up stays out of its way.
    warming: Option<String>,
    warm_next: std::time::Instant,
    spotify_used: std::cell::Cell<std::time::Instant>,
    /// Which screen is up: the home or the session. The session lives on
    /// under the home — the sound, the queue, the branches (Joel,
    /// 08/09/2026).
    screen: Screen,
    home: Home,
    /// The authorizations and the sync, for the home's header.
    status: Vec<(String, bool)>,
    /// The last thing said that deserves a toast, and when: the colored
    /// box at the bottom right, four seconds (Joel, 08/09/2026).
    toast: std::cell::RefCell<Option<(String, std::time::Instant, u64)>>,
    /// A generated artist offered as a new seed but not yet started: enter
    /// accepts, any other key declines (Joel, 11/09/2026).
    pending_seed: Option<(String, String, std::time::Instant)>,
    /// `:setup` / `:library`: the session closes and the setup opens on
    /// the catalog, then home comes back (workstream A, 20/09/2026).
    leave: Option<crate::setup::Replay>,
    /// `Cp` did its work — branch, worktree, commit, push — and waits for
    /// `y` to open the pull request through gh; any other key sends
    /// nothing (workstream B, 20/09/2026).
    pending_proposal: Option<crate::fork::Proposal>,
    /// The cards a `Cu` stopped on: `o` opens the first, `:catalog`
    /// resumes once git has them.
    conflicts: Vec<String>,
    /// A `Cd`, `Cp` or `Cu` is running off the loop: one at a time.
    catalog_busy: bool,
}

/// How long a toast stays — then it fades by itself on the tick.
const TOAST_SECONDS: u64 = 4;
/// The success toast of an offered seed lingers, so there is time to read
/// it and answer (Joel, 11/09/2026).
const SEED_OFFER_SECONDS: u64 = 12;

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Home,
    Session,
}

/// What a background job brings back.
enum Job {
    Resolved { title: String, artist: String, result: Resolved },
    /// `tA` outside the discography: the Spotify album of a recording.
    Album { stop: crate::engine::Stop, uri: String, result: Result<serde_json::Value, String> },
    Searched { query: String, result: Result<Vec<crate::spotify::SearchHit>, String> },
    /// `quiet`: fetched behind for a proposed branch, nobody asked —
    /// nothing to say, whatever comes back.
    Harvested { slug: String, result: Result<(Vec<crate::discography::TailTrack>, bool), String>, quiet: bool },
    Generated { slug: String, after: After, result: Result<crate::generate::Draft, String> },
    /// `ad` on a card with no `discography/` file: what MusicBrainz says
    /// the artist released (0029 §4), to write and commit.
    Released { slug: String, result: Result<crate::releases::Discography, String> },
    /// The card asked for already exists: nothing to generate, but what
    /// was meant for the artist still happens (Joel, 10/09/2026 — enter
    /// on "Kanye West" answered "Ye already has a card" and stopped).
    Existing { slug: String, after: After },
    /// The fresh card's vector (0019) — or why there is none; the card is
    /// adopted either way.
    Vectorized { slug: String, after: After, draft: crate::generate::Draft, vector: Result<Vec<f32>, String> },
    /// A session opened again after librespot lost the old one. Boxed:
    /// a `Sound` is far larger than the other answers, and every `Job`
    /// would carry the weight.
    Reconnected(Box<Result<crate::sound::Sound, String>>),
    /// The catalog gestures, run off the loop (workstream B).
    Diffed(Result<crate::fork::Diff, String>),
    Proposed(Result<crate::fork::Proposal, String>),
    Updated(Result<crate::fork::Update, String>),
    PullRequest(Result<String, String>),
    /// What the agent answered about one artist (`:suggest`).
    Suggested { key: String, ask: crate::suggest::Ask, result: Result<Vec<crate::suggest::Proposal>, String> },
}

/// What was meant for the artist **once it has a card**. Generation takes
/// a few seconds; the intent is kept with it, or the gesture would get
/// lost on the way.
enum After {
    /// The search: start from the artist, with this track as the opening
    /// if there was one.
    Play { title: Option<String>, uri: Option<String> },
    /// A gap branch: taken like the others, where the key asked for it.
    /// `proximity` is the link's, the branch's weight.
    Branch { when: When, reason: String, proximity: u8 },
    /// `fg<n>` — the card of a gap, and nothing queued: the gap turns into
    /// a branch on show, walked like the others, and the gaps are refreshed
    /// around the fresh card (Joel, 19–20/09/2026).
    Gap { reason: String, proximity: u8 },
    /// The card alone: the track is already in the queue (`ti` on an
    /// off-catalog track), it waits for nothing — it will be attached.
    Card,
    /// `ad` on an artist without a card: the card first, its discography
    /// as soon as it is there (Joel, 10/09/2026).
    Explore,
    /// `:generate <name> <mbid>` while something plays: the card is made
    /// but the journey is **not** started — it would wipe the current
    /// list. Instead a lingering toast offers it (Joel, 11/09/2026).
    Offer,
}

/// The needle: a position sampled at an instant, a duration, and whether
/// time is running. librespot only speaks at starts, pauses and seeks; the
/// seconds in between are ours to count.
struct Progress {
    position_ms: u32,
    duration_ms: u32,
    sampled: std::time::Instant,
    running: bool,
}

impl Progress {
    fn now(&self) -> (u32, u32) {
        let elapsed = if self.running { self.sampled.elapsed().as_millis() as u32 } else { 0 };
        let position = self.position_ms.saturating_add(elapsed);
        let position = if self.duration_ms > 0 { position.min(self.duration_ms) } else { position };
        (position, self.duration_ms)
    }
}

/// What a comfort value means, so the number is never alone on screen.
/// Names credited in a track title — "(feat. X)", "ft. X", "with X" —
/// so `ta` can show them without a network call (Joel, 14/09/2026).
fn featuring(title: &str) -> Option<String> {
    let low = title.to_lowercase();
    for tag in [" feat.", " feat ", " ft.", " ft ", " featuring ", " with "] {
        if let Some(pos) = low.find(tag) {
            let rest = title[pos + tag.len()..].trim();
            let rest = rest.trim_start_matches(['(', '[']).trim_end_matches([')', ']']);
            let rest = rest.trim();
            if !rest.is_empty() {
                return Some(rest.to_string());
            }
        }
    }
    None
}

/// The pull request's body for the confirmation: the new cards cut to
/// two lines and a count — the reviewer skims them, so does the author —
/// the edited ones whole, since those are the ones to read.
fn abridged_body(body: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut in_new = false;
    let mut shown = 0;
    let mut hidden = 0;
    for line in body.lines() {
        if line.starts_with("## ") {
            if hidden > 0 {
                out.push(format!("… {hidden} more, one line each"));
                hidden = 0;
            }
            in_new = line.starts_with("## New cards");
            shown = 0;
            out.push(line.to_string());
            continue;
        }
        if in_new && line.starts_with("- ") {
            if shown < 2 {
                shown += 1;
                out.push(line.to_string());
            } else {
                hidden += 1;
            }
            continue;
        }
        if in_new && line.is_empty() && hidden > 0 {
            out.push(format!("… {hidden} more, one line each"));
            hidden = 0;
        }
        out.push(line.to_string());
    }
    if hidden > 0 {
        out.push(format!("… {hidden} more, one line each"));
    }
    out
}

pub fn comfort_word(value: u8) -> &'static str {
    match value {
        5 => "cocoon",
        4 => "careful",
        3 => "balanced",
        2 => "curious",
        1 => "adventurous",
        _ => "exploration",
    }
}

/// A `/` search result: a catalog artist to branch from, or a Spotify track
/// to play (with its artist's slug when that artist has a card).
#[derive(Clone)]
enum Hit {
    Artist(String),
    /// `spotify`: the artist's id when the hit came from Spotify — what a
    /// card generated from it is identified by (23/09/2026).
    Track { title: String, artist: String, uri: String, slug: Option<String>, spotify: Option<String> },
}

/// One line of the search modal: what was found, how it shows.
#[derive(Clone)]
struct Found {
    hit: Hit,
    mark: char,
    note: String,
}

/// The search modal (Joel, 08/09/2026, maquette `Recherche.dc.html`) —
/// `:search` alone, or `ti` anchored to a position of the list. The
/// catalogue answers at every keystroke; Spotify answers behind, and its
/// group says "… querying" until it does.
struct Finder {
    /// `Some(at)` = `ti`, insert at index `at` of the queue.
    insert: Option<usize>,
    query: String,
    catalogue: Vec<Found>,
    /// `None` while Spotify is being asked; the `Err` is its excuse.
    spotify: Option<Result<Vec<Found>, String>>,
    /// The query the pending Spotify job was sent for: a late answer to an
    /// older query is dropped, so the list never jumps under the cursor.
    asked: String,
    cursor: usize,
    only_catalogue: bool,
    /// `ac`: this modal draws a connection from that artist (slug, name)
    /// instead of playing the chosen row (Joel, 14/09/2026, as `aL`).
    link_from: Option<(String, String)>,
    /// `ac`: the connections already drawn, on either side, listed first
    /// and marked — enter on one reopens its question (Joel, 23/09/2026).
    linked: Vec<Found>,
    /// Behind each of them, where it is held: (from, to, closeness).
    drawn: Vec<(String, String, u8)>,
}

/// A found row turned into a stop of the axis, holding the very recording
/// the row showed when the search gave its uri. `None` for an artist row:
/// there is no one track behind it.
fn stop_of(
    hit: &Hit,
    catalog: &Catalog,
    learned: &crate::learned::Learned,
) -> Option<crate::engine::Stop> {
    match hit {
        Hit::Track { title, artist, uri, slug, .. } => {
            // the like first (0018), then the card: a liked track queued
            // from the search wore the top's ♪, or the search's +
            let liked = slug.as_ref().is_some_and(|s| learned.track_liked(s, title));
            let source = match slug.as_ref().map(|s| &catalog.cards[s]) {
                Some(_) if liked => crate::engine::Source::Liked,
                Some(card) if card.tops.contains(title) => crate::engine::Source::Top,
                Some(_) => crate::engine::Source::Outside,
                None => crate::engine::Source::Offmap,
            };
            Some(crate::engine::Stop {
                slug: slug.clone().unwrap_or_default(),
                artist: artist.clone(),
                title: title.clone(),
                source,
                head: None,
                encore: false,
                uri: (!uri.is_empty()).then(|| uri.clone()),
            })
        }
        Hit::Artist(_) => None,
    }
}

fn found_line(f: &Found, catalogue: bool) -> crate::tui::FinderLine {
    let (title, artist) = match &f.hit {
        Hit::Artist(slug) => (slug.replace('-', " "), String::new()),
        Hit::Track { title, artist, .. } => (title.clone(), artist.clone()),
    };
    crate::tui::FinderLine::Row { catalogue, mark: f.mark, title, artist, note: f.note.clone() }
}

impl Finder {
    /// The links already there that the query keeps: all of them on an
    /// empty query, else those whose slug or name contains it.
    fn linked_rows(&self) -> Vec<&Found> {
        let query = crate::generate::fold_text(self.query.trim());
        self.linked
            .iter()
            .filter(|f| {
                query.is_empty()
                    || match &f.hit {
                        Hit::Artist(slug) => {
                            crate::generate::fold_text(slug).contains(&query)
                                || crate::generate::fold_text(&f.note).contains(&query)
                        }
                        _ => false,
                    }
            })
            .collect()
    }

    fn rows(&self) -> Vec<&Found> {
        let mut rows: Vec<&Found> = self.linked_rows();
        rows.extend(self.catalogue.iter());
        if !self.only_catalogue {
            if let Some(Ok(found)) = &self.spotify {
                rows.extend(found.iter());
            }
        }
        rows
    }
}

/// What came of trying to load one stop.
enum Load {
    Playing,
    /// Spotify has no such track: skip it, the walk goes on.
    Missing,
    /// The lookup never went through. The stop comes back untouched so the
    /// caller can put it away instead of losing it.
    Failed(crate::engine::Stop, String),
}

/// What came of trying to move forward.
enum Advance {
    Playing,
    /// Nothing left ahead — time to take a branch.
    Exhausted,
    /// An outage, not an end: the walk holds where it is.
    Blocked(String),
}

impl Live<'_> {
    /// Start a segment: record it, make it the future, play its first track.
    /// `opening` = the seed's own tops (already the first round, don't push).
    /// A segment that **opens** — a seed, a whole album, the artist `fu`
    /// backs up to. The queue is its own: these all start from nothing,
    /// and each one cleared it just before calling. A branch does not come
    /// through here; it has a `when` saying where it lands, and goes
    /// through `take_branch` (2026-09-30).
    async fn start_segment(
        &mut self,
        artists: Vec<String>,
        stops: Vec<crate::engine::Stop>,
        opening: bool,
    ) {
        if stops.is_empty() {
            return;
        }
        let tracks = stops.iter().map(|s| s.title.clone()).collect();
        if opening {
            self.session.rounds[0].tracks = tracks;
        } else {
            self.session.rounds.push(Round { artists, tracks });
        }
        self.session.timeline.queue = stops.into();
        if let Advance::Blocked(why) = self.advance().await {
            self.blocked(&why);
            return;
        }
        // branches for this segment are computed once, up front, so `1`-`3`
        // and `p` work anytime; they are only *shown* on the last track
        self.recompute();
        self.render();
    }

    /// Enqueue more of the current artist. `when` says where they land
    /// (0015): at the end of the branch, right after the current track, or
    /// right after it with the rest dropped.
    async fn encore(&mut self, count: usize, when: When) {
        // the encore's artist is the one of the highlighted line, else of
        // what plays (0020) — not the end of the chain of branches, which
        // is no longer what plays since choosing a branch queues it (Joel,
        // 09/09/2026). Off-catalog track: the last known artist, as for
        // the branches.
        let Some(stop) = self.target() else {
            say!(self, "(nothing playing)");
            return;
        };
        let Some(current) = self.card_of(&stop) else {
            say!(
                self,
                "({} has no card yet — its own is on its way, or :generate {})",
                stop.artist,
                stop.artist
            );
            return;
        };
        let (_, _, _, _, played) = self.state();
        // sanding is where depth is wanted: if the card's unplayed tops
        // cannot serve the whole request, go and get the tail first (0012 §1)
        let card = &self.session.catalog.cards[&current];
        let unplayed = card.tops.iter().filter(|t| !played.contains(*t)).count();
        let tail = if unplayed < count {
            match self.harvest(&current, false) {
                Ok(true) => None,
                Ok(false) => Some("its tail is coming — redo e<n> in a moment".to_string()),
                Err(why) => Some(why),
            }
        } else {
            None
        };
        let (_, _, _, _, played) = self.state();
        let mut stops = crate::engine::encore(
            &self.session.catalog,
            &current,
            &self.session.learned,
            &self.session.tail,
            self.session.comfort,
            &played,
            count,
            &mut self.session.rng,
        );
        for stop in &mut stops {
            stop.encore = true;
        }
        // the list shows what was added (↻): only speak when the request
        // is not served, and say why
        if stops.len() < count {
            let name = &self.session.catalog.cards[&current].name;
            let why = match tail {
                Some(why) => why,
                None if self.session.comfort.value() == 5 => "the tail is closed in cocoon (:comfort)".to_string(),
                None => "its tail is exhausted".to_string(),
            };
            match stops.len() {
                0 => say!(self, "(nothing unplayed left from {name} — {why})"),
                n => say!(self, "(only {n} from {name} — {why})"),
            }
        }
        if stops.is_empty() {
            return;
        }
        self.session.rounds.push(Round { artists: Vec::new(), tracks: stops.iter().map(|s| s.title.clone()).collect() });
        // `now` lands behind the highlighted line when it is still to
        // come (Joel, 09/09/2026), right after what plays otherwise
        let at = self.selection.and_then(|row| self.session.timeline.queued(row)).map_or(0, |at| at + 1);
        match when {
            When::EndOfBranch => self.session.timeline.queue.extend(stops),
            When::Now | When::NowForce => {
                if when == When::NowForce {
                    self.session.timeline.queue.truncate(at);
                }
                for (offset, stop) in stops.into_iter().enumerate() {
                    self.session.timeline.queue.insert(at + offset, stop);
                }
            }
        }
        self.render();
    }

    /// Start a journey from a seed — from the home, or at launch. It
    /// replaces the one that was playing: sound, list, branches, all of it.
    async fn start_journey(&mut self, choice: Choice) {
        let (seed, opening_track) = match choice {
            Choice::Artist(slug) => (slug, None),
            Choice::Track { slug, title, uri } => (slug, Some((title, uri))),
        };
        if self.session.timeline.current.is_some() {
            self.session.sound.stop();
        }
        self.session.timeline.current = None;
        self.session.loading = false;
        self.progress = None;
        self.session.timeline.past.clear();
        self.session.timeline.queue.clear();
        self.session.branches.clear();
        self.session.wandering = None;
        self.selection = None;
        self.overlay = None;
        self.help_open = false;
        self.explore = None;
        self.notices.borrow_mut().clear();
        self.session.rounds = vec![Round { artists: vec![seed.clone()], tracks: Vec::new() }];
        // opening: the chosen track first if the seed was one, then the
        // seed's own tops (Joel's call, 05/09: the seed can be both)
        let mut opening = crate::engine::encore(
            &self.session.catalog,
            &seed,
            &self.session.learned,
            &self.session.tail,
            self.session.comfort,
            &Default::default(),
            self.size,
            &mut self.session.rng,
        );
        if let Some((title, uri)) = opening_track {
            opening.retain(|stop| stop.title != title);
            // the glyph the track deserves, not "top" whatever it is: the
            // home's track seed is a **liked** one by construction
            // (Joel, 2026-09-29)
            let source =
                crate::engine::source_of(&self.session.catalog, &self.session.tail, &self.session.learned, &seed, &title);
            opening.insert(
                0,
                crate::engine::Stop {
                    slug: seed.clone(),
                    artist: self.session.catalog.cards[&seed].name.clone(),
                    title,
                    source,
                    head: None,
                    encore: false,
                    uri,
                },
            );
        }
        self.screen = Screen::Session;
        self.tui.clear();
        self.start_segment(vec![seed], opening, true).await;
    }

    /// Play a whole album as a new seed (⏎ on an album line of the
    /// discography, Joel 14/09/2026): its tracks open the journey in order,
    /// then the branches fork from the artist, as any seed.
    async fn start_album(&mut self, slug: &str, name: &str, titles: Vec<(String, Option<String>)>) {
        if self.session.timeline.current.is_some() {
            self.session.sound.stop();
        }
        self.session.timeline.current = None;
        self.session.loading = false;
        self.progress = None;
        self.session.timeline.past.clear();
        self.session.timeline.queue.clear();
        self.session.branches.clear();
        self.session.wandering = None;
        self.selection = None;
        self.overlay = None;
        self.help_open = false;
        self.explore = None;
        self.notices.borrow_mut().clear();
        let opening: Vec<crate::engine::Stop> = titles
            .into_iter()
            .map(|(title, uri)| crate::engine::Stop {
                slug: slug.to_string(),
                artist: name.to_string(),
                source: crate::engine::source_of(
                    &self.session.catalog,
                    &self.session.tail,
                    &self.session.learned,
                    slug,
                    &title,
                ),
                title,
                head: None,
                encore: false,
                uri,
            })
            .collect();
        self.session.rounds = vec![Round { artists: vec![slug.to_string()], tracks: Vec::new() }];
        self.screen = Screen::Session;
        self.tui.clear();
        say!(self, "▶ {name} — the whole album");
        self.start_segment(vec![slug.to_string()], opening, true).await;
    }

    /// A key at the home: the sound goes on underneath, `p` holds it, the
    /// rest is the home's grammar.
    async fn on_home_cmd(&mut self, cmd: Cmd) -> bool {
        if matches!(cmd, Cmd::PlayPause) {
            self.play_pause().await;
            return true;
        }
        // the key helper, as when listening (Joel, 10/09/2026): space opens
        // it, it follows the sequence, closes at the entry level, on esc,
        // or at the next gesture
        let was_help = self.help_open;
        let keeps_overlay = match &cmd {
            Cmd::Pending(_) | Cmd::Help(_) => true,
            Cmd::Typing(Some(line)) => line.starts_with(':'),
            Cmd::Up | Cmd::Down | Cmd::Auto => !self.help_open,
            _ => false,
        };
        if !keeps_overlay {
            self.overlay = None;
            self.overlay_scroll = 0;
            self.help_open = false;
        }
        match &cmd {
            Cmd::Help(namespace) => {
                if self.help_open && namespace.is_none() {
                    self.overlay = None;
                    self.help_open = false;
                } else {
                    self.help_open = true;
                    self.help_auto = false;
                    self.help(*namespace);
                }
                return true;
            }
            Cmd::Pending(seq) => self.follow_typing(seq),
            Cmd::Typing(Some(line)) => self.follow_line(line),
            // esc closes the help, and nothing else
            Cmd::Escape if was_help => return true,
            // every `:` command works here as when listening (Joel,
            // 23/09/2026): one table of commands, one helper for it
            Cmd::Colon(text) => {
                let text = text.clone();
                return self.run_colon(&text).await;
            }
            _ => {}
        }
        let live = !self.session.rounds.is_empty();
        // the track namespace and the horizontal axis work here as when
        // listening, on what plays underneath (Joel, 23/09/2026): the
        // collection holds artists and never highlights a track, so the
        // target rule (0020) lands on the playback foot. The branch, the
        // encores and the queue stay on the listening screen, which shows
        // them.
        match &cmd {
            Cmd::Track('i') if !live => {
                say!(self, "(nothing playing — ti inserts into a journey)");
                return true;
            }
            Cmd::Track(key) => {
                let key = *key;
                self.on_track_key(key).await;
                return true;
            }
            Cmd::Next if live => {
                self.next().await;
                return true;
            }
            Cmd::Prev if live => {
                self.back().await;
                return true;
            }
            Cmd::Next | Cmd::Prev => {
                say!(self, "(nothing playing)");
                return true;
            }
            Cmd::Fork { .. }
            | Cmd::ForkGenerate(_)
            | Cmd::Peek
            | Cmd::Reroll
            | Cmd::ForkUndo
            | Cmd::Wander
            | Cmd::Encore { .. }
            | Cmd::MoveDown
            | Cmd::MoveUp => {
                say!(self, "(f, e, J and K are for listening — r goes there)");
                return true;
            }
            _ => {}
        }
        // `cc` opens the dial here as when listening; the keys that follow
        // go to it before the home sees them
        if matches!(cmd, Cmd::ComfortMode) {
            self.comfort_before = Some(self.session.comfort);
            say!(self, "comfort zone — ↑↓ to adjust, enter confirms, esc cancels");
            return true;
        }
        // an artist measure taken at the home changes the branches of the
        // session playing underneath
        let measured = matches!(cmd, Cmd::Artist(_));
        let before = self.session.comfort.value();
        let outcome = self.home.on_cmd(cmd, &self.session.catalog, &mut self.session.learned, &mut self.session.comfort, live);
        if self.session.comfort.value() != before {
            crate::config::remember_comfort(self.session.comfort.value());
        }
        // what the home has to say goes in a toast, as when listening
        if let Some(said) = self.home.take_said() {
            say!(self, "{said}");
        }
        if measured && live {
            self.recompute();
        }
        match outcome {
            Outcome::Stay => {}
            Outcome::Back => {
                self.screen = Screen::Session;
                self.tui.clear();
            }
            Outcome::Start(choice) => self.start_journey(choice).await,
            Outcome::Resume(saved) => self.restore(saved).await,
            // `ad` on the highlighted line of the collection: the same
            // modal, laid over the home
            Outcome::Explore { slug, name } => self.open_explore_of(&slug, &name).await,
            // the rest of the `a` namespace, on the highlighted line: the
            // same code as when listening, what it says goes up to the
            // home's line
            Outcome::Artist { key, slug, name } => {
                let carded = slug.is_some();
                let stop = crate::engine::Stop {
                    slug: slug.unwrap_or_default(),
                    artist: name.clone(),
                    title: String::new(),
                    source: crate::engine::Source::Outside,
                    head: None,
                    encore: false,
                    uri: None,
                };
                if key == 'd' && !carded {
                    // 0016: arriving at an artist means making them a card
                    let slug = crate::generate::slugify(&name);
                    self.generate(&slug, Some(&name), None, None, After::Explore);
                } else if key != 'g' && !carded {
                    self.tell(format!("({name} has no card)"));
                } else {
                    // what it says already goes in a toast through `notice`
                    self.artist_action(key, stop);
                }
            }
            // read the same way as when listening: a MBID as the last word
            // counts from the home too (Joel, 09/09/2026)
            Outcome::Generate(asked) => self.generate_asked(&asked),
            Outcome::Quit => return false,
        }
        true
    }

    /// Load a stop as the current track. If the cache knows its address it
    /// plays now; otherwise it is **shown now and looked up behind** — the
    /// screen never waits for Spotify (Joel, 08/09/2026). The answer comes
    /// back through `Job::Resolved`.
    async fn load_stop(&mut self, stop: crate::engine::Stop) -> Load {
        // No session to Spotify, no track: the address may be in hand and
        // librespot still has nothing to open it with. This is a fault of
        // the connection, not of these tracks, so it holds the queue like
        // any other — the whole list used to march by in silence instead
        // (Joel, 2026-09-25, and the same wall that morning: eight
        // connections to the access point fell to none while the playlist
        // emptied). `alive()` was drawn in the header and read nowhere else.
        if !self.session.sound.alive() {
            self.session.web_ok = false;
            return Load::Failed(stop, "the session to Spotify is gone".to_string());
        }
        let heading = format!("▶ {} {} — {}", stop.source.mark(), stop.title, stop.artist);
        let artist_id = self.artist_id_of(&stop.slug);
        // the recording the gesture named first, then the artist's own
        // discography: harvested by id, it cannot hand over a namesake's
        // track, which the title search can
        let known = match stop.uri.clone().or_else(|| self.tail_uri(&stop.slug, &stop.title)) {
            Some(uri) => Some(Resolved::Track(uri)),
            None => self
                .session
                .web
                .try_lock()
                .ok()
                .and_then(|web| web.cached(&stop.title, &stop.artist, artist_id.as_deref())),
        };
        match known {
            Some(Resolved::Track(uri)) => match SpotifyUri::from_uri(&uri) {
                Ok(track) => {
                    // nothing to say: the screen's footer already announces
                    // what plays, saying it again made a duplicate (Joel,
                    // 07/09/2026)
                    self.session.sound.play(track);
                    self.session.timeline.current = Some(stop);
                    self.session.loading = false;
                    Load::Playing
                }
                Err(_) => {
                    say!(self, "{heading} — unreadable uri, skipping");
                    Load::Missing
                }
            },
            Some(Resolved::Absent) => {
                say!(self, "{heading} — not found on Spotify, skipping");
                Load::Missing
            }
            Some(Resolved::Failed(why)) => {
                self.session.web_ok = false;
                Load::Failed(stop, why)
            }
            None => {
                // an identified card without its tail yet: the discography
                // is fetched first, and the track resolved from it when it
                // lands (`Job::Harvested`); the title search only if it
                // cannot be — the search took "The Answer" by Boo to The
                // Boo Radleys (Joel, 23/09/2026)
                let harvesting = artist_id.is_some() && matches!(self.harvest(&stop.slug, true), Ok(false));
                if !harvesting {
                    self.spawn_resolve(&stop.title, &stop.artist, artist_id);
                }
                self.session.timeline.current = Some(stop);
                self.session.loading = true;
                Load::Playing
            }
        }
    }

    /// The Spotify id of the artist behind a stop, when its card carries
    /// one: what the resolution holds the search's hits to (23/09/2026).
    fn artist_id_of(&self, slug: &str) -> Option<String> {
        self.session.catalog.cards.get(slug).and_then(|card| card.spotify.clone())
    }

    /// Ask Spotify for a track's address, off the loop. The cache inside
    /// `WebApi` remembers the answer; the loop hears of it as a job.
    fn spawn_resolve(&self, title: &str, artist: &str, artist_id: Option<String>) {
        self.spotify_used.set(std::time::Instant::now());
        let web = self.session.web.clone();
        let tx = self.jobs_tx.clone();
        let (title, artist) = (title.to_string(), artist.to_string());
        tokio::task::spawn_local(async move {
            let result = web.lock().await.resolve(&title, &artist, artist_id.as_deref()).await;
            let _ = tx.send(Job::Resolved { title, artist, result });
        });
    }

    /// A job came back: finish the gesture it was part of.
    async fn on_job(&mut self, job: Job) {
        match job {
            // answered by the loop, which alone can swap the event channel
            Job::Reconnected(_) => {}
            Job::Album { stop, uri, result } => {
                let album = match result {
                    Ok(album) => album,
                    Err(why) => {
                        say!(self, "⏹ the album of {} — {why}", stop.title);
                        return;
                    }
                };
                let tracks = crate::discography::tail_of_album(&album);
                if tracks.is_empty() {
                    say!(self, "(the album of {} — nothing playable)", stop.title);
                    return;
                }
                let card = self.session.catalog.cards.get(&stop.slug);
                let name = card.map_or(stop.artist.clone(), |c| c.name.clone());
                let tops = card.map(|c| c.tops.clone()).unwrap_or_default();
                let playing = self.session.timeline.current.as_ref().map(|s| s.title.clone());
                let mut screen = crate::explore::Explore::alone(&stop.slug, &name, &tops, &tracks, &self.session.learned, playing.as_deref());
                screen.aim(Some(&uri), &stop.title);
                crate::keys::set_modal(true);
                self.explore = Some(screen);
            }
            Job::Resolved { title, artist, result } => {
                let is_current = self.session.loading
                    && self.session.timeline.current.as_ref().is_some_and(|s| s.title == title && s.artist == artist);
                if !is_current {
                    // a prefetch, or a track we already skipped: the cache
                    // is warm, that was the point
                    return;
                }
                self.session.loading = false;
                // the api answered, whatever it answered — only a failure
                // to reach it says otherwise
                self.session.web_ok = !matches!(result, Resolved::Failed(_));
                let heading = format!("▶ {title} — {artist}");
                match result {
                    Resolved::Track(uri) => match SpotifyUri::from_uri(&uri) {
                        Ok(track) => self.session.sound.play(track),
                        Err(_) => {
                            say!(self, "{heading} — unreadable uri, skipping");
                            self.session.timeline.current = None;
                            self.next().await;
                        }
                    },
                    Resolved::Absent => {
                        say!(self, "{heading} — not found on Spotify, skipping");
                        self.session.timeline.current = None;
                        self.next().await;
                    }
                    Resolved::Failed(why) => {
                        if let Some(stop) = self.session.timeline.current.take() {
                            self.session.timeline.queue.push_front(stop);
                        }
                        self.blocked(&why);
                    }
                }
            }
            Job::Searched { query, result } => {
                let Some(finder) = self.finder.as_mut() else { return };
                if finder.asked != query {
                    return;
                }
                finder.spotify = Some(result.map(|tracks| {
                    tracks
                        .into_iter()
                        .map(|hit| {
                            let slug = self.session.catalog.search_names(&hit.artist, 1).into_iter().next();
                            // album, year and length first: that is what
                            // tells the Olympia take from the studio one
                            let mut note: Vec<String> = Vec::new();
                            if !hit.album.is_empty() {
                                note.push(hit.album.clone());
                            }
                            if !hit.year.is_empty() {
                                note.push(hit.year.clone());
                            }
                            if hit.duration_ms > 0 {
                                let secs = hit.duration_ms / 1000;
                                note.push(format!("{}:{:02}", secs / 60, secs % 60));
                            }
                            note.push(if slug.is_some() { "branches next" } else { "⏎ generates the card" }.to_string());
                            let spotify = (!hit.artist_id.is_empty()).then(|| hit.artist_id.clone());
                            Found {
                                hit: Hit::Track { title: hit.title, artist: hit.artist, uri: hit.uri, slug, spotify },
                                mark: '~',
                                note: note.join(" · "),
                            }
                        })
                        .collect()
                }));
            }
            Job::Harvested { slug, result, quiet } => {
                self.session.harvesting.remove(&slug);
                if self.warming.as_deref() == Some(slug.as_str()) {
                    self.warming = None;
                    // a match that failed or came back short is most often
                    // the rate limit: the warm-up steps back ten minutes
                    if !matches!(&result, Ok((_, true))) {
                        self.warm_next = std::time::Instant::now() + std::time::Duration::from_secs(600);
                    }
                }
                let name = self.session.catalog.cards.get(&slug).map(|c| c.name.clone()).unwrap_or(slug.clone());
                let result = result.map(|(tracks, complete)| {
                    // the branches on the table keep their tracks: a list
                    // that changes under the eyes is not wanted (Joel,
                    // 11/09/2026) — the tail serves the next draws
                    self.session.tail.keep(&slug, tracks.clone(), complete);
                    tracks
                });
                // a track shown and waiting on this very harvest: from the
                // tail now, or the title search as a last resort
                if self.session.loading && self.session.timeline.current.as_ref().is_some_and(|s| s.slug == slug) {
                    let (title, artist) = self.session.timeline.current.as_ref().map(|s| (s.title.clone(), s.artist.clone())).unwrap();
                    match self.tail_uri(&slug, &title).and_then(|uri| SpotifyUri::from_uri(&uri).ok()) {
                        Some(track) => {
                            self.session.loading = false;
                            self.session.sound.play(track);
                        }
                        None => {
                            let artist_id = self.artist_id_of(&slug);
                            self.spawn_resolve(&title, &artist, artist_id);
                        }
                    }
                }
                match result {
                    Ok(tracks) => {
                        let count = tracks.len();
                        match self.explore.as_mut().filter(|s| s.slug == slug && !s.lone) {
                            Some(_) => {
                                let shown = self.discography_view(&slug);
                                if let Some(screen) = self.explore.as_mut().filter(|s| s.slug == slug && !s.lone) {
                                    screen.reload(&shown, &self.session.learned);
                                    // an incomplete match: the rest is still coming
                                    screen.loading = !self.session.tail.fresh(&slug);
                                }
                            }
                            None if quiet => {}
                            // 0 tracks is not a success: Spotify answered but
                            // gave nothing — usually the card's spotify id is
                            // off (Joel, 14/09/2026)
                            None if count == 0 => say!(self, "⚑ discography of {name} — nothing matched on Spotify: its Spotify id may be wrong in the card"),
                            None => say!(self, "✓ discography of {name} — {count} tracks matched on Spotify"),
                        }
                    }
                    Err(why) => match self.explore.as_mut().filter(|s| s.slug == slug) {
                        Some(screen) => {
                            screen.loading = false;
                            screen.notice = format!("⏹ discography — {why}");
                        }
                        None if quiet => {}
                        None => say!(self, "⏹ discography of {name} — {why}"),
                    },
                }
            }
            Job::Generated { slug, after, result } => {
                let draft = match result {
                    Ok(draft) => draft,
                    Err(why) => {
                        self.session.generating.remove(&slug);
                        self.mark_pending();
                        return self.tell(format!(
                            "⏹ {} — {why}",
                            crate::generate::pretty(&slug)
                        ));
                    }
                };
                // the vector, behind (0019): the text is composed now, from
                // the catalog as it is, the model runs off the loop
                let text = match toml::from_str::<crate::catalog::Card>(&draft.toml) {
                    Ok(card) => crate::embed::text_of(&slug, &card, &self.session.catalog.cards),
                    Err(_) => String::new(),
                };
                if !crate::embed::model_cached() {
                    self.tell(format!("… vector of {} — first run: the model is downloading (241 MB)", draft.name));
                }
                let tx = self.jobs_tx.clone();
                let reported = slug.clone();
                tokio::task::spawn_local(async move {
                    let vector = tokio::task::spawn_blocking(move || {
                        crate::embed::embed(&[text]).map(|mut v| v.remove(0))
                    })
                    .await
                    .unwrap_or_else(|e| Err(format!("vectorization was interrupted ({e})")));
                    let _ = tx.send(Job::Vectorized { slug: reported, after, draft, vector });
                });
            }
            Job::Vectorized { slug, after, draft, vector } => {
                self.session.generating.remove(&slug);
                let (name, tops, links) = (draft.name.clone(), draft.tops, draft.links);
                let releases = draft.discography.as_ref().map_or(0, |d| d.releases.len());
                let caveats = draft.caveats.join(" · ");
                let (vector, no_vector) = match vector {
                    Ok(v) => (Some(v), None),
                    Err(why) => (None, Some(why)),
                };
                let replaced = self.session.catalog.cards.get(&slug).map(|c| c.name.clone());
                let learned_dropped = match self.adopt(draft, vector) {
                    Ok(dropped) => dropped,
                    Err(why) => {
                        self.mark_pending();
                        return self.tell(format!("⏹ card of {name} — {why}"));
                    }
                };
                // the card now exists for the engine: the link that asked
                // for it is no longer a gap
                self.session.missing.retain(|m| m.slug != slug);
                let mut done = match replaced {
                    Some(old) => format!("✓ {name} — card regenerated (was {old}): {tops} top(s), {links} link(s)"),
                    None => format!("✓ {name} — generated card: {tops} top(s), {links} link(s)"),
                };
                if releases > 0 {
                    done.push_str(&format!(", {releases} release(s)"));
                }
                if !caveats.is_empty() {
                    done.push_str(&format!(" ({caveats})"));
                }
                match no_vector {
                    None => done.push_str(" · vector computed"),
                    Some(why) => done.push_str(&format!(" · no vector ({why}): navigating by the graph")),
                }
                if learned_dropped {
                    done.push_str(" · learned of the old artist dropped");
                }
                self.tell(done);
                // what is already on the axis for this artist — a track
                // inserted off-catalog, maybe playing right now — joins its
                // card: the measures finally have somewhere to write
                self.attach_stops(&slug);
                self.after_card(&slug, &name, after).await;
            }
            Job::Diffed(result) => {
                self.catalog_busy = false;
                match result {
                    Ok(diff) => {
                        let title = format!("C diff — {}", if diff.is_empty() { "nothing beyond the reference".to_string() } else { format!("{} card(s) beyond the reference", diff.new.len() + diff.edited.len()) });
                        self.overlay = Some((title, diff.lines(usize::MAX)));
                    }
                    Err(why) => self.tell(format!("⏹ diff: {why}")),
                }
            }
            Job::Proposed(result) => {
                self.catalog_busy = false;
                match result {
                    Ok(proposal) => {
                        if let Some(url) = &proposal.existing {
                            // one proposal open at a time: the push updated it
                            self.tell(format!("↻ proposal updated — {url}"));
                            return;
                        }
                        if !proposal.through_gh {
                            self.tell(format!("→ gh not found or not logged in: the comparison page opened in the browser — {} cards, {} → {}: read, then click", proposal.count, proposal.head, proposal.upstream));
                            return;
                        }
                        // the question first, in sight — the body was
                        // pushing it under the fold (Joel, 20/09/2026);
                        // the new cards are abridged as on the mockup, Cd
                        // has them all
                        let mut lines = vec![
                            "✓ fetch upstream · worktree proposal, from upstream/main".to_string(),
                            format!("✓ commit {} · push --force", proposal.title),
                            "  the learned goes on committing on main meanwhile".to_string(),
                            String::new(),
                            format!("from   {}  →  {}:main", proposal.head, proposal.upstream),
                            format!("title  {}", proposal.title),
                            String::new(),
                            format!(
                                "↻ open the pull request?  y — any other key sends nothing, the pushed branch stays  (gh logged in{})",
                                proposal.account.as_ref().map(|a| format!(" — {a}")).unwrap_or_default()
                            ),
                            format!("gh pr create --head {}", proposal.head),
                            String::new(),
                        ];
                        lines.extend(abridged_body(&proposal.body).into_iter().map(|l| format!("  {l}")));
                        lines.push(String::new());
                        lines.push("  the reference's action checks the toml, the unique mbids, the slugs and the link targets;".to_string());
                        lines.push("  new cards only: it merges on its own once green — an edited card waits for a reader".to_string());
                        self.overlay = Some(("C propose — the pull request, as it will leave".into(), lines));
                        self.pending_proposal = Some(proposal);
                    }
                    Err(why) => self.tell(format!("⏹ propose: {why}")),
                }
            }
            Job::PullRequest(result) => match result {
                Ok(url) => self.tell(format!("✓ pull request opened — {url}")),
                Err(why) => self.tell(format!("⏹ pull request: {why}")),
            },
            Job::Suggested { key, ask, result } => self.suggested(key, ask, result),
            Job::Updated(result) => {
                self.catalog_busy = false;
                match result {
                    Ok(update) if update.conflicts.is_empty() => {
                        self.conflicts.clear();
                        // the session owns its catalog: a card that arrived
                        // from the reference may fill a gap on show
                        if update.cards > 0 {
                            match Catalog::load(&self.session.catalog_dir) {
                                Ok(mut catalog) => {
                                    self.session.learned.weave_into(&mut catalog);
                                    self.session.catalog = catalog;
                                    self.recompute();
                                }
                                Err(why) => self.tell(format!("⏹ catalog not reloaded: {why} — relaunch")),
                            }
                        }
                        self.tell(format!("⇅ {}", update.word));
                    }
                    Ok(update) => {
                        let mut lines = vec!["conflict on cards/ — the merge is stopped, the hand is yours".to_string(), String::new()];
                        for (slug, why) in &update.conflicts {
                            lines.push(format!("  ⊘ {slug} — {why}"));
                        }
                        lines.push(String::new());
                        lines.push("the other cards are merged and wait in the index. nothing lost, nothing overwritten — the learned is not concerned.".to_string());
                        lines.push(String::new());
                        lines.push("  o         open the first card in $EDITOR — added once resolved".to_string());
                        lines.push("  :catalog  resume — the merge completes, the index regenerates".to_string());
                        lines.push("  git merge --abort, by hand, to give it up".to_string());
                        self.conflicts = update.conflicts.iter().map(|(slug, _)| slug.clone()).collect();
                        self.overlay = Some(("C update — stopped on cards".into(), lines));
                    }
                    Err(why) => self.tell(format!("⏹ update: {why}")),
                }
            }
            Job::Released { slug, result } => {
                self.session.releasing.remove(&slug);
                let name = self.session.catalog.cards.get(&slug).map(|c| c.name.clone()).unwrap_or_else(|| crate::generate::pretty(&slug));
                let watching = self.explore.as_ref().is_some_and(|s| s.slug == slug);
                match result.and_then(|d| crate::releases::commit_one(&self.session.catalog_dir, &slug, &d)) {
                    Ok(Some(n)) => {
                        say!(self, "✓ discography of {name} — {n} release(s) from MusicBrainz, committed");
                        // what plays it comes next: the Spotify match
                        if let Err(why) = self.harvest(&slug, !watching) {
                            say!(self, "⏹ {why}");
                        }
                    }
                    Ok(None) => {
                        say!(self, "(discography of {name} — MusicBrainz keeps no release: tops only)");
                        if let Some(screen) = self.explore.as_mut().filter(|s| s.slug == slug) {
                            screen.loading = false;
                        }
                    }
                    Err(why) => {
                        say!(self, "⏹ discography of {name} (MusicBrainz) — {why}");
                        if let Some(screen) = self.explore.as_mut().filter(|s| s.slug == slug) {
                            screen.loading = false;
                        }
                    }
                }
            }
            Job::Existing { slug, after } => {
                let name = self.session.catalog.cards.get(&slug).map(|c| c.name.clone()).unwrap_or(slug.clone());
                self.after_card(&slug, &name, after).await;
            }
        }
    }

    /// What was meant for the artist, now that the card is there — fresh
    /// from the generator or found in the catalogue.
    async fn after_card(&mut self, slug: &str, name: &str, after: After) {
        match after {
            After::Play { title, uri } => self.play_fresh(slug, title, uri).await,
            After::Branch { when, reason, proximity } => self.branch_to(slug, when, reason, proximity).await,
            After::Gap { reason, proximity } => {
                match self.branch_of(slug, reason, proximity) {
                    Some(branch) => {
                        self.session.branches.push(branch);
                        let n = self.session.branches.len();
                        self.tell(format!("✓ {name} — card ready · branch {n}"));
                    }
                    None => self.tell(format!("✓ {name} — card ready, but nothing of it plays yet")),
                }
                self.refresh_gaps(slug);
            }
            After::Card => self.paint(),
            After::Explore => self.open_explore_of(slug, name).await,
            After::Offer => {
                self.pending_seed = Some((slug.to_string(), name.to_string(), std::time::Instant::now()));
                self.linger(
                    format!("✓ {name} — card ready. ⏎ starts from them (replaces what plays); any other key keeps the current list"),
                    SEED_OFFER_SECONDS,
                );
            }
        }
    }

    /// What the header shows of the connections — asked, not read off the
    /// disk. `Status::read()` only ever checked that a credentials file
    /// exists, and a file stays there when the session is long gone (Joel,
    /// 2026-09-25: nothing played all morning under a green tick).
    fn status_now(&self) -> Vec<(String, bool)> {
        let sound = self.session.sound.alive();
        let mut rows = vec![
            (
                if sound {
                    "✓ librespot".to_string()
                } else {
                    // it opens again by itself now: what the header owes
                    // the reader is what is going on, not an order
                    "⟳ librespot — session lost, opening it again".to_string()
                },
                sound,
            ),
            (if self.session.web_ok { "✓ api web" } else { "⏹ api web — no answer" }.to_string(), self.session.web_ok),
        ];
        // whatever the caller put after those two — the sync word — is its
        // own business and stays as it was given
        rows.extend(self.status.iter().skip(2).cloned());
        rows
    }

    /// Say something, whatever the screen: **everything is said in a
    /// toast**, under the home as when listening (Joel, 10/09/2026). A
    /// background job may finish on either — generation takes a few
    /// seconds, and the screen may have changed meanwhile.
    fn tell(&mut self, what: String) {
        // under the home as when listening: a toast (Joel, 10/09/2026)
        say!(self, "{what}");
    }

    /// Carry over to the shown gaps what the session is generating, so the
    /// column says it instead of staying mute.
    fn mark_pending(&mut self) {
        for missing in &mut self.session.missing {
            missing.pending = self.session.generating.contains(&missing.slug);
        }
    }

    /// Bring a fresh card into the session: the disk, the commit — it is an
    /// edit (0013) — then the catalog **in memory**, without which it would
    /// only exist at the next launch. Over a card that exists, this is a
    /// regeneration: the file is rewritten, the commit says who it was, and
    /// when the artist behind the slug changed, what was learned about the
    /// old one goes in the same commit (Joel, 23/09/2026). Returns whether
    /// it did.
    fn adopt(&mut self, draft: crate::generate::Draft, vector: Option<Vec<f32>>) -> Result<bool, String> {
        let card: crate::catalog::Card = toml::from_str(&draft.toml)
            .map_err(|e| format!("the composed card does not read back ({e})"))?;
        // the text the vector came from, fingerprinted into the index so a
        // later regeneration knows this line is current (2026-09-21)
        let text = crate::embed::text_of(&draft.slug, &card, &self.session.catalog.cards);
        let (mut edit, identity_changed) = match self.session.catalog.cards.get(&draft.slug) {
            Some(old) => crate::edit::regenerate_card(
                &self.session.catalog_dir,
                &draft.slug,
                &draft.name,
                &draft.toml,
                draft.tops,
                draft.links,
                &old.name,
            )?,
            None => (
                crate::edit::create_card(
                    &self.session.catalog_dir,
                    &draft.slug,
                    &draft.name,
                    &draft.toml,
                    draft.tops,
                    draft.links,
                )?,
                false,
            ),
        };
        // 0026: the `audience` links that waited for this card are checked
        // now, after `text` — which is what the vector came from, so the
        // index records it as it was and knows when to catch up
        crate::edit::confirm_audience(&self.session.catalog_dir, &mut edit, &draft.slug, &card.tags, &mut self.session.catalog.cards)?;
        let mut learned_dropped = false;
        if identity_changed {
            if let Some(path) = self.session.learned.forget(&draft.slug) {
                edit.removed.push(path);
                edit.body = Some(format!(
                    "{}\nlearned/ of the old artist dropped.",
                    edit.body.take().unwrap_or_default()
                ));
                learned_dropped = true;
            }
        }
        // the discography too (0027, 0028 §3); a regeneration that found
        // none keeps the old file — unless the artist changed
        let discography = crate::releases::path_of(&self.session.catalog_dir, &draft.slug);
        match &draft.discography {
            Some(d) => edit.also.push(crate::releases::write_file(&self.session.catalog_dir, &draft.slug, d)?),
            None if identity_changed && discography.exists() => {
                std::fs::remove_file(&discography).map_err(|e| format!("old discography not removed ({e})"))?;
                edit.removed.push(discography);
            }
            None => {}
        }
        // the vector goes in the same commit (0019): the index shipped with
        // the fork never lags behind its cards
        if let Some(vector) = &vector {
            edit.also.push(crate::embed::write_vector(&self.session.catalog_dir, &draft.slug, &text, vector)?);
        }
        crate::edit::commit(&self.session.catalog_dir, &edit)?;
        self.session.catalog.cards.insert(draft.slug.clone(), card);
        if let Some(vector) = vector {
            self.session.catalog.vectors.insert(draft.slug, vector);
        }
        Ok(learned_dropped)
    }

    /// Ask for the card of an artist who has none. Four network calls and
    /// the one-second gap MusicBrainz demands: it runs in the background,
    /// like a discography harvest, and the screen does not wait for it.
    ///
    /// Over an artist who **has** a card, an explicit `mbid` regenerates
    /// it from the sources (Joel, 23/09/2026 — the `boo` card was Boo! of
    /// South Africa); without one, the card stands and what was meant for
    /// the artist happens anyway. `spotify` is the id the caller holds;
    /// when it holds none, the library's, if the artist is in the
    /// collection.
    fn generate(&mut self, slug: &str, hint: Option<&str>, mbid: Option<&str>, spotify: Option<&str>, after: After) {
        let existing = self.session.catalog.cards.get(slug).map(|c| c.name.clone());
        if let Some(name) = &existing {
            if mbid.is_none() {
                // nothing to generate: what was meant for the artist still
                // happens, by the same path as a fresh card
                self.tell(format!("({name} already has a card)"));
                let _ = self.jobs_tx.send(Job::Existing { slug: slug.to_string(), after });
                return;
            }
        }
        if !self.session.generating.insert(slug.to_string()) {
            let name = crate::generate::pretty(slug);
            self.tell(format!("(the card of {name} is already underway)"));
            return;
        }
        self.mark_pending();
        let name = hint.map(String::from).unwrap_or_else(|| crate::generate::pretty(slug));
        match &existing {
            Some(old) => self.tell(format!("… card of {name} — regenerating (was {old}), musicbrainz then deezer")),
            None => self.tell(format!("… card of {name} — musicbrainz then deezer, a few seconds")),
        }
        let known = crate::generate::Known::of(&self.session.catalog);
        let spotify = spotify.map(String::from).or_else(|| self.session.learned.spotify_of(slug));
        let (asked, hint, mbid) = (slug.to_string(), hint.map(String::from), mbid.map(String::from));
        let reported = asked.clone();
        let tx = self.jobs_tx.clone();
        tokio::task::spawn_local(async move {
            let result = tokio::task::spawn_blocking(move || {
                let mut draft = crate::generate::draft(&asked, hint.as_deref(), mbid.as_deref(), spotify.as_deref(), &known)?;
                // the discography is born in the card's commit (0027), when
                // MusicBrainz answers; otherwise `ad` harvests it later
                match crate::releases::harvest(&draft.mbid) {
                    Ok(d) if !d.releases.is_empty() => draft.discography = Some(d),
                    Ok(_) => {}
                    Err(why) => draft.caveats.push(format!("no discography ({why})")),
                }
                Ok(draft)
            })
            .await
            .unwrap_or_else(|e| Err(format!("generation was interrupted ({e})")));
            let _ = tx.send(Job::Generated { slug: reported, after, result });
        });
    }

    /// `:generate <name> [mbid] [spotify-id]`, from either screen: the name
    /// as typed, then the ids, told apart by their shape — a MusicBrainz id
    /// in place of the search by name, a Spotify id to put in the card and
    /// to hold the search to (Joel, 23/09/2026). An artist proposed as a
    /// gap takes its branch instead of a jump. Over an existing card, the
    /// MBID is what regenerates it: a Spotify id alone is not an identity
    /// (0009).
    fn generate_asked(&mut self, asked: &str) {
        let mut words: Vec<&str> = asked.split_whitespace().collect();
        let (mut mbid, mut spotify) = (None, None);
        for _ in 0..2 {
            match words.last() {
                Some(last) if crate::generate::is_mbid(last) && mbid.is_none() => {
                    mbid = words.pop().map(str::to_lowercase);
                }
                Some(last) if crate::generate::is_spotify_id(last) && spotify.is_none() => {
                    spotify = words.pop().map(String::from);
                }
                _ => break,
            }
        }
        let name = words.join(" ");
        if name.is_empty() {
            self.tell("usage: :generate <artist name> [mbid] [spotify-id]".to_string());
            return;
        }
        let slug = crate::generate::slugify(&name);
        if let Some(card) = self.session.catalog.cards.get(&slug).filter(|_| mbid.is_none()) {
            self.tell(format!(
                "({} already has a card — :generate {name} <mbid> [spotify-id] regenerates it)",
                card.name
            ));
            return;
        }
        let after = match self.session.missing.iter().find(|m| m.slug == slug) {
            Some(missing) => After::Branch {
                when: When::EndOfBranch,
                reason: missing.why.clone(),
                proximity: missing.proximity,
            },
            // with an mbid, over a running list, do not overwrite it: make
            // the card and offer the seed instead (Joel, 11/09/2026)
            None if mbid.is_some() && (self.session.timeline.current.is_some() || !self.session.timeline.queue.is_empty()) => After::Offer,
            None => After::Play { title: None, uri: None },
        };
        self.generate(&slug, Some(&name), mbid.as_deref(), spotify.as_deref(), after);
    }

    /// Give the stops of an artist who just got a card their slug: they
    /// were inserted from a Spotify search, off the map, under the name the
    /// card was asked for (Joel, 10/09/2026 — `tl` said "nothing to learn"
    /// on a track that was playing).
    fn attach_stops(&mut self, slug: &str) {
        let Some(card) = self.session.catalog.cards.get(slug) else { return };
        let tops = card.tops.clone();
        let learned = &self.session.learned;
        let stops = self.session.timeline.past.iter_mut().chain(self.session.timeline.current.iter_mut()).chain(self.session.timeline.queue.iter_mut());
        for stop in stops {
            if stop.slug.is_empty() && crate::generate::slugify(&stop.artist) == slug {
                stop.slug = slug.to_string();
                // the like first (0018), then the card
                stop.source = if learned.track_liked(slug, &stop.title) {
                    crate::engine::Source::Liked
                } else if tops.contains(&stop.title) {
                    crate::engine::Source::Top
                } else {
                    crate::engine::Source::Outside
                };
            }
        }
    }

    /// A card was just born and we wanted to hear it: from the home the
    /// journey starts there, in session it plays right away — which is what
    /// `:search` already does with a catalog artist.
    async fn play_fresh(&mut self, slug: &str, title: Option<String>, uri: Option<String>) {
        if self.screen == Screen::Home {
            let choice = match title {
                Some(title) => Choice::Track { slug: slug.to_string(), title, uri: None },
                None => Choice::Artist(slug.to_string()),
            };
            self.start_journey(choice).await;
            return;
        }
        let card = &self.session.catalog.cards[slug];
        let stop = match title {
            Some(title) => crate::engine::Stop {
                slug: slug.to_string(),
                artist: card.name.clone(),
                title: title.clone(),
                // the like first (0018), then the card
                source: if self.session.learned.track_liked(slug, &title) {
                    crate::engine::Source::Liked
                } else if card.tops.contains(&title) {
                    crate::engine::Source::Top
                } else {
                    crate::engine::Source::Outside
                },
                head: None,
                encore: false,
                uri: None,
            },
            None => {
                let (_, _, _, _, played) = self.state();
                let mut stops = crate::engine::encore(
                    &self.session.catalog, slug, &self.session.learned, &self.session.tail, self.session.comfort, &played, 1,
                    &mut self.session.rng,
                );
                let Some(stop) = stops.pop() else {
                    say!(self, "(nothing to play from {})", card.name);
                    return;
                };
                stop
            }
        };
        let artists = vec![slug.to_string()];
        match uri {
            Some(uri) => self.play_uri(artists, stop, &uri).await,
            None => self.play_stop_now(artists, stop).await,
        }
    }

    /// A gap branch just got its card: from now on it is taken like any
    /// other — **walked** like any other, the fresh card leading and other
    /// artists after it, not an encore of the head (Joel, 20/09/2026).
    async fn branch_to(&mut self, slug: &str, when: When, reason: String, proximity: u8) {
        let Some(branch) = self.branch_of(slug, reason, proximity) else {
            say!(self, "(nothing to play from {})", self.session.catalog.cards[slug].name);
            return;
        };
        self.take_branch(branch, when).await;
        self.render();
    }

    /// The branch a fresh card leads, from where the playlist stands.
    fn branch_of(&mut self, slug: &str, reason: String, proximity: u8) -> Option<crate::engine::Branch> {
        let (context, _, _, visited, played) = self.state();
        crate::engine::branch_from(
            &self.session.catalog, &context, slug, reason, proximity as f32, &self.session.learned, &self.session.tail,
            self.session.comfort, &visited, &played, self.size, &mut self.session.rng,
        )
    }

    /// An outage stops the walk rather than turning every remaining track
    /// into a "not found". Nothing is lost — the queue kept its head.
    fn blocked(&self, why: &str) {
        say!(self, "\n⏹ playback interrupted: {why}.");
        say!(self, "   The track stays at the head of the queue — j to retry.");
        if self.session.sound.alive() {
            say!(self, "   If it persists: q then relaunch — the Spotify");
            say!(self, "   authorization is asked again by itself if it expired.");
        } else {
            // it opens again by itself now (Joel, 2026-09-29): what the
            // reader needs is what is going on, not an order
            say!(self, "   The session opens again by itself and the walk");
            say!(self, "   picks up here — nothing to relaunch.");
        }
    }

    /// Move to the next track (the current one falls into the past). No
    /// recursion — the caller decides what to do with the outcome (keeps
    /// the async futures sized).
    async fn advance(&mut self) -> Advance {
        if let Some(current) = self.session.timeline.current.take() {
            // a track that never played does not enter the past
            if !self.session.loading {
                self.session.timeline.past.push(current);
            }
        }
        self.session.loading = false;
        while let Some(stop) = self.session.timeline.queue.pop_front() {
            match self.load_stop(stop).await {
                Load::Playing => return Advance::Playing,
                Load::Missing => {}
                Load::Failed(stop, why) => {
                    // a fault that has nothing to do with these tracks must
                    // not consume them: put the head back and hold
                    self.session.timeline.queue.push_front(stop);
                    return Advance::Blocked(why);
                }
            }
        }
        Advance::Exhausted
    }

    /// Step back to the previous track, like a player's "previous". The
    /// current track goes back to the front of the queue so `j` returns to it.
    async fn back(&mut self) {
        // like any player: "previous" first restarts the current track,
        // and only goes back to the previous one a second time — or when
        // still at its start (Joel, 08/09/2026)
        let position = self.progress.as_ref().map_or(0, |p| p.now().0);
        if self.session.timeline.current.is_some() && !self.session.loading && position > RESTART_AFTER_MS {
            self.session.sound.restart();
            return;
        }
        let interrupted = self.session.timeline.current.take();
        loop {
            match self.session.timeline.past.pop() {
                Some(previous) => match self.load_stop(previous).await {
                    Load::Playing => {
                        if let Some(current) = interrupted {
                            self.session.timeline.queue.push_front(current);
                        }
                        return;
                    }
                    Load::Missing => {}
                    Load::Failed(stop, why) => {
                        // keep the past intact, stay where we were
                        self.session.timeline.past.push(stop);
                        self.session.timeline.current = interrupted;
                        self.blocked(&why);
                        return;
                    }
                },
                None => {
                    self.session.timeline.current = interrupted;
                    say!(self, "(already at the first track)");
                    return;
                }
            }
        }
    }

    /// Move on from the current track: a branch chosen during it starts now
    /// (this is where a deferred choice fires); otherwise the segment plays
    /// its next track, and when it runs out the music auto-advances.
    /// Since choosing a branch **adds** it to the queue, there is no
    /// "pending" branch anymore: everything decided is in the queue.
    async fn next(&mut self) {
        match self.advance().await {
            Advance::Playing => {}
            // nothing ahead and nothing prepared: draw
            Advance::Exhausted => self.auto_advance().await,
            Advance::Blocked(why) => self.blocked(&why),
        }
    }

    async fn on_track_over(&mut self, finished: bool, refused: bool) {
        // read before clearing: what the track had played says whether it
        // ended on its own or was cut short
        let played_ms = self.progress.as_ref().map_or(0, |p| p.now().0);
        self.progress = None;
        // A track that ends without having played is not a skip we asked
        // for, and it used to pass in silence — a whole morning of tracks
        // marching by with nothing said (Joel, 2026-09-25). A stop we
        // caused lands here too, but always with a position behind it.
        if !finished {
            if let Some(stop) = self.session.timeline.current.clone() {
                if refused {
                    say!(self, "\n⏹ {} — {}: Spotify would not play it here, skipped", stop.title, stop.artist);
                } else if played_ms == 0 {
                    say!(self, "\n⏹ {} — {}: nothing came out, skipped", stop.title, stop.artist);
                }
            }
        }
        // three in a row and it is not the tracks: the session is gone,
        // or Spotify is refusing everything. Stop, keep what is left, and
        // say it — the list used to empty in silence (Joel, 2026-09-25).
        // A track we cut short ourselves has a position behind it, so only
        // a silent one counts.
        if !finished && played_ms == 0 {
            self.dry_tracks += 1;
            if self.dry_tracks >= MAX_DRY_TRACKS {
                self.dry_tracks = 0;
                if let Some(stop) = self.session.timeline.current.take() {
                    self.session.timeline.queue.push_front(stop);
                }
                self.blocked(&format!("{MAX_DRY_TRACKS} tracks in a row came out silent"));
                self.render();
                return;
            }
        }
        // a track played through is the only thing that counts as a listen
        if finished {
            if let Some(stop) = self.session.timeline.current.clone() {
                if !stop.slug.is_empty() {
                    self.session.learned.played(&stop.slug, &stop.title);
                }
            }
        }
        self.next().await;
    }

    /// The journey's state, with what the learned layer excludes folded in.
    /// The engine already excludes by slug (`visited`) and by title
    /// (`played`); a ban rides those channels rather than a new parameter
    /// threaded through every call.
    ///
    /// The playlist as it stands comes first (Joel, 17/09/2026): what `ti`
    /// inserted, what the discography's `e` queued, a line moved with
    /// `J`/`K` — none of it enters a round, and `fr` proposed from the
    /// last round instead of from the end of the list. So the context is
    /// the list's last segment, its artists join the universe, and every
    /// title on the axis — past, current, queue — counts as played. The
    /// rounds remain the fallback (nothing known on the axis) and the
    /// ledger `fu` pops.
    fn state(&self) -> (Vec<String>, String, Vec<String>, HashSet<String>, HashSet<String>) {
        let (mut context, mut current, mut universe, mut visited, mut played) =
            state_of(&self.session.rounds);
        visited.extend(self.session.learned.banned_artists().cloned());
        played.extend(self.session.learned.banned_tracks().cloned());
        let axis = || self.session.timeline.axis();
        played.extend(axis().map(|stop| stop.title.clone()));
        for stop in axis().filter(|stop| self.session.catalog.cards.contains_key(&stop.slug)) {
            if !universe.contains(&stop.slug) {
                universe.push(stop.slug.clone());
            }
            visited.insert(stop.slug.clone());
        }
        let segment = crate::engine::segment_of(axis(), |slug| self.session.catalog.cards.contains_key(slug));
        if let Some(last) = segment.last() {
            current = last.clone();
            context = segment;
        }
        (context, current, universe, visited, played)
    }

    /// Start a chosen branch (records it, plays its first track, shows it).
    /// Show what plays now and what comes next; on the segment's last track,
    /// show the branches instead of an empty "up next" (Joel, 04/09/2026).
    /// The axis and the panel are drawn from the state: nothing is left to
    /// print here. The method stays as an anchor for the existing calls.
    fn render(&self) {}

    /// Resolve the *next* track's uri ahead of time so the transition is
    /// instant instead of waiting on `/v1/search` when the current track
    /// ends. The next track is a pending branch's first stop if one is
    /// waiting, otherwise the head of the queue; nothing to do at an
    /// undecided last track (we don't guess the auto-pick — later, maybe).
    /// resolve() caches, so this is a no-op once warmed.
    async fn prefetch_next(&mut self) {
        let Some(stop) = self.session.timeline.queue.front() else { return };
        let (slug, title, artist) = (stop.slug.clone(), stop.title.clone(), stop.artist.clone());
        if self.tail_uri(&slug, &title).is_some() {
            return;
        }
        let artist_id = self.artist_id_of(&slug);
        // an identified card: its discography is what the track will be
        // resolved from, so that is what to fetch ahead
        if artist_id.is_some() && !self.session.tail.has(&slug) {
            let _ = self.harvest(&slug, true);
            return;
        }
        // already known, or lock held by a call in flight: nothing to launch
        let known = self
            .session
            .web
            .try_lock()
            .map(|web| web.cached(&title, &artist, artist_id.as_deref()).is_some())
            .unwrap_or(true);
        if !known {
            self.spawn_resolve(&title, &artist, artist_id);
        }
    }

    /// The address of a card's top in the artist's harvested discography,
    /// when the tail is there and names it.
    fn tail_uri(&self, slug: &str, title: &str) -> Option<String> {
        if slug.is_empty() {
            return None;
        }
        crate::discography::find(self.session.tail.of(slug), title).map(|t| t.uri.clone())
    }

    /// See the branches on demand, wherever we are in the segment (`p`).
    /// A richer "preview then pick ahead" belongs to the future GUI.
    /// `fp` — the panel no longer hides, it is always on the right. The key
    /// stays to say so rather than do nothing.
    fn preview(&self) {
        say!(self, "the branches are always shown, on the right");
    }

    /// Play an exact Spotify uri now (from `/` search), as a fresh segment.
    async fn play_uri(&mut self, round_artists: Vec<String>, stop: crate::engine::Stop, uri: &str) {
        let Ok(track) = SpotifyUri::from_uri(uri) else {
            say!(self, "unreadable uri, not playing");
            return;
        };
        if let Some(current) = self.session.timeline.current.take() {
            self.session.timeline.past.push(current);
        }
        let off_map = round_artists.is_empty();
        self.session.rounds.push(Round { artists: round_artists, tracks: vec![stop.title.clone()] });
        self.session.timeline.queue.clear();
        say!(self, "\n▶ {} {} — {}", stop.source.mark(), stop.title, stop.artist);
        self.session.sound.play(track);
        self.session.timeline.current = Some(stop);
        if off_map {
            say!(self, "(off-catalog — the branches will start again from the last known artist)");
        }
        self.recompute();
        self.render();
    }

    /// A media-key / MPRIS control, mapped to the same actions as the keys.
    async fn on_control(&mut self, control: Control) {
        match control {
            Control::Next => self.next().await,
            Control::Previous => {
                self.back().await;
                self.render();
            }
            Control::PlayPause => self.play_pause().await,
            // `Play` and `Pause` are not the toggle: they say which one
            // they want, and repeating them changes nothing
            Control::Play => self.set_paused(false).await,
            Control::Pause => self.set_paused(true).await,
            Control::Stop => {
                self.session.paused = true;
                self.session.sound.stop();
                // the Stopped event we just caused must not be read as a
                // track ending (which would advance) — drop the current id
                self.session.current_request_id = None;
                say!(self, "\n⏹ stopped");
            }
        }
    }

    fn recompute(&mut self) {
        // no session: no branch to propose — the home recomputes only when
        // one is live, and an edit made there must not ask for more
        if self.session.rounds.is_empty() {
            self.session.branches.clear();
            self.session.missing.clear();
            return;
        }
        let (context, _, universe, visited, played) = self.state();
        match self.session.wandering.clone() {
            // a `fw` stands: the column holds the far directions, track
            // after track, until `f<n>` takes one or `fr` gives the
            // playlist's own back (Joel, 28/09/2026)
            Some(target) => {
                self.session.branches = crate::engine::wander(
                    &self.session.catalog, &context, &universe, target.as_deref(), &self.session.learned,
                    &self.session.tail, self.session.comfort, &visited, &played, self.size, WANDER_BRANCHES,
                    &mut self.session.rng,
                );
                // a wander leaves the universe on purpose: the gaps around
                // the artist we are leaving have nothing to say about it
                self.session.missing.clear();
            }
            None => {
                self.session.branches = crate::engine::propose(
                    &self.session.catalog, &context, &universe, &self.session.learned, &self.session.tail, self.session.comfort,
                    &visited, &played, self.size, &mut self.session.rng,
                );
                // the links that lead nowhere: no longer thrown away, they
                // are proposed (0016 — on-the-fly generation)
                self.session.missing = crate::engine::missing_neighbors(&self.session.catalog, &context, &visited);
                self.session.missing.truncate(3);
            }
        }
        // "less often" / "more often" ride on the branches that
        // start with the artist concerned (0014)
        for branch in &mut self.session.branches {
            if let Some(first) = branch.artists.first() {
                branch.weight *= self.session.learned.weight(first);
            }
        }
        self.mark_pending();
        self.harvest_proposed();
    }

    /// The tails of the artists the proposed branches walk through, fetched
    /// behind as soon as the dial opens (Joel, 11/09/2026: at comfort 3 the
    /// tail never came up — a branch never went to get it, only `e<n>`,
    /// `:warm` and `ad` did). One request per artist, cached for good;
    /// a card without a Spotify id is simply skipped.
    fn harvest_proposed(&mut self) {
        if !self.session.comfort.wants_tail() {
            return;
        }
        let slugs: Vec<String> = self
            .session
            .branches
            .iter()
            .flat_map(|branch| branch.artists.iter().cloned())
            .filter(|slug| !self.session.tail.has(slug))
            .collect();
        for slug in slugs {
            let _ = self.harvest(&slug, true);
        }
    }

    /// Take a branch (by weight) and start playing it. The draw is over the
    /// branches *on show*: proposing three then playing a fourth made
    /// "enter" unreadable (Joel, 05/09/2026).
    async fn auto_advance(&mut self) {
        // a wall of unplayable tracks (region-locked, pulled from Spotify)
        // must not spin the branches forever with nothing on air: after a
        // few dry rounds, stop and hand it back (Joel, 11/09/2026)
        if self.dry_advances >= MAX_DRY_ADVANCES {
            self.dry_advances = 0;
            say!(self, "\n(nothing would play — {MAX_DRY_ADVANCES} branches in a row went silent.");
            say!(self, "   Tracks may be unavailable in your region. f<n> to pick, or q.)");
            return;
        }
        self.dry_advances += 1;
        if self.session.branches.is_empty() {
            // a gap is not a branch: it needs the network before it can
            // play, and a random draw does not keep anyone waiting (0016)
            match self.session.missing.len() {
                0 => say!(self, "\n(dead end — u to go back, q to quit)"),
                n => say!(
                    self,
                    "\n(nothing to play right away — {n} card(s) to generate, f1 to f{n})"
                ),
            }
            return;
        }
        let weights: Vec<f32> = self.session.branches.iter().map(|b| b.weight.max(0.1)).collect();
        let index = WeightedIndex::new(&weights).unwrap().sample(&mut self.session.rng);
        let branch = self.session.branches.swap_remove(index);
        self.take_branch(branch, When::EndOfBranch).await;
    }

    /// Choosing a branch **adds it to what is already decided** instead of
    /// replacing it (Joel, 06/09/2026): chain a few choices and the rest of
    /// the evening is set. The next branches are then proposed from the
    /// **end** of the queue, not from what plays — the "chain" of the
    /// mockups.
    async fn choose(&mut self, n: usize, when: When) {
        // gaps are numbered after the branches: choosing one asks for its
        // card, and the branch is taken when it arrives
        if n > self.session.branches.len() && n <= self.session.branches.len() + self.session.missing.len() {
            let missing = &self.session.missing[n - self.session.branches.len() - 1];
            let (slug, reason, proximity) = (missing.slug.clone(), missing.why.clone(), missing.proximity);
            self.generate(&slug, None, None, None, After::Branch { when, reason, proximity });
            return;
        }
        if n == 0 || n > self.session.branches.len() {
            say!(self, "choice not understood");
            return;
        }
        let branch = self.session.branches.remove(n - 1);
        self.take_branch(branch, when).await;
    }

    /// `fg<n>` — the card of gap n, without taking it: the gap becomes a
    /// branch on show, and the column stays as it was read. `f<n>` still
    /// takes it when the card is there (Joel, 19/09/2026).
    fn generate_gap(&mut self, n: usize) {
        if n >= 1 && n <= self.session.branches.len() {
            say!(self, "(branch {n} has a card already — f{n} takes it)");
            return;
        }
        if n == 0 || n > self.session.branches.len() + self.session.missing.len() {
            say!(self, "choice not understood");
            return;
        }
        let missing = &self.session.missing[n - self.session.branches.len() - 1];
        let (slug, reason, proximity) = (missing.slug.clone(), missing.why.clone(), missing.proximity);
        self.generate(&slug, None, None, None, After::Gap { reason, proximity });
    }

    /// The gaps, computed again around the context **and** a fresh card:
    /// its own links to the void show in turn — the catalog growing along
    /// its links, one step further. The next recompute reads the playlist
    /// as it stands, like `fr` (Joel, 20/09/2026).
    fn refresh_gaps(&mut self, fresh: &str) {
        let (mut context, _, _, visited, _) = self.state();
        if !context.iter().any(|slug| slug == fresh) {
            context.push(fresh.to_string());
        }
        self.session.missing = crate::engine::missing_neighbors(&self.session.catalog, &context, &visited);
        self.session.missing.retain(|m| !self.session.branches.iter().any(|b| b.artists.first() == Some(&m.slug)));
        self.session.missing.truncate(3);
        self.mark_pending();
    }

    /// Put a branch in the queue, where the key asked for it. Separate from
    /// `choose` because a generated card comes by the same path, several
    /// seconds after the keystroke.
    async fn take_branch(&mut self, branch: crate::engine::Branch, when: When) {
        // a branch taken settles where we go: the wander, if one stood, has
        // done its job and the next directions read the playlist again
        self.session.wandering = None;
        // nothing on air — the seed has not started, or a fault left the
        // walk holding: the branch has to be *started*, not only queued.
        // It used to go through `start_segment`, which **replaced the
        // queue** for anything but `fn<n>`: a branch taken between two
        // tracks, or after a block, threw away everything still to come
        // (Joel, 2026-09-30 — `f1` ate the last Drake track). Where the
        // branch lands is `when`'s business, here as anywhere.
        let starting = self.session.timeline.current.is_none();
        let mut stops = branch.stops;
        if let Some(first) = stops.first_mut() {
            // only the first track carries the name: it is the one that
            // opens the branch on screen
            first.head = Some(crate::engine::Head {
                label: branch.label.clone(),
                reason: branch.reason.clone(),
            });
        }
        // nothing to say: the branch shows in the list with its reason
        // (Joel, 07/09/2026 — the footer never grows)
        self.session.rounds.push(Round {
            artists: branch.artists,
            tracks: stops.iter().map(|s| s.title.clone()).collect(),
        });
        match when {
            When::EndOfBranch => {
                self.session.timeline.queue.extend(stops);
            }
            When::Now => {
                for stop in stops.into_iter().rev() {
                    self.session.timeline.queue.push_front(stop);
                }
            }
            When::NowForce => {
                self.session.timeline.queue.clear();
                self.session.timeline.queue.extend(stops);
            }
        }
        if starting {
            if let Advance::Blocked(why) = self.advance().await {
                self.blocked(&why);
            }
        }
        // the next directions start from where the queue ends
        self.recompute();
        self.render();
    }

    /// `x` — remove the track under the selection from the queue. It can
    /// still be proposed: not a ban, a "not tonight".
    /// `J` / `K` — the highlighted line moves one step down or up the
    /// queue. Only what is up next moves: the past is a story, the current
    /// track is nailed. The branch name travels with its track. It shows
    /// in the numbering, it is not said.
    fn move_selected(&mut self, step: isize) {
        let Some(index) = self.selection else {
            say!(self, "(nothing selected — ↑↓ to choose)");
            return;
        };
        match self.session.timeline.move_queued(index, step) {
            Ok(row) => self.selection = Some(row),
            Err(Refused::NotQueued) => say!(self, "(only what is up next can be moved)"),
            Err(Refused::AtEnd) => {}
        }
    }

    fn drop_selected(&mut self) {
        let Some(index) = self.selection else {
            say!(self, "(nothing selected — ↑↓ to choose)");
            return;
        };
        if !self.drop_line(index) {
            say!(self, "(only what is up next can be removed)");
        }
    }

    /// Take line `index` of the axis out of the queue. False when the line
    /// is not queued — the past is a story, the current track is nailed.
    fn drop_line(&mut self, index: usize) -> bool {
        if self.session.timeline.remove_queued(index).is_err() {
            return false;
        }
        self.clamp_selection();
        true
    }

    /// One parsed command (0015). Returns false to quit.
    async fn on_cmd(&mut self, cmd: Cmd) -> bool {
        // the search modal takes the keyboard on both screens: it opens
        // from the home too (Joel, 09/09/2026)
        if self.finder.is_some() {
            return self.on_finder_key(cmd).await;
        }
        // the agent's proposals take the keyboard while their screen is
        // open, on both screens (2026-10-07)
        if self.suggest.is_some() {
            self.on_suggest_key(cmd);
            return true;
        }
        // the discography modal too: it has its own table (keys.rs), and
        // opens from the home as from the listening (Joel, 10/09/2026)
        if self.explore.is_some() && self.comfort_before.is_none() {
            let go = self.on_explore_key(cmd);
            if let Some(choice) = self.start_requested.take() {
                self.start_journey(choice).await;
            }
            if let Some((slug, name, titles)) = self.album_requested.take() {
                self.start_album(&slug, &name, titles).await;
            }
            return go;
        }
        // the comfort dial takes over everything else — on the home too:
        // the home used to swallow the arrows (Joel, 11/09/2026)
        if self.comfort_before.is_some() {
            self.notices.borrow_mut().clear();
            return self.on_comfort_key(cmd);
        }
        // an overlay longer than the screen scrolls — j/k, the arrows,
        // gg and G — instead of moving the axis under it (Joel, 20/09/2026)
        if let Some((_, lines)) = self.overlay.as_ref().filter(|_| !self.help_open) {
            let max = crate::tui::overlay_scroll_max(lines.len(), self.tui_height());
            let scrolled = match &cmd {
                Cmd::Down => Some(self.overlay_scroll.saturating_add(1)),
                Cmd::Up => Some(self.overlay_scroll.saturating_sub(1)),
                Cmd::Top => Some(0),
                Cmd::Bottom => Some(max),
                Cmd::Unknown(seq) if seq == "j" => Some(self.overlay_scroll.saturating_add(1)),
                Cmd::Unknown(seq) if seq == "k" => Some(self.overlay_scroll.saturating_sub(1)),
                _ => None,
            };
            if let Some(to) = scrolled {
                self.overlay_scroll = to.min(max);
                return true;
            }
        }
        // a proposal waits for its answer: y opens the pull request,
        // anything else sends nothing (Joel, 19/09/2026)
        if self.pending_proposal.is_some() && !matches!(cmd, Cmd::Pending(_) | Cmd::Typing(_) | Cmd::Help(_)) {
            let proposal = self.pending_proposal.take().expect("pending");
            self.overlay = None;
            if matches!(&cmd, Cmd::Unknown(seq) if seq == "y") {
                self.tell("… gh pr create".to_string());
                let tx = self.jobs_tx.clone();
                tokio::task::spawn_local(async move {
                    let result = tokio::task::spawn_blocking(move || crate::fork::create_pull_request(&proposal))
                        .await
                        .unwrap_or_else(|e| Err(format!("interrupted ({e})")));
                    let _ = tx.send(Job::PullRequest(result));
                });
            } else {
                self.tell("(nothing sent — the pushed branch stays, Cp again to ask once more)".to_string());
            }
            return true;
        }
        // the catalog namespace works on both screens (workstream B)
        if let Cmd::Catalog(key) = cmd {
            self.overlay = None;
            self.help_open = false;
            self.catalog_gesture(key);
            return true;
        }
        if matches!(cmd, Cmd::Open) {
            self.overlay = None;
            self.open_conflict();
            return true;
        }
        // `aL` is waiting on a proximity: here a digit says how close, not
        // which branch to take (Joel, 2026-09-23)
        if let Some(pending) = self.link_pending.as_mut() {
            self.notices.borrow_mut().clear();
            match cmd {
                Cmd::Digit(n) if (1..=5).contains(&n) => self.write_connection(n as u8),
                // a notch at a time, as the comfort dial moves (Joel,
                // 23/09/2026 — "h and l, the neovim way")
                Cmd::Prev | Cmd::Down => pending.proximity = (pending.proximity - 1).max(1),
                Cmd::Next | Cmd::Up => pending.proximity = (pending.proximity + 1).min(5),
                Cmd::Auto => {
                    let proximity = pending.proximity;
                    self.write_connection(proximity);
                }
                Cmd::Remove if pending.drawn => self.undraw_connection(),
                Cmd::Escape | Cmd::Remove => {
                    let drawn = self.link_pending.take().is_some_and(|p| p.drawn);
                    if drawn {
                        say!(self, "(connection left as it was)");
                    } else {
                        say!(self, "(connection dropped, nothing drawn)");
                    }
                }
                _ => say!(self, "(h l move, a digit jumps · ⏎ · x · esc)"),
            }
            return true;
        }
        if self.screen == Screen::Home {
            return self.on_home_cmd(cmd).await;
        }
        self.notices.borrow_mut().clear();
        // a block laid over the screen falls at the next gesture — except
        // the key helper, which follows the pending sequence until it
        // completes
        let keeps_overlay = match &cmd {
            Cmd::Pending(_) | Cmd::Help(_) => true,
            Cmd::Typing(Some(line)) => line.starts_with(':'),
            Cmd::Up | Cmd::Down | Cmd::Auto => !self.help_open,
            _ => false,
        };
        if !keeps_overlay {
            self.overlay = None;
            self.overlay_scroll = 0;
            self.help_open = false;
        }
        // a fresh :generate offered a new seed: ⏎ accepts and starts from
        // them, anything else declines and does its own thing; the offer
        // expires with its toast (Joel, 11/09/2026)
        if let Some((slug, _, at)) = &self.pending_seed {
            let fresh = at.elapsed().as_secs() < SEED_OFFER_SECONDS;
            if fresh && matches!(cmd, Cmd::Auto) {
                let slug = slug.clone();
                self.pending_seed = None;
                self.start_journey(Choice::Artist(slug)).await;
                return true;
            }
            self.pending_seed = None;
        }
        // what is typed is only displayed: no action
        match &cmd {
            Cmd::Pending(seq) => {
                self.typed = seq.clone();
                self.follow_typing(seq);
                return true;
            }
            Cmd::Typing(line) => {
                self.typed = line.clone().unwrap_or_default();
                if let Some(line) = line {
                    self.follow_line(line);
                }
                return true;
            }
            Cmd::Unknown(seq) => {
                self.typed.clear();
                say!(self, "(unknown: {seq})");
                return true;
            }
            _ => self.typed.clear(),
        }
        // while `/` results are on screen, a digit picks one of them rather
        // than a branch; anything else dismisses them
        match cmd {
            // `q` no longer quits: it gives the home back, the listening
            // goes on underneath and `r` brings it back (Joel, 08/09/2026)
            Cmd::Quit => {
                self.remember();
                self.screen = Screen::Home;
                self.tui.clear();
            }
            // enter plays what is selected; without a selection it keeps
            // its usual meaning — "choose for me"
            Cmd::Auto => match self.selection.take() {
                Some(index) => self.play_at(index).await,
                None => self.auto_advance().await,
            },
            Cmd::Up => self.move_selection(-1),
            // both ends of the axis: the start of the evening, or the end
            // of what is decided
            Cmd::Top => self.selection = Some(0),
            Cmd::Bottom => self.selection = Some(self.axis_len().saturating_sub(1)),
            Cmd::Down => self.move_selection(1),
            Cmd::Escape => {
                self.selection = None;
                self.overlay = None;
            }
            Cmd::Remove => self.drop_selected(),
            Cmd::MoveDown => self.move_selected(1),
            Cmd::MoveUp => self.move_selected(-1),
            // the page keys only mean something in a long list: the
            // discography's albums
            Cmd::PageDown | Cmd::PageUp => {}
            Cmd::ComfortMode => {
                self.comfort_before = Some(self.session.comfort);
                say!(self, "comfort zone — ↑↓ to adjust, enter confirms, esc cancels");
            }
            // c<n>: the comfort zone in one go (Joel, 08/09/2026)
            Cmd::Comfort(n) => self.colon(&format!("comfort {n}")),

            // --- f, the branch namespace ---
            Cmd::Digit(n) => self.choose(n, When::EndOfBranch).await,
            Cmd::Fork { branch, when } => self.choose(branch, when).await,
            Cmd::ForkGenerate(n) => self.generate_gap(n),
            Cmd::Peek => self.preview(),
            Cmd::Reroll => {
                // after a `fw`, `fr` is what puts the wander down and reads
                // the playlist again (Joel, 28/09/2026)
                let wandering = self.session.wandering.take().is_some();
                self.recompute();
                if wandering {
                    say!(self, "\n\u{21bb} branches from the playlist again:");
                } else {
                    say!(self, "\n\u{21bb} other branches:");
                }
                self.preview();
            }
            Cmd::ForkUndo => self.fork_undo().await,

            // --- e, encore ---
            Cmd::Encore { count, when } => self.encore(count, when).await,

            // --- navigation ---
            Cmd::Next => self.next().await,
            Cmd::Prev => {
                self.back().await;
                self.render();
            }
            Cmd::PlayPause => self.play_pause().await,
            Cmd::Help(namespace) => {
                // space opens the help, and closes it at the entry level;
                // esc closes it from anywhere
                if self.help_open && namespace.is_none() {
                    self.overlay = None;
                    self.help_open = false;
                } else {
                    self.help_open = true;
                    self.help_auto = false;
                    self.help(namespace);
                }
            }

            // `/` filters a list — the collection, the discography; there
            // is none here, and searching is `:search` (Joel, 08/09/2026)
            Cmd::Search(query) => say!(self, "(/ filters a list — to search: :search {query})"),

            // --- decided (0015), not wired yet ---
            Cmd::Track(k) => self.on_track_key(k).await,
            Cmd::Artist(k) => self.on_artist_key(k),
            // the reader turns `fw` into the `:wander ` line; a bare Wander
            // can only come from elsewhere — it wanders far
            Cmd::Wander => self.wander(""),
            // two home keys, with no use once listening
            Cmd::Resume => say!(self, "\n(r is for the home: here, fu backs up one branch)"),
            Cmd::Browse => say!(self, "\n(b is for the home: here, the sound is already on)"),
            // already handled above: they only display
            Cmd::Pending(_) | Cmd::Typing(_) | Cmd::Unknown(_) => {}
            Cmd::Sort => say!(self, "(s sorts the collection, at the home)"),
            // a modal's keys: outside of it, they have no purpose
            Cmd::Enqueue | Cmd::Filter | Cmd::AlbumTop | Cmd::AlbumQueue | Cmd::AlbumNow
            | Cmd::Undo => {
                say!(self, "(ad opens the discography: these keys work there)")
            }
            Cmd::Colon(text) => return self.run_colon(&text).await,
            // routed before the screens split
            Cmd::Open | Cmd::Catalog(_) | Cmd::Letter(_) => {}
        }
        // `ad` and `:discography` ask for the tail before opening: the
        // keyboard is not async, the loop is
        if std::mem::take(&mut self.explore_requested) {
            self.open_explore().await;
        }
        if std::mem::take(&mut self.album_wanted) {
            self.track_album().await;
        }
        true
    }

    /// A source is fixed when a track is drawn, so liking one afterwards
    /// left the old glyph in the list (Joel, 2026-09-23). Put the right one
    /// back on every line holding this track: played, playing, still to come.
    fn remark(&mut self, slug: &str, title: &str) {
        let marks: Vec<crate::engine::Source> = self
            .session
            .timeline
            .past
            .iter()
            .chain(self.session.timeline.current.iter())
            .chain(self.session.timeline.queue.iter())
            .map(|stop| crate::engine::current_source(&self.session.catalog, &self.session.tail, &self.session.learned, stop))
            .collect();
        for (stop, mark) in self
            .session
            .timeline
            .past
            .iter_mut()
            .chain(self.session.timeline.current.iter_mut())
            .chain(self.session.timeline.queue.iter_mut())
            .zip(marks)
        {
            if stop.slug == slug && stop.title == title {
                stop.source = mark;
            }
        }
    }

    /// `ta` — track about. What the catalogue and the listening know of it,
    /// plus its album, its featurings and its year when the discography has
    /// them (Joel, 14/09/2026 — replaces `?`, the reason folded in).
    /// and what the listening has learned of them: familiarity (our own
    /// decayed plays, or the seed ranking before we ever played them) and
    /// the weight our own "more / less often" has set.
    fn track_about(&mut self, stop: crate::engine::Stop) {
        let title = format!("{} — {}", stop.title, stop.artist);
        let mut lines = Vec::new();
        // the same glyph the list carries, so `tl` reads here too
        let source = crate::engine::current_source(&self.session.catalog, &self.session.tail, &self.session.learned, &stop);
        lines.push(format!(" mark: {} {}", source.mark(), source.word()));
        if let Some(feat) = featuring(&stop.title) {
            lines.push(format!(" featuring: {feat}"));
        }
        if stop.slug.is_empty() {
            lines.push(" off-catalog: played from Spotify, no card".into());
            self.overlay = Some((title, lines));
            return;
        }
        // album and year from the discography, if it has been harvested:
        // the recording the line holds, else the one a title would play —
        // the first copy of the title used to answer, the live album for
        // the studio take (Joel, 2026-10-05)
        let tail = self.session.tail.of(&stop.slug);
        let copy = stop
            .uri
            .as_ref()
            .and_then(|uri| tail.iter().find(|t| &t.uri == uri))
            .or_else(|| crate::discography::find(tail, &stop.title));
        if let Some(t) = copy {
            let mut album = t.album.clone();
            if let Some(year) = t.year() {
                album = format!("{album} ({year})");
            }
            if !album.trim().is_empty() {
                lines.push(format!(" album: {album}"));
            }
        }
        let card = &self.session.catalog.cards[&stop.slug];
        if !card.tags.is_empty() {
            lines.push(format!(" tags: {}", card.tags.join(", ")));
        }
        lines.push(format!(
            " familiarity {:.0}% · weight {:.2} · {} link(s), {} top(s)",
            self.session.learned.familiarity01(&stop.slug, &card.name) * 100.0,
            self.session.learned.weight(&stop.slug),
            card.links.len(),
            card.tops.len()
        ));
        match self.session.branches.first() {
            Some(branch) => lines.push(format!(" from here: {} ({})", branch.label, branch.reason)),
            None => lines.push(" from here: nothing proposed for now".into()),
        }
        self.overlay = Some((title, lines));
    }

    /// The number of lines on the axis: the past, the current track, the
    /// queue.
    fn axis_len(&self) -> usize {
        self.session.timeline.len()
    }

    /// Move the selection. It starts on the current track, because that is
    /// where we look from.
    fn move_selection(&mut self, step: isize) {
        let len = self.axis_len();
        if len == 0 {
            return;
        }
        let here = self.selection.unwrap_or(self.session.timeline.now());
        let next = (here as isize + step).clamp(0, len as isize - 1) as usize;
        self.selection = Some(next);
    }

    /// Play the selected line. What preceded it in the queue goes to the
    /// past: we jump *to* a track, we do not pull it out of order.
    async fn play_at(&mut self, index: usize) {
        let Some(stop) = self.session.timeline.jump_to(index) else { return };
        if let Load::Failed(stop, why) = self.load_stop(stop).await {
            self.session.timeline.queue.push_front(stop);
            self.blocked(&why);
        }
    }

    /// The `c` mode: the arrows move the gauge, enter confirms, esc gives
    /// the previous value back. Nothing is applied until confirmed.
    fn on_comfort_key(&mut self, cmd: Cmd) -> bool {
        let value = self.session.comfort.value();
        match cmd {
            Cmd::Up | Cmd::Next => self.session.comfort = Comfort::new((value + 1).min(5)),
            Cmd::Down | Cmd::Prev => self.session.comfort = Comfort::new(value.saturating_sub(1)),
            Cmd::Auto => {
                self.comfort_before = None;
                // remembered from one launch to the next (Joel, 14/09/2026)
                crate::config::remember_comfort(value);
                // the dial changes which branches make sense — when there are any
                if !self.session.rounds.is_empty() {
                    self.recompute();
                }
                say!(self, "comfort zone: {} — {}", value, comfort_word(value));
                return true;
            }
            Cmd::Escape => {
                if let Some(before) = self.comfort_before.take() {
                    self.session.comfort = before;
                }
                return true;
            }
            Cmd::Quit => return false,
            _ => {}
        }
        let value = self.session.comfort.value();
        say!(self, "comfort zone — {} — {}   ↑↓ adjust · enter confirm · esc cancel",
             value, comfort_word(value));
        true
    }

    /// One more line in the screen's log.
    fn notice(&self, line: String) {
        let mut notices = self.notices.borrow_mut();
        for part in line.split('\n') {
            notices.push(part.to_string());
        }
        let excess = notices.len().saturating_sub(14);
        notices.drain(..excess);
        // everything said goes in a toast: there is no status line under
        // "up next" anymore (Joel, 08/09/2026)
        let first = line.trim().to_string();
        if !first.is_empty() {
            *self.toast.borrow_mut() = Some((first, std::time::Instant::now(), TOAST_SECONDS));
        }
    }

    /// A toast that lingers longer than the usual four seconds — for an
    /// offer that waits on an answer (Joel, 11/09/2026).
    fn linger(&self, line: String, secs: u64) {
        self.notice(line.clone());
        *self.toast.borrow_mut() = Some((line.trim().to_string(), std::time::Instant::now(), secs));
    }

    /// A toast is on screen, or just faded: a repaint is needed.
    fn toast_active(&self) -> bool {
        // a call to the agent counts its seconds in the toast
        !self.suggesting.is_empty() || self.toast
            .borrow()
            .as_ref()
            .is_some_and(|(_, at, secs)| at.elapsed().as_secs_f32() < *secs as f32 + 1.5)
    }

    /// The toast of the moment: what is loading, sticky while it loads;
    /// otherwise the last thing said, four seconds.
    fn toast(&self) -> Option<crate::tui::Toast> {
        // a question waiting on an answer does not fade: `ac` asks how
        // close, and the toast stays until a digit, ⏎ or esc (Joel,
        // 23/09/2026)
        if let Some(pending) = &self.link_pending {
            let text = pending.scale(&self.session.catalog.proximities);
            return Some(crate::tui::Toast { tone: crate::tui::tone_of(&text), text, sticky: false });
        }
        if self.session.loading {
            if let Some(stop) = &self.session.timeline.current {
                return Some(crate::tui::Toast {
                    text: format!("loading — {} — {}", stop.title, stop.artist),
                    tone: crate::tui::LOADING,
                    sticky: true,
                });
            }
        }
        // the agent thinks for ten seconds to a minute: the toast stays up,
        // counting, until it answers (Joel, 2026-10-07)
        if let Some((about, since)) = self.suggesting.values().min_by_key(|(_, since)| *since) {
            return Some(crate::tui::Toast {
                text: format!("… asking Claude Code {about} — {} s, the music goes on", since.elapsed().as_secs()),
                tone: crate::tui::LOADING,
                sticky: true,
            });
        }
        if let Some((slug, _)) = self.session.harvesting.iter().find(|(_, quiet)| !**quiet) {
            let name = self.session.catalog.cards.get(slug).map(|c| c.name.as_str()).unwrap_or(slug);
            return Some(crate::tui::Toast {
                text: format!("discography of {name} — loading"),
                tone: crate::tui::LOADING,
                sticky: true,
            });
        }
        self.toast
            .borrow()
            .as_ref()
            .filter(|(_, at, secs)| at.elapsed().as_secs() < *secs)
            .map(|(text, _, _)| crate::tui::Toast {
                text: text.clone(),
                tone: crate::tui::tone_of(text),
                sticky: false,
            })
    }

    /// Tell the desktop what plays (0021). Same discipline as the screen:
    /// derived from the state, pushed only when it changed; the needle at
    /// every call, it is one stored value.
    fn mirror(&mut self) {
        let Some(player) = self.mpris.as_ref() else { return };
        let (position_ms, length_ms) = self.progress.as_ref().map_or((0, 0), Progress::now);
        let mut shown = Shown {
            title: self.session.timeline.current.as_ref().map(|s| s.title.clone()).unwrap_or_default(),
            artist: self.session.timeline.current.as_ref().map(|s| s.artist.clone()).unwrap_or_default(),
            next: self
                .session
                .timeline
                .queue
                .front()
                .map(|s| format!("{} — {}", s.title, s.artist))
                .unwrap_or_default(),
            length_ms,
            playing: self.session.timeline.current.as_ref().map(|_| !self.session.paused && !self.session.loading),
            serial: self.mpris_shown.serial,
        };
        let same_track = shown.title == self.mpris_shown.title && shown.artist == self.mpris_shown.artist;
        if !same_track {
            shown.serial += 1;
        }
        mediakeys::position(player, position_ms);
        let sampled = self.progress.as_ref().map(|p| p.sampled);
        if shown != self.mpris_shown {
            let track_changed = !same_track
                || shown.next != self.mpris_shown.next
                || shown.length_ms != self.mpris_shown.length_ms;
            mediakeys::publish(player, &shown, track_changed, position_ms);
            self.mpris_shown = shown;
        } else if sampled != self.mpris_sampled {
            mediakeys::seeked(player, position_ms);
        }
        self.mpris_sampled = sampled;
    }

    /// Repaint. Everything goes through here: the TUI only shows the state,
    /// it decides nothing.
    fn paint(&mut self) {
        self.mirror();
        if let Some(screen) = &self.suggest {
            let cards = &self.session.catalog.cards;
            let name = |slug: &str| cards.get(slug).map(|c| c.name.clone()).unwrap_or_else(|| crate::generate::pretty(slug));
            let audience = |artist: &str, anchor: &str| {
                cards.get(artist).is_some_and(|c| c.links.iter().any(|l| l.to == anchor && l.kind == crate::catalog::AUDIENCE))
            };
            let (title, lines) = screen.view(&name, &audience, &self.session.catalog.proximities, &crate::learned::today_iso());
            // the highlighted row stays in sight on a long list
            let cursor_line = lines.iter().position(|l| l.starts_with('▸')).unwrap_or(0);
            let visible = self.tui_height().saturating_sub(6) as usize;
            self.overlay_scroll = cursor_line.saturating_sub(visible.saturating_sub(3));
            self.overlay = Some((title, lines));
        }
        if self.screen == Screen::Home {
            let live = !self.session.rounds.is_empty();
            // the footer is built field by field: the screen needs `tui`
            // exclusively while the rest is read
            let tracks = self.session.timeline.len();
            let bar = live.then(|| crate::tui::Bar {
                current: self.session.timeline.current.as_ref(),
                paused: self.session.paused,
                loading: self.session.loading,
                progress: self.progress.as_ref().map(Progress::now),
                position: (self.session.timeline.past.len() + 1, tracks),
                next: self.session.timeline.queue.front(),
            });
            // the search modal lays over the home as over the listening —
            // it is the same one, opened from elsewhere
            let finder = self.finder.as_ref().map(|finder| self.finder_view(finder));
            self.home.draw(
                &self.session.catalog,
                &self.session.learned,
                &self.session.tail,
                self.session.comfort,
                self.comfort_before.is_some(),
                &self.status_now(),
                bar,
                live,
                finder,
                self.explore.as_ref(),
                self.overlay.as_ref().map(|(t, l)| (t.as_str(), l.as_slice(), self.overlay_scroll)),
                self.toast(),
                self.tui,
            );
            return;
        }
        // the queue is a ring buffer: after a `push_front` it wraps, and
        // `as_slices().0` would then show only its first half — a branch
        // just taken vanished, or came back a few tracks later, once the
        // head had turned around (Joel, 09/09/2026). Straighten it first.
        self.session.timeline.queue.make_contiguous();
        // the modal says "▶ playing" on the right line, even when the
        // track changes while it is open
        let playing = self.session.timeline.current.as_ref().map(|stop| stop.title.clone());
        if let Some(screen) = self.explore.as_mut() {
            screen.now_playing(playing.as_deref());
        }
        let path: Vec<String> = state_of(&self.session.rounds)
            .2
            .iter()
            .filter_map(|slug| self.session.catalog.cards.get(slug).map(|c| c.name.clone()))
            .collect();
        let seed = self.session.rounds[0].artists.first().cloned().unwrap_or_default();
        let prompt = if !self.typed.is_empty() {
            self.typed.clone()
        } else {
            format!(
                "[1-{} branch · h/l · p · space = the keys · q]",
                (self.session.branches.len() + self.session.missing.len()).max(1)
            )
        };
        // 1a: the branch column is always there, each branch unfolded
        // with its tracks (Joel, 07/09/2026)
        let notes: Vec<String> = self
            .session
            .timeline
            .past
            .iter()
            .chain(self.session.timeline.current.iter())
            .chain(self.session.timeline.queue.iter())
            .map(|stop| self.note(stop))
            .collect();
        // the artists who are **not** yours, to mark beside their name —
        // the minority, so the mark stays readable (Joel, 2026-09-25)
        let unknown: Vec<bool> = self
            .session
            .timeline
            .past
            .iter()
            .chain(self.session.timeline.current.iter())
            .chain(self.session.timeline.queue.iter())
            .map(|stop| !self.liked_artist(stop))
            .collect();
        // and the same inside each proposal, on the artist of each track:
        // the mark belongs beside the name it speaks of (Joel, 2026-09-25)
        let unknown_branches: Vec<Vec<bool>> = self
            .session
            .branches
            .iter()
            .map(|branch| branch.stops.iter().map(|stop| !self.liked_artist(stop)).collect())
            .collect();
        // the seed block (maquette 2b): everything descends from it
        let seed_card = self.session.catalog.cards.get(&seed);
        let seed_name = seed_card.map(|c| c.name.clone()).unwrap_or_else(|| seed.clone());
        let seed_facts = seed_card
            .map(|c| {
                format!(
                    "{} link{} · {} top{}",
                    c.links.len(),
                    if c.links.len() > 1 { "s" } else { "" },
                    c.tops.len(),
                    if c.tops.len() > 1 { "s" } else { "" },
                )
            })
            .unwrap_or_default();
        let seed_last = match self.session.learned.days_since(&seed) {
            Some(days) => format!("last played {}", crate::home::age(Some(days))),
            None => "never played".to_string(),
        };
        let view = View {
            path,
            seed: &seed,
            seed_name: &seed_name,
            seed_facts: &seed_facts,
            seed_last: &seed_last,
            forks: self.session.rounds.len().saturating_sub(1),
            segment: self.session.rounds.len(),
            past: &self.session.timeline.past,
            current: self.session.timeline.current.as_ref(),
            paused: self.session.paused,
            loading: self.session.loading,
            queue: self.session.timeline.queue.as_slices().0, // whole, made contiguous above
            branches: &self.session.branches,
            wandering: self.session.wandering.is_some(),
            missing: &self.session.missing,
            panel: true,
            notes: &notes,
            unknown: &unknown,
            unknown_branches: &unknown_branches,
            selection: self.selection,
            overlay: self.overlay.as_ref().map(|(t, l)| (t.as_str(), l.as_slice(), self.overlay_scroll)),
            comfort_mode: self.comfort_before.is_some(),
            comfort: self.session.comfort.value(),
            comfort_word: comfort_word(self.session.comfort.value()),
            progress: self.progress.as_ref().map(Progress::now),
            toast: self.toast(),
            finder: self.finder.as_ref().map(|f| self.finder_view(f)),
            explore: self.explore.as_ref(),
            prompt,
        };
        let _ = self.tui.draw(&view);
    }

    /// `:sync`, and a refused push: the learned committed, the fork's
    /// commits brought in, ours pushed.
    fn resync(&mut self) {
        let (line, ok) = match crate::sync::resync(&self.session.catalog_dir) {
            Ok(word) => {
                say!(self, "✓ {word}");
                (format!("⇅ {word}"), true)
            }
            Err(why) => {
                say!(self, "⏹ {why}");
                (crate::sync::failed(&why), false)
            }
        };
        // the status line follows: "not synced" was there for good
        if let Some(status) = self.status.get_mut(2) {
            *status = (line, ok);
        }
    }

    /// Every ten minutes: commit what listening wrote, push in the
    /// background. Nothing to say when nothing moved; a push that is
    /// refused (the fork moved meanwhile) is followed by a `:sync`.
    fn autosave(&mut self) {
        if !crate::sync::dirty(&self.session.catalog_dir) {
            return;
        }
        match crate::sync::commit_learned(&self.session.catalog_dir) {
            Ok(Some(subject)) => {
                let dir = self.session.catalog_dir.clone();
                let tx = self.sync_tx.clone();
                std::thread::spawn(move || {
                    let _ = tx.send(match crate::sync::push(&dir) {
                        Ok(()) => Ok(format!("learned pushed — {subject}")),
                        Err(why) => Err(why),
                    });
                });
            }
            Ok(None) => {}
            Err(why) => say!(self, "⏹ learned commit — {why}"),
        }
    }

    /// Keep the needle in step with what librespot says: position at every
    /// start, pause and seek, duration at every track change. Returns true
    /// when the screen should follow. Events of a request that is not the
    /// current one are ignored — a skipped track may still speak.
    fn follow_needle(&mut self, event: &PlayerEvent) -> bool {
        use PlayerEvent::*;
        let mine = |id: &u64| Some(*id) == self.session.current_request_id;
        let sampled = std::time::Instant::now();
        let duration_ms = self.progress.as_ref().map_or(0, |p| p.duration_ms);
        match event {
            Playing { play_request_id, position_ms, .. } if mine(play_request_id) => {
                // a track is truly on air: neither guard is counting
                self.dry_advances = 0;
                self.dry_tracks = 0;
                self.progress =
                    Some(Progress { position_ms: *position_ms, duration_ms, sampled, running: true });
                true
            }
            Paused { play_request_id, position_ms, .. } if mine(play_request_id) => {
                self.progress =
                    Some(Progress { position_ms: *position_ms, duration_ms, sampled, running: false });
                true
            }
            Seeked { play_request_id, position_ms, .. }
            | PositionCorrection { play_request_id, position_ms, .. }
            | PositionChanged { play_request_id, position_ms, .. }
                if mine(play_request_id) =>
            {
                if let Some(p) = self.progress.as_mut() {
                    p.position_ms = *position_ms;
                    p.sampled = sampled;
                }
                true
            }
            TrackChanged { audio_item } => {
                let running = self.progress.as_ref().is_some_and(|p| p.running);
                let position_ms = self.progress.as_ref().map_or(0, |p| p.now().0);
                self.progress = Some(Progress {
                    position_ms,
                    duration_ms: audio_item.duration_ms,
                    sampled,
                    running,
                });
                true
            }
            _ => false,
        }
    }

    /// What the TUI draws of the search modal.
    fn finder_view(&self, finder: &Finder) -> crate::tui::FinderView {
        let mut lines: Vec<crate::tui::FinderLine> = Vec::new();
        let linked = finder.linked_rows();
        if !linked.is_empty() {
            lines.push(crate::tui::FinderLine::Header {
                catalogue: true,
                text: format!("yours  {} — ← → move the closeness · enter opens it, x there undraws", linked.len()),
            });
            for f in linked {
                lines.push(found_line(f, true));
            }
        }
        let cat = finder.catalogue.len();
        if cat > 0 {
            lines.push(crate::tui::FinderLine::Header {
                catalogue: true,
                text: format!("catalog  {cat} result{}", if cat > 1 { "s" } else { "" }),
            });
            for f in &finder.catalogue {
                lines.push(found_line(f, true));
            }
        }
        let mut spotify_count: Option<usize> = None;
        if !finder.only_catalogue {
            match &finder.spotify {
                None => lines.push(crate::tui::FinderLine::Info("[spotify] … querying".to_string())),
                Some(Err(why)) => lines.push(crate::tui::FinderLine::Info(format!("[spotify] unreachable — {why}"))),
                Some(Ok(found)) if !found.is_empty() => {
                    spotify_count = Some(found.len());
                    lines.push(crate::tui::FinderLine::Header {
                        catalogue: false,
                        text: format!("spotify  {} tracks · off-catalog unless noted", found.len()),
                    });
                    for f in found {
                        lines.push(found_line(f, false));
                    }
                }
                Some(Ok(_)) => {}
            }
        }
        if lines.is_empty() && !finder.query.trim().is_empty() {
            lines.push(crate::tui::FinderLine::Info(format!(
                "(nothing for \"{}\" — neither catalog nor spotify)",
                finder.query.trim()
            )));
        }
        let anchor = finder.insert.map(|at| {
            let before = if at == 0 {
                self.session.timeline.current.as_ref().map(|s| s.title.clone())
            } else {
                self.session.timeline.queue.get(at - 1).map(|s| s.title.clone())
            };
            let after = self.session.timeline.queue.get(at).map(|s| s.title.clone());
            match (before, after) {
                (Some(b), Some(a)) => format!("insertion lands at {} — between {b} and {a}", at + 2),
                (Some(b), None) => format!("insertion lands at {} — after {b}, at the end of the queue", at + 2),
                _ => format!("insertion lands at {}", at + 2),
            }
        });
        crate::tui::FinderView {
            insert: finder.insert.is_some(),
            linking: finder.link_from.as_ref().map(|(_, name)| name.clone()),
            anchor,
            query: finder.query.clone(),
            counts: (cat, spotify_count, finder.spotify.is_none() && !finder.only_catalogue),
            only_catalogue: finder.only_catalogue,
            lines,
            cursor: finder.cursor,
        }
    }

    /// The grey note beside a track (maquette 3a, Joel 07/09/2026): what the
    /// listening knows of it — how often it sounded and when, how often it
    /// was skipped — or that it never did.
    fn note(&self, stop: &crate::engine::Stop) -> String {
        if stop.source == crate::engine::Source::Offmap {
            return "off-catalog".to_string();
        }
        let mut parts: Vec<String> = Vec::new();
        match self.session.learned.track_stats(&stop.slug, &stop.title) {
            Some((plays, days, skipped)) => {
                let n = plays.round().max(1.0) as u64;
                if plays >= 0.5 {
                    parts.push(format!("{n} play{}", if n > 1 { "s" } else { "" }));
                    parts.push(crate::home::age(days));
                } else {
                    parts.push("never played".to_string());
                }
                if skipped > 0 {
                    parts.push(format!("skipped {skipped}×"));
                }
            }
            None => parts.push("never played".to_string()),
        }
        parts.join(" · ")
    }

    /// The track a gesture works on — the highlighted line if there is
    /// one, what plays otherwise (0020) — or a word saying why there is
    /// none.
    fn under_needle(&self) -> Option<crate::engine::Stop> {
        match self.target() {
            None => {
                say!(self, "\n(nothing playing)");
                None
            }
            Some(stop) if stop.slug.is_empty() => {
                if self.session.generating.contains(&crate::generate::slugify(&stop.artist)) {
                    say!(self, "\n({} — its card is underway, retry in a moment)", stop.artist);
                } else {
                    say!(self, "\n({} — off-catalog, nothing to learn)", stop.artist);
                }
                None
            }
            Some(stop) => Some(stop),
        }
    }

    /// Is this stop's artist one of **yours** — the ones the home lists
    /// under "liked"? That is the question asked of the playlist at a
    /// glance (Joel, 2026-09-25). The same reading as the home's filter,
    /// so the two never disagree: a gesture here, a liked track of theirs,
    /// or your Spotify library, minus anyone you set aside.
    ///
    /// It works off-catalog too: `liked` falls back on the artist's name
    /// when the slug is empty, which is the case of a track just inserted.
    fn liked_artist(&self, stop: &crate::engine::Stop) -> bool {
        let slug = self.card_of(stop).unwrap_or_default();
        self.session.learned.liked(&slug, &stop.artist)
    }

    /// The card this stop belongs to: its own slug, or the one its
    /// artist's name resolves to. A track inserted from Spotify carries no
    /// slug until its card lands (0016), and a card written under another
    /// name — "Ye" for Kanye West — is still found by the slug.
    ///
    /// `None` means no card, and the gesture says so. It used to fall back
    /// on the journey's last artist, which is **someone else**: an encore
    /// on an inserted Kanye West track sanded Orelsan (Joel, 2026-09-25).
    fn card_of(&self, stop: &crate::engine::Stop) -> Option<String> {
        crate::engine::card_of(&self.session.catalog.cards, stop)
    }

    /// Whether a gesture aims at what plays (no selection, or the
    /// highlighted line is the current track): that is the only case where
    /// "skip" and "ban" also move the music on.
    fn aims_at_playing(&self) -> bool {
        self.session.timeline.aims_at_playing(self.selection)
    }

    /// The selection must still point at a line once the axis shrank.
    fn clamp_selection(&mut self) {
        self.selection = self.session.timeline.clamp(self.selection);
    }

    /// `t` — the current track. Measures write to `learned/` at once and
    /// without asking (0013); the editions still wait for the layer that
    /// writes cards and commits them.
    /// `ti` — track insert: the search modal, anchored where we are in the
    /// list — before the highlighted line if it is up next, right after
    /// what plays otherwise (Joel, 08/09/2026).
    fn open_insert(&mut self) {
        let at = self
            .selection
            .filter(|_| self.screen != Screen::Home)
            .and_then(|row| self.session.timeline.queued(row))
            .unwrap_or(0);
        self.open_finder(Some(at), "");
    }

    /// Open the search modal. The reader goes to text mode: from here on
    /// every key is typed, until escape or enter.
    fn open_finder(&mut self, insert: Option<usize>, query: &str) {
        let mut finder = Finder {
            insert,
            query: String::new(),
            catalogue: Vec::new(),
            spotify: Some(Ok(Vec::new())),
            asked: String::new(),
            cursor: 0,
            only_catalogue: false,
            link_from: None,
            linked: Vec::new(),
            drawn: Vec::new(),
        };
        if !query.is_empty() {
            finder.query = query.to_string();
        }
        self.finder = Some(finder);
        self.overlay = None;
        self.help_open = false;
        crate::keys::set_text(true, query);
        if !query.is_empty() {
            self.refind();
        }
    }

    /// `ac` — open the modal to **connect** the given artist to one chosen
    /// by search (Joel, 14/09/2026, as `aL`; 2026-09-23 as `ac`): enter on
    /// a row asks how close, then writes into `learned/`. The old `aL`
    /// linked only to the artist one came from, an implicit target that
    /// confused (Joel: "je ne comprends pas le geste"). Search makes the
    /// target explicit and reaches anyone.
    fn open_connect(&mut self, from_slug: &str, from_name: &str) {
        // the connections already drawn, first — from here (→) and, since
        // the engine follows them both ways, those drawn from the other
        // side (←), which `ac` did not show (Joel, 23/09/2026). Enter on
        // one reopens its question. The card's own links are not listed —
        // they are not this gesture's business, `ae` edits those.
        let name = |slug: &str| self.session.catalog.cards.get(slug).map(|c| c.name.clone()).unwrap_or_else(|| crate::generate::pretty(slug));
        let mut drawn: Vec<(String, String, u8)> = Vec::new();
        let mut linked: Vec<Found> = Vec::new();
        let all = self.session.learned.all_connections();
        for (from, to, n) in all.iter().filter(|(from, _, _)| *from == from_slug) {
            drawn.push(((*from).clone(), (*to).clone(), *n));
            linked.push(Found { hit: Hit::Artist((*to).clone()), mark: '✓', note: drawn_note(true, &name(to), *n) });
        }
        for (from, to, n) in all.iter().filter(|(_, to, _)| *to == from_slug) {
            if drawn.iter().any(|(_, other, _)| other == *from) {
                continue;
            }
            drawn.push(((*from).clone(), (*to).clone(), *n));
            linked.push(Found { hit: Hit::Artist((*from).clone()), mark: '✓', note: drawn_note(false, &name(from), *n) });
        }
        self.finder = Some(Finder {
            insert: None,
            query: String::new(),
            catalogue: Vec::new(),
            spotify: Some(Ok(Vec::new())),
            asked: String::new(),
            cursor: 0,
            only_catalogue: false,
            link_from: Some((from_slug.to_string(), from_name.to_string())),
            linked,
            drawn,
        });
        self.overlay = None;
        self.help_open = false;
        crate::keys::set_text(true, "");
    }

    fn close_finder(&mut self) {
        self.finder = None;
        crate::keys::set_text(false, "");
        self.tui.clear();
    }

    /// Recompute the catalogue group now, and ask Spotify behind.
    fn refind(&mut self) {
        let Some(finder) = self.finder.as_mut() else { return };
        let query = finder.query.trim().to_string();
        finder.cursor = 0;
        finder.catalogue.clear();
        if query.is_empty() {
            finder.spotify = Some(Ok(Vec::new()));
            finder.asked.clear();
            return;
        }
        let needle = crate::generate::fold_text(&query);
        // artists first — a card is where a branch can start
        if finder.insert.is_none() {
            for slug in self.session.catalog.search_names(&query, 4) {
                let card = &self.session.catalog.cards[&slug];
                let note = format!(
                    "{} links · {} tops",
                    card.links.len(),
                    card.tops.len()
                );
                finder.catalogue.push(Found { hit: Hit::Artist(slug), mark: '♪', note });
            }
        }
        // then the titles the cards know — tops, and what the ear liked
        let mut titles: Vec<Found> = Vec::new();
        for (slug, card) in &self.session.catalog.cards {
            let liked = self.session.learned.liked_tracks(slug);
            let known = card.tops.iter().chain(liked.iter().copied());
            for title in known {
                if !crate::generate::fold_text(title).contains(&needle) || titles.iter().any(|f| matches!(&f.hit, Hit::Track { title: t, slug: Some(s), .. } if t == title && s == slug)) {
                    continue;
                }
                let is_liked = liked.contains(&title);
                let note = match self.session.learned.track_stats(slug, title) {
                    Some((plays, _, _)) if plays >= 0.5 => format!("{} play{}", plays.round() as u64, if plays >= 1.5 { "s" } else { "" }),
                    _ => "never played".to_string(),
                };
                titles.push(Found {
                    hit: Hit::Track {
                        title: title.clone(),
                        artist: card.name.clone(),
                        uri: String::new(),
                        slug: Some(slug.clone()),
                        spotify: None,
                    },
                    mark: if is_liked { '♥' } else { '♪' },
                    note: if is_liked { format!("♥ liked · {note}") } else { note },
                });
            }
        }
        titles.sort_by(|a, b| a.note.cmp(&b.note));
        titles.truncate(8);
        finder.catalogue.extend(titles);
        // Spotify, behind: two letters at least, or it is noise
        if query.chars().count() >= 2 {
            finder.spotify = None;
            finder.asked = query.clone();
            self.spotify_used.set(std::time::Instant::now());
            let web = self.session.web.clone();
            let tx = self.jobs_tx.clone();
            tokio::task::spawn_local(async move {
                let result = web.lock().await.search_tracks(&query, 6).await;
                let _ = tx.send(Job::Searched { query, result });
            });
        } else {
            finder.spotify = Some(Ok(Vec::new()));
            finder.asked.clear();
        }
    }

    /// The search modal's keys: everything is typing, except the arrows,
    /// enter, tab and esc.
    async fn on_finder_key(&mut self, cmd: Cmd) -> bool {
        match cmd {
            Cmd::Typing(line) => {
                if let Some(finder) = self.finder.as_mut() {
                    finder.query = line.unwrap_or_default();
                }
                self.refind();
            }
            Cmd::Up => {
                if let Some(finder) = self.finder.as_mut() {
                    finder.cursor = finder.cursor.saturating_sub(1);
                }
            }
            Cmd::Down => {
                if let Some(finder) = self.finder.as_mut() {
                    let last = finder.rows().len().saturating_sub(1);
                    finder.cursor = (finder.cursor + 1).min(last);
                }
            }
            Cmd::Filter => {
                if let Some(finder) = self.finder.as_mut() {
                    finder.only_catalogue = !finder.only_catalogue;
                    finder.cursor = 0;
                }
            }
            Cmd::Escape => self.close_finder(),
            Cmd::Auto => {
                // In the search opened while listening, enter **adds**: it
                // used to wipe what was still to come and take the sound
                // over at once (Joel, 2026-09-25). The modal stays open, so
                // several tracks can be picked in a row; esc closes it.
                // `ti` still inserts at its anchor, `ac` still picks a
                // target, and the home still starts a journey.
                let adding = self.screen != Screen::Home
                    && self
                        .finder
                        .as_ref()
                        .is_some_and(|f| f.insert.is_none() && f.link_from.is_none());
                if adding {
                    self.queue_highlighted();
                } else {
                    self.take_found().await;
                }
            }
            // ← → on a drawn connection: its closeness moves in the list,
            // written at once (Joel, 23/09/2026)
            Cmd::Next => self.nudge_connection(1),
            Cmd::Prev => self.nudge_connection(-1),
            _ => {}
        }
        true
    }

    /// ← → in the `ac` modal, on a connection already drawn: move its
    /// closeness a notch, in the list and in `learned/`, without going
    /// through the question (Joel, 23/09/2026). Elsewhere in the modal
    /// the arrows do nothing.
    fn nudge_connection(&mut self, delta: i8) {
        let Some(finder) = self.finder.as_mut() else { return };
        let Some((from_slug, _)) = finder.link_from.clone() else { return };
        let other = match finder.linked_rows().get(finder.cursor).map(|f| &f.hit) {
            Some(Hit::Artist(slug)) => slug.clone(),
            _ => return,
        };
        let Some(entry) = finder.drawn.iter_mut().find(|(from, to, _)| *from == other || *to == other) else {
            return;
        };
        let proximity = (entry.2 as i8 + delta).clamp(1, 5) as u8;
        if proximity == entry.2 {
            return;
        }
        entry.2 = proximity;
        let (from, to) = (entry.0.clone(), entry.1.clone());
        let outgoing = from == from_slug;
        let name = |slug: &str| self.session.catalog.cards.get(slug).map(|c| c.name.clone()).unwrap_or_else(|| crate::generate::pretty(slug));
        let note = drawn_note(outgoing, &name(&other), proximity);
        if let Some(row) = finder.linked.iter_mut().find(|f| matches!(&f.hit, Hit::Artist(s) if *s == other)) {
            row.note = note;
        }
        let (from_name, to_name) = (name(&from), name(&to));
        self.set_connection(&from, &to, proximity);
        say!(self, "✓ {from_name} → {to_name} — closeness {proximity}");
    }

    /// Enter in the search opened while listening: the highlighted row goes
    /// to the **end of the queue**, and the modal stays open so several can
    /// be picked in a row. Nothing is cleared and nothing starts playing —
    /// what is decided stays decided (Joel, 2026-09-25).
    fn queue_highlighted(&mut self) {
        let Some(finder) = self.finder.as_ref() else { return };
        let Some(found) = finder.rows().get(finder.cursor).map(|f| (*f).clone()) else { return };
        self.queue_found(&found);
    }

    /// One found row at the end of the queue. An artist stands for their
    /// best unplayed track, as `ti` reads them; a track by an artist with
    /// no card is queued at once and the card generated behind (0016), so
    /// it plays tonight either way and `tl` has somewhere to write when the
    /// card lands.
    fn queue_found(&mut self, found: &Found) {
        let (stop, generate) = match &found.hit {
            Hit::Artist(slug) => {
                let (_, _, _, _, played) = self.state();
                let mut stops = crate::engine::encore(
                    &self.session.catalog, slug, &self.session.learned, &self.session.tail, self.session.comfort, &played, 1,
                    &mut self.session.rng,
                );
                let Some(stop) = stops.pop() else {
                    say!(self, "(nothing unplayed left from {})", self.session.catalog.cards[slug].name);
                    return;
                };
                (stop, None)
            }
            Hit::Track { artist, slug, spotify, .. } => {
                let Some(stop) = stop_of(&found.hit, &self.session.catalog, &self.session.learned) else { return };
                let behind = slug
                    .is_none()
                    .then(|| (crate::generate::slugify(artist), artist.clone(), spotify.clone()));
                (stop, behind)
            }
        };
        let (title, artist) = (stop.title.clone(), stop.artist.clone());
        self.session.timeline.queue.push_back(stop);
        say!(self, "↻ {title} — {artist}: at the end of the queue ({} to come)", self.session.timeline.queue.len());
        if let Some((slug, name, spotify)) = generate {
            self.generate(&slug, Some(&name), None, spotify.as_deref(), After::Card);
        }
    }

    /// Enter in the modal: the row under the cursor — branched, played, or
    /// inserted, according to the door we came in by.
    async fn take_found(&mut self) {
        let Some(finder) = self.finder.as_ref() else { return };
        let Some(found) = finder.rows().get(finder.cursor).map(|f| (*f).clone()) else {
            return;
        };
        let insert = finder.insert;
        let link_from = finder.link_from.clone();
        let drawn = match &found.hit {
            Hit::Artist(other) => finder.drawn.iter().find(|(from, to, _)| from == other || to == other).cloned(),
            _ => None,
        };
        self.close_finder();
        // `ac` on a connection already drawn: the same question, set on
        // its closeness — h/l move it, ⏎ sets, x undraws (Joel,
        // 23/09/2026; enter used to undraw on the spot). Whichever side
        // `ac` was opened on, the connection is edited where it is held.
        if let Some((from_slug, to_slug, proximity)) = drawn {
            let name = |slug: &str| self.session.catalog.cards.get(slug).map(|c| c.name.clone()).unwrap_or_else(|| crate::generate::pretty(slug));
            let pending = LinkPending {
                from_name: name(&from_slug),
                to_name: name(&to_slug),
                from_slug,
                to_slug,
                proximity,
                drawn: true,
            };
            say!(self, "{}", pending.question());
            self.link_pending = Some(pending);
            return;
        }
        // aL: the chosen row is a target to link to, not a track to play
        if let Some((from_slug, from_name)) = link_from {
            let target = match &found.hit {
                Hit::Artist(slug) => Some((
                    slug.clone(),
                    self.session.catalog.cards.get(slug).map(|c| c.name.clone())
                        .unwrap_or_else(|| slug.replace('-', " ")),
                )),
                // a catalog track: its artist's card; an off-catalog one:
                // the name slugified — a link to a missing card is a
                // proposal (0016), it need not exist yet to be written
                Hit::Track { slug: Some(slug), artist, .. } => Some((
                    slug.clone(),
                    self.session.catalog.cards.get(slug).map(|c| c.name.clone())
                        .unwrap_or_else(|| artist.clone()),
                )),
                Hit::Track { artist, .. } => Some((crate::generate::slugify(artist), artist.clone())),
            };
            if let Some((to_slug, to_name)) = target {
                // how close, before writing: a link carries its own
                // proximity, or leaves it to the grid of catalog.toml (0010)
                // 4 is what the grid gives "similar": the middle of "these
                // two go together" without claiming they are the same world
                let pending = LinkPending { from_slug, from_name, to_slug, to_name, proximity: 4, drawn: false };
                say!(self, "{}", pending.question());
                self.link_pending = Some(pending);
            }
            return;
        }
        // from the home, choosing **starts a journey** — that is the home's
        // rule, a digit already does the same there (Joel, 09/09/2026). A
        // track without a card has nothing to branch from: it plays from
        // the listening, not from the home.
        if self.screen == Screen::Home {
            match &found.hit {
                Hit::Artist(slug) => self.start_journey(Choice::Artist(slug.clone())).await,
                Hit::Track { title, slug: Some(slug), uri, .. } => {
                    let uri = (!uri.is_empty()).then(|| uri.clone());
                    self.start_journey(Choice::Track { slug: slug.clone(), title: title.clone(), uri })
                        .await
                }
                // off-catalog: bring it in (0016). This is the gesture of
                // 09/09/2026 — "I feel like listening to Jacques Brel".
                Hit::Track { title, artist, uri, spotify, .. } => {
                    let slug = crate::generate::slugify(artist);
                    let after = After::Play {
                        title: Some(title.clone()),
                        uri: Some(uri.clone()),
                    };
                    self.generate(&slug, Some(artist), None, spotify.as_deref(), after);
                }
            }
            return;
        }
        match (insert, &found.hit) {
            // ti: the track enters the queue at the anchor, marked. Off
            // catalog, its card is generated behind (0016) without making
            // it wait: it will be attached when it arrives
            (Some(at), Hit::Track { artist, slug, spotify, .. }) => {
                let Some(mut stop) = stop_of(&found.hit, &self.session.catalog, &self.session.learned) else { return };
                stop.head = Some(crate::engine::Head {
                    label: stop.title.clone(),
                    reason: "inserted (ti)".to_string(),
                });
                let at = at.min(self.session.timeline.queue.len());
                say!(self, "→ inserted at {}: {} — {}", at + 2, stop.title, stop.artist);
                self.session.timeline.queue.insert(at, stop);
                if slug.is_none() {
                    let slug = crate::generate::slugify(artist);
                    self.generate(&slug, Some(artist), None, spotify.as_deref(), After::Card);
                }
            }
            // ti on an artist: their best unplayed track
            (Some(at), Hit::Artist(slug)) => {
                let (_, _, _, _, played) = self.state();
                let mut stops = crate::engine::encore(
                    &self.session.catalog, slug, &self.session.learned, &self.session.tail, self.session.comfort, &played, 1, &mut self.session.rng,
                );
                let Some(mut stop) = stops.pop() else {
                    say!(self, "(nothing unplayed left from {})", self.session.catalog.cards[slug].name);
                    return;
                };
                stop.head = Some(crate::engine::Head {
                    label: stop.title.clone(),
                    reason: "inserted (ti)".to_string(),
                });
                let at = at.min(self.session.timeline.queue.len());
                say!(self, "→ inserted at {}: {} — {}", at + 2, stop.title, stop.artist);
                self.session.timeline.queue.insert(at, stop);
            }
            // `:search` while listening adds at the end; it used to clear
            // what was still to come and take the sound over (Joel,
            // 2026-09-25). Enter is routed to `queue_found` before it ever
            // gets here — this arm is what stops any other door leading
            // back to a cleared queue.
            (None, _) => self.queue_found(&found),
        }
    }

    /// Play a catalogue stop now, as a fresh segment — its address is
    /// looked up behind, like any other.
    async fn play_stop_now(&mut self, round_artists: Vec<String>, stop: crate::engine::Stop) {
        if let Some(current) = self.session.timeline.current.take() {
            if !self.session.loading {
                self.session.timeline.past.push(current);
            }
        }
        self.session.loading = false;
        self.session.rounds.push(Round { artists: round_artists, tracks: vec![stop.title.clone()] });
        self.session.timeline.queue.clear();
        let _ = self.load_stop(stop).await;
        self.recompute();
    }

    async fn on_track_key(&mut self, key: char) {
        // `ti` needs no track under the needle: it aims at a slot
        if key == 'i' {
            self.open_insert();
            return;
        }
        if key == 'A' {
            self.track_album().await;
            return;
        }
        // `tg` works off-catalog too, like `ag`: a title and a name are all
        // a search needs (Joel, 2026-09-23)
        if key == 'g' {
            let Some(stop) = self.target() else {
                say!(self, "(nothing playing)");
                return;
            };
            self.google(
                &format!("{} {}", stop.artist, stop.title),
                &format!("{} — {}", stop.title, stop.artist),
            );
            return;
        }
        let Some(stop) = self.under_needle() else { return };
        match key {
            'l' => {
                // toggle: like, or take the like back — no penalty, unlike
                // ts (Joel, 14/09/2026)
                if self.session.learned.track_liked(&stop.slug, &stop.title) {
                    self.session.learned.unlike_track(&stop.slug, &stop.title);
                    say!(self, "\n♡ {} — like removed", stop.title);
                } else {
                    self.session.learned.like_track(&stop.slug, &stop.title);
                    say!(self, "\n♥ {} — more often", stop.title);
                }
                self.remark(&stop.slug, &stop.title);
            }
            'a' => self.track_about(stop),
            's' => {
                self.session.learned.skip_track(&stop.slug, &stop.title);
                if self.aims_at_playing() {
                    say!(self, "\n↷ {} — less often, skipped", stop.title);
                    self.next().await;
                } else if self.selection.is_some_and(|index| self.drop_line(index)) {
                    // "skipping" a track still to come takes it out of the
                    // queue
                    say!(self, "\n↷ {} — less often, removed from the queue", stop.title);
                } else {
                    say!(self, "\n↷ {} — less often", stop.title);
                }
            }
            'b' => {
                self.session.learned.ban_track(&stop.slug, &stop.title);
                self.session.timeline.queue.retain(|s| s.title != stop.title);
                self.clamp_selection();
                say!(self, "\n⊘ {} — never again", stop.title);
                if self.aims_at_playing() {
                    self.next().await;
                }
            }
            'm' => match self.session.learned.mark(&stop.artist, &stop.title) {
                Ok(()) => say!(self, "\n⚑ {} — set aside", stop.title),
                Err(e) => say!(self, "\n(mark not written: {e})"),
            },
            // no `tt` / `tT` when listening: one gesture says the taste,
            // `tl`; tops are fixed in the discography (0018)
            't' | 'T' => say!(self, "(tops are fixed in the discography: ad — here, tl says more often)"),
            'd' => {
                // 0011: a door points to tags, the direction we are going
                // — so the next artist's, else its own
                let towards: Vec<String> = self
                    .session
                    .timeline
                    .queue
                    .iter()
                    .find(|next| next.slug != stop.slug)
                    .and_then(|next| self.session.catalog.cards.get(&next.slug))
                    .or_else(|| self.session.catalog.cards.get(&stop.slug))
                    .map(|card| card.tags.iter().take(2).cloned().collect())
                    .unwrap_or_default();
                let done = crate::edit::add_door(
                    &self.session.catalog_dir,
                    &stop.slug,
                    &stop.artist,
                    &stop.title,
                    &towards,
                );
                self.report(done);
            }
            _ => {}
        }
    }

    /// `a` — the artist under the needle. The three verbs are one scale:
    /// more often, less often, never again.
    fn on_artist_key(&mut self, key: char) {
        // `ad` aims at what is **highlighted**, else at what plays: the
        // selection is visible and plays nothing, and the modal names the
        // artist it opens — the doubt is cleared on screen, not in the
        // fingers
        if key == 'd' {
            self.explore_requested = true;
            return;
        }
        // `ag` works off-catalog too: it only needs a name
        let stop = if key == 'g' {
            let Some(stop) = self.target() else {
                say!(self, "(nothing playing)");
                return;
            };
            stop
        } else {
            let Some(stop) = self.under_needle() else { return };
            stop
        };
        self.artist_action(key, stop);
    }

    /// Draw the connection the modal picked, now that its closeness is
    /// settled. It goes into `learned/`, which forkstify commits on its own
    /// schedule (0017) — no edit, no commit of its own, and `Cp` can never
    /// carry it since that only ever moves `cards/`.
    fn write_connection(&mut self, proximity: u8) {
        let Some(LinkPending { from_slug, from_name, to_slug, to_name, .. }) = self.link_pending.take() else {
            return;
        };
        self.set_connection(&from_slug, &to_slug, proximity);
        say!(self, "✓ {from_name} → {to_name} — yours, closeness {proximity}");
    }

    /// Write a connection at that closeness — into `learned/`, and into
    /// the catalog the engine walks, which follows on the spot rather than
    /// at the next launch.
    fn set_connection(&mut self, from_slug: &str, to_slug: &str, proximity: u8) {
        self.session.learned.connect(from_slug, to_slug, proximity);
        if let Some(card) = self.session.catalog.cards.get_mut(from_slug) {
            card.links.retain(|l| !(l.to == to_slug && l.kind == crate::catalog::MINE));
            card.links.push(crate::catalog::Link {
                to: to_slug.to_string(),
                kind: crate::catalog::MINE.to_string(),
                note: None,
                proximity: Some(proximity),
            });
        }
        self.recompute();
    }

    /// `aS`, `:suggest <artist>` — what the agent proposes around one
    /// artist (2026-10-07). What still waits for it is shown with no call,
    /// as long as it was asked from the same card and the same liked
    /// artists; otherwise — or when `again` asks — Claude Code is called
    /// in the background, and the music goes on.
    fn suggest_for(&mut self, slug: &str, again: bool) {
        let name = self.session.catalog.cards.get(slug).map(|c| c.name.clone()).unwrap_or_else(|| crate::generate::pretty(slug));
        let ask = match crate::suggest::ask(&self.session.catalog, &self.session.learned, slug) {
            Ok(ask) => ask,
            Err(why) => return say!(self, "⏹ {why}"),
        };
        if !again && self.suggestions.fresh(&ask.targets[0]) {
            return self.open_suggest(Some(slug));
        }
        if ask.candidates.is_empty() {
            return say!(self, "({name}: every artist you like is already tied to it, or declined)");
        }
        self.ask_agent(slug.to_string(), format!("about {name}"), ask);
    }

    /// `:suggest`, `:suggest all` — the general run (Joel, 2026-10-07):
    /// what waits is shown with no call; only when nothing waits — or on
    /// `:suggest more` — are the next orphans asked about, ten at most, in
    /// one call. Joel found the first version called Claude Code at every
    /// `:suggest`, ten orphans further each time.
    fn suggest_all(&mut self, more: bool) {
        if !more && !self.suggestions.waiting(None).is_empty() {
            return self.open_suggest(None);
        }
        match crate::suggest::ask_orphans(&self.session.catalog, &self.session.learned, &self.suggestions, 10) {
            Some(ask) => {
                let count = ask.targets.len();
                self.ask_agent("*".to_string(), format!("about {count} artist(s) nothing ties to the ones you like"), ask);
            }
            None if self.suggestions.waiting(None).is_empty() => {
                say!(self, "(no orphan left to ask about, nothing waiting — aS on an artist)")
            }
            None => self.open_suggest(None),
        }
    }

    /// Call the agent in the background — once per `key` at a time.
    fn ask_agent(&mut self, key: String, about: String, ask: crate::suggest::Ask) {
        if self.suggesting.contains_key(&key) {
            return say!(self, "(already asking Claude Code {about})");
        }
        self.suggesting.insert(key.clone(), (about, std::time::Instant::now()));
        let tx = self.jobs_tx.clone();
        tokio::task::spawn_local(async move {
            let prompt = ask.prompt.clone();
            let result = tokio::task::spawn_blocking(move || crate::suggest::call(&prompt))
                .await
                .unwrap_or_else(|e| Err(format!("interrupted ({e})")));
            let _ = tx.send(Job::Suggested { key, ask, result });
        });
    }

    /// The agent answered: keep what holds, file it, and show it — unless
    /// something else holds the keyboard, then say where it waits.
    fn suggested(&mut self, key: String, ask: crate::suggest::Ask, result: Result<Vec<crate::suggest::Proposal>, String>) {
        self.suggesting.remove(&key);
        let general = key == "*";
        let about = if general {
            "the orphans".to_string()
        } else {
            self.session.catalog.cards.get(&key).map(|c| c.name.clone()).unwrap_or_else(|| key.clone())
        };
        let proposals = match result {
            Ok(proposals) => crate::suggest::keep(&ask, proposals),
            Err(why) => return self.tell(format!("⏹ suggest — {about}: {why}")),
        };
        let count = proposals.len();
        self.suggestions.put(&ask, proposals);
        let only = (!general).then_some(key.as_str());
        if self.suggestions.waiting(only).is_empty() {
            return self.tell(format!("(nothing close enough for {about} among your artists, says Claude Code)"));
        }
        let busy = self.finder.is_some() || self.explore.is_some() || self.link_pending.is_some() || self.comfort_before.is_some();
        if busy || self.suggest.is_some() {
            self.tell(format!("✓ {count} new suggestion(s) — :suggest to see them"));
        } else {
            self.open_suggest(only);
        }
    }

    /// Open the screen on what waits — for one artist, or for all.
    fn open_suggest(&mut self, only: Option<&str>) {
        // what was settled another way — `ac`, `ae`, or a write that went
        // through just before a crash — no longer waits
        let (rows, settled): (Vec<_>, Vec<_>) = self
            .suggestions
            .waiting(only)
            .into_iter()
            .partition(|p| self.session.catalog.cards.contains_key(&p.artist) && !crate::suggest::tied(&self.session.catalog, &p.artist).contains(&p.anchor));
        for p in &settled {
            self.suggestions.settle(&p.artist, &p.anchor);
        }
        if rows.is_empty() {
            return say!(self, "(nothing waiting — :suggest more asks about the orphans, aS about one artist)");
        }
        self.suggest = Some(crate::suggest::Screen::new(rows));
        self.help_open = false;
        crate::keys::set_choice(true);
    }

    fn close_suggest(&mut self) {
        self.suggest = None;
        self.overlay = None;
        self.overlay_scroll = 0;
        crate::keys::set_choice(false);
        self.tui.clear();
    }

    /// The screen's keys (`keys::parse_choice`): the list, then for the
    /// highlighted proposal how close, where, and for a card link its type.
    fn on_suggest_key(&mut self, cmd: Cmd) {
        use crate::suggest::{Step, KINDS};
        let Some(screen) = self.suggest.as_mut() else { return };
        let Some(current) = screen.current().cloned() else {
            return self.close_suggest();
        };
        match (screen.step, cmd) {
            (Step::List, Cmd::Down) => screen.cursor = (screen.cursor + 1).min(screen.rows.len() - 1),
            (Step::List, Cmd::Up) => screen.cursor = screen.cursor.saturating_sub(1),
            (Step::List, Cmd::Auto) => screen.step = Step::Closeness(current.proximity),
            (Step::List, Cmd::Remove) => self.decline_suggestion(&current),
            (Step::List, Cmd::Letter('r')) => {
                self.close_suggest();
                self.suggest_for(&current.artist, true);
            }
            (Step::List, Cmd::Escape | Cmd::Quit) => self.close_suggest(),

            (Step::Closeness(p), Cmd::Prev | Cmd::Down) => screen.step = Step::Closeness(p.saturating_sub(1).max(1)),
            (Step::Closeness(p), Cmd::Next | Cmd::Up) => screen.step = Step::Closeness((p + 1).min(5)),
            (Step::Closeness(_), Cmd::Digit(n)) if (1..=5).contains(&n) => screen.step = Step::Closeness(n as u8),
            (Step::Closeness(p), Cmd::Auto) => {
                screen.step = Step::Destination { proximity: p, card: current.lean == "card" }
            }
            (Step::Closeness(_), Cmd::Escape) => screen.step = Step::List,

            (Step::Destination { proximity, card }, Cmd::Up | Cmd::Down) => {
                screen.step = Step::Destination { proximity, card: !card }
            }
            (Step::Destination { proximity, card: true }, Cmd::Auto) | (Step::Destination { proximity, .. }, Cmd::Letter('c')) => {
                let kind = KINDS.iter().position(|k| *k == current.kind).unwrap_or(0);
                screen.step = Step::Kind { proximity, kind };
            }
            (Step::Destination { proximity, card: false }, Cmd::Auto) | (Step::Destination { proximity, .. }, Cmd::Letter('a')) => {
                self.accept_connection(&current, proximity)
            }
            (Step::Destination { proximity, .. }, Cmd::Escape) => screen.step = Step::Closeness(proximity),

            (Step::Kind { proximity, kind }, Cmd::Prev) => {
                screen.step = Step::Kind { proximity, kind: (kind + KINDS.len() - 1) % KINDS.len() }
            }
            (Step::Kind { proximity, kind }, Cmd::Next) => screen.step = Step::Kind { proximity, kind: (kind + 1) % KINDS.len() },
            (Step::Kind { proximity, kind }, Cmd::Letter('y')) => self.accept_link(&current, proximity, KINDS[kind]),
            (Step::Kind { proximity, .. }, Cmd::Escape) => {
                screen.step = Step::Destination { proximity, card: true }
            }
            // what the screen does not read is ignored, the keys are on it
            _ => {}
        }
    }

    /// The proposal is settled: out of the screen and out of the list; the
    /// screen closes when nothing is left.
    fn settle_suggestion(&mut self, proposal: &crate::suggest::Proposal, said: String) {
        self.suggestions.settle(&proposal.artist, &proposal.anchor);
        let Some(screen) = self.suggest.as_mut() else { return };
        screen.drop_current();
        screen.notice = said.clone();
        if screen.rows.is_empty() {
            self.close_suggest();
            say!(self, "{said}");
        }
    }

    /// `a` — a connection of the listener's own, as `ac` draws it: in
    /// `learned/`, and no trace of where it came from (`agent.md`).
    fn accept_connection(&mut self, proposal: &crate::suggest::Proposal, proximity: u8) {
        self.set_connection(&proposal.artist, &proposal.anchor, proximity);
        let name = |slug: &str| self.session.catalog.cards.get(slug).map(|c| c.name.clone()).unwrap_or_default();
        let said = format!("✓ connected {} → {} ({proximity} · learned/)", name(&proposal.artist), name(&proposal.anchor));
        self.settle_suggestion(proposal, said);
    }

    /// `c` then `y` — a link in the artist's card, committed, its body
    /// saying the agent suggested it; the engine follows on the spot.
    fn accept_link(&mut self, proposal: &crate::suggest::Proposal, proximity: u8, kind: &str) {
        let name = |slug: &str| self.session.catalog.cards.get(slug).map(|c| c.name.clone()).unwrap_or_default();
        let (from, to) = (name(&proposal.artist), name(&proposal.anchor));
        let written = crate::suggest::written_proximity(&self.session.catalog.proximities, kind, proximity);
        let summary = crate::suggest::link_summary(&from, &to, kind, proximity);
        let promotes = self.session.catalog.cards.get(&proposal.artist).is_some_and(|c| {
            c.links.iter().any(|l| l.to == proposal.anchor && l.kind == crate::catalog::AUDIENCE)
        });
        let mut body = format!("Suggested by the agent (Claude Code), {}.", crate::learned::today_iso());
        if promotes {
            body.push_str(" It replaces the audience link (0026).");
        }
        let edit = crate::edit::add_link(&self.session.catalog_dir, &proposal.artist, &proposal.anchor, kind, written, &proposal.reason, summary, body);
        let said = match edit.and_then(|edit| crate::edit::commit(&self.session.catalog_dir, &edit)) {
            Ok(()) => {
                if let Some(card) = self.session.catalog.cards.get_mut(&proposal.artist) {
                    // a promoted `audience` line is replaced, as on disk
                    card.links.retain(|l| !(l.to == proposal.anchor && l.kind == crate::catalog::AUDIENCE));
                    card.links.push(crate::catalog::Link {
                        to: proposal.anchor.clone(),
                        kind: kind.to_string(),
                        note: Some(proposal.reason.clone()),
                        proximity: written,
                    });
                }
                self.recompute();
                format!("✓ linked {from} → {to} ({kind}, {proximity} · committed)")
            }
            Err(why) => {
                if let Some(screen) = self.suggest.as_mut() {
                    screen.notice = format!("⏹ not written: {why}");
                    screen.step = crate::suggest::Step::List;
                }
                return;
            }
        };
        self.settle_suggestion(proposal, said);
    }

    /// `x` — declined: remembered in `learned/`, so it never comes back.
    fn decline_suggestion(&mut self, proposal: &crate::suggest::Proposal) {
        self.session.learned.decline(&proposal.artist, &proposal.anchor);
        let name = |slug: &str| self.session.catalog.cards.get(slug).map(|c| c.name.clone()).unwrap_or_default();
        let said = format!("declined {} → {} (won't come back)", name(&proposal.artist), name(&proposal.anchor));
        self.settle_suggestion(proposal, said);
    }

    /// `:connections` — every connection drawn with `ac`, by artist, with
    /// its closeness, in a block that scrolls like `Cd` (Joel, 23/09/2026).
    /// Read-only: to set or undraw one, `ac` on either of its artists. It
    /// answers "where did I draw what", which the modal of one artist
    /// cannot.
    fn connections_overlay(&mut self) {
        let name = |slug: &str| self.session.catalog.cards.get(slug).map(|c| c.name.clone()).unwrap_or_else(|| crate::generate::pretty(slug));
        let mut all: Vec<(String, String, u8)> =
            self.session.learned.all_connections().into_iter().map(|(from, to, n)| (name(from), name(to), n)).collect();
        all.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()).then(a.1.to_lowercase().cmp(&b.1.to_lowercase())));
        if all.is_empty() {
            self.overlay = Some(("your connections".to_string(), vec![" (none drawn yet — ac draws one)".to_string()]));
            return;
        }
        let artists = all.iter().map(|(from, _, _)| from.clone()).collect::<std::collections::BTreeSet<_>>().len();
        let mut lines = Vec::new();
        let mut last: Option<&str> = None;
        for (from, to, n) in &all {
            if last != Some(from.as_str()) {
                if last.is_some() {
                    lines.push(String::new());
                }
                lines.push(format!(" {from}"));
                last = Some(from.as_str());
            }
            lines.push(format!("   → {to} · closeness {n}"));
        }
        lines.push(String::new());
        lines.push(" ac on either artist sets or undraws one · esc closes".to_string());
        let title = format!("your connections — {} from {} artist{}", all.len(), artists, if artists > 1 { "s" } else { "" });
        self.overlay = Some((title, lines));
    }

    /// `x` on the question of a drawn connection: undraw it (2026-09-23).
    /// Nothing is committed — it lives in `learned/`, which forkstify
    /// commits on its own schedule (0017).
    fn undraw_connection(&mut self) {
        let Some(LinkPending { from_slug, from_name, to_slug, to_name, .. }) = self.link_pending.take() else {
            return;
        };
        self.session.learned.disconnect(&from_slug, &to_slug);
        if let Some(card) = self.session.catalog.cards.get_mut(&from_slug) {
            card.links.retain(|l| !(l.to == to_slug && l.kind == crate::catalog::MINE));
        }
        say!(self, "✕ {from_name} → {to_name} — connection undrawn");
        self.recompute();
    }

    /// Search in the default browser: `ag` on an artist, `tg` on a track
    /// with its artist before it (Joel, 2026-09-23). `said` is what the
    /// toast names, which reads the other way round — title then artist.
    fn google(&self, query: &str, said: &str) {
        let url =
            format!("https://www.google.com/search?q={}", crate::spotify::encode(query));
        match std::process::Command::new("xdg-open")
            .arg(&url)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
        {
            Ok(_) => say!(self, "→ {said} — in the browser"),
            Err(e) => say!(self, "⏹ browser not found (xdg-open: {e})"),
        }
    }

    /// One `a` verb on one artist — from the axis, or from the home's
    /// collection (Joel, 10/09/2026: "every artist command from the
    /// home").
    fn artist_action(&mut self, key: char, stop: crate::engine::Stop) {
        // `ag` — google: the targeted artist in the default browser
        // (Joel, 08/09/2026)
        if key == 'g' {
            let artist = stop.artist.clone();
            self.google(&artist, &artist);
            return;
        }
        match key {
            'l' => {
                let weight = self.session.learned.like_artist(&stop.slug);
                say!(self, "\n↑ {} — more often (weight {weight:.2})", stop.artist);
                self.recompute();
            }
            's' => {
                let weight = self.session.learned.skip_artist(&stop.slug);
                say!(self, "\n↓ {} — less often (weight {weight:.2})", stop.artist);
                self.recompute();
            }
            'b' => {
                self.session.learned.ban_artist(&stop.slug);
                let before = self.session.timeline.queue.len();
                self.session.timeline.queue.retain(|s| s.slug != stop.slug);
                self.clamp_selection();
                say!(self, 
                    "\n⊘ {} — never again ({} track(s) removed from the queue)",
                    stop.artist,
                    before - self.session.timeline.queue.len()
                );
                self.recompute();
            }
            'e' => self.edit_card(&stop),
            // `aS` — what the agent proposes around this artist (2026-10-07)
            'S' => {
                if stop.slug.is_empty() || !self.session.catalog.cards.contains_key(&stop.slug) {
                    say!(self, "({} has no card — :generate them first, then aS)", stop.artist);
                    return;
                }
                self.suggest_for(&stop.slug.clone(), false);
            }
            'c' => {
                // `ac` — a connection of your own (Joel, 2026-09-23). It
                // lives in `learned/`, never in the card: a card is
                // knowledge one may propose, this is one ear's taste. A
                // card link is written by hand now, through `ae`.
                if stop.slug.is_empty() || !self.session.catalog.cards.contains_key(&stop.slug) {
                    say!(self, "({} has no card — :generate them first, then ac)", stop.artist);
                    return;
                }
                let name = self.session.catalog.cards[&stop.slug].name.clone();
                say!(self, "connect {name} — pick an artist (esc cancels)");
                self.open_connect(&stop.slug, &name);
            }
            _ => {}
        }
    }

    /// The long tail of one artist: what `discography/` lists, matched with
    /// Spotify on this machine (0027 §4, 0028 §5). Says nothing: the caller
    /// decides what the listener needs to hear.
    ///
    /// `Ok(true)` when a tail is there to use — matched again behind if it
    /// is past its month or incomplete —, `Ok(false)` when the match was
    /// launched (it reports as `Job::Harvested`), `Err` when it cannot be:
    /// no Spotify id, or no `discography/` file yet — then MusicBrainz is
    /// asked for it (0029 §4), and the match follows when it is committed.
    fn harvest(&mut self, slug: &str, quiet: bool) -> Result<bool, String> {
        if self.session.tail.fresh(slug) {
            return Ok(true);
        }
        let releases = crate::releases::read(&self.session.catalog_dir, slug);
        let usable = self.session.tail.has(slug);
        if self.session.harvesting.contains_key(slug) {
            return Ok(usable);
        }
        // one match behind at a time: each is minutes on the shared client
        // id, and a branch on show does not need it now — the next need
        // asks again. What the listener asks for always goes.
        if quiet && !self.session.harvesting.is_empty() {
            return if usable { Ok(true) } else { Err("another discography is being matched".to_string()) };
        }
        let card = &self.session.catalog.cards[slug];
        let Some(spotify_id) = card.spotify.clone() else {
            return Err(format!("{} has no Spotify id in its card", card.name));
        };
        let Some(releases) = releases else {
            let name = card.name.clone();
            self.release(slug);
            return if usable { Ok(true) } else { Err(format!("no discography of {name} yet — asking MusicBrainz")) };
        };
        // an old tail plays on while the new match runs: nobody waits on it
        let quiet = quiet || usable;
        if !quiet {
            self.spotify_used.set(std::time::Instant::now());
        }
        self.session.harvesting.insert(slug.to_string(), quiet);
        let web = self.session.web.clone();
        let tx = self.jobs_tx.clone();
        let slug = slug.to_string();
        tokio::task::spawn_local(async move {
            let result = crate::spotify::WebApi::discography(&web, &spotify_id, &releases)
                .await
                .map_err(|why| format!("unreachable ({why})"));
            let _ = tx.send(Job::Harvested { slug, result, quiet });
        });
        Ok(usable)
    }

    /// The artists the warm-up prepares, in its order (Joel, 2026-10-21):
    /// what is about to play — the current artist, the queue, the branches
    /// on show —, then the artists listened to, the most familiar first.
    /// Banned artists, cards without a Spotify id or a `discography/`
    /// file, and matches still fresh are left out.
    fn warm_order(&self) -> Vec<String> {
        let mut soon: Vec<String> = Vec::new();
        let stops = self.session.timeline.current.iter().chain(self.session.timeline.queue.iter()).chain(self.session.branches.iter().flat_map(|b| b.stops.iter()));
        for stop in stops {
            if !stop.slug.is_empty() && !soon.contains(&stop.slug) {
                soon.push(stop.slug.clone());
            }
        }
        let mut listened: Vec<(f32, String)> = self
            .session
            .catalog
            .cards
            .iter()
            .map(|(slug, card)| (self.session.learned.familiarity01(slug, &card.name), slug.clone()))
            .filter(|(familiarity, slug)| *familiarity > 0.0 && !soon.contains(slug))
            .collect();
        listened.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        soon.into_iter()
            .chain(listened.into_iter().map(|(_, slug)| slug))
            .filter(|slug| self.warmable(slug))
            .collect()
    }

    /// One the warm-up may take: a card with a Spotify id and a
    /// `discography/` file, not banned.
    fn warmable(&self, slug: &str) -> bool {
        self.session.catalog.cards.get(slug).is_some_and(|card| card.spotify.is_some())
            && !self.session.learned.artist_is_banned(slug)
            && crate::releases::path_of(&self.session.catalog_dir, slug).exists()
    }

    /// The background warm-up, on the second's tick: one artist at a time,
    /// `warm_pause_seconds` between two, never within a minute of the
    /// player's own calls nor while another match runs — so a track to
    /// play or an `ad` never queues behind it. Says nothing; `:catalog`
    /// counts what is ready.
    fn warm(&mut self) {
        let now = std::time::Instant::now();
        if now < self.warm_next || self.warming.is_some() || !self.session.harvesting.is_empty() {
            return;
        }
        if now.duration_since(self.spotify_used.get()) < std::time::Duration::from_secs(60) {
            return;
        }
        let Some(slug) = self.warm_order().into_iter().find(|slug| !self.session.tail.fresh(slug)) else {
            // everything is ready: look again in a while
            self.warm_next = now + std::time::Duration::from_secs(600);
            return;
        };
        self.warm_next = now + std::time::Duration::from_secs_f32(crate::config::tuning().warm_pause_seconds);
        if matches!(self.harvest(&slug, true), Ok(_)) && self.session.harvesting.contains_key(&slug) {
            self.warming = Some(slug);
        }
    }

    /// `:catalog`'s count: of the artists the warm-up prepares, how many
    /// have a fresh match.
    fn warm_count(&self) -> (usize, usize) {
        let listened: Vec<&String> = self
            .session
            .catalog
            .cards
            .iter()
            .filter(|(slug, card)| self.session.learned.familiarity01(slug, &card.name) > 0.0)
            .map(|(slug, _)| slug)
            .filter(|slug| self.warmable(slug))
            .collect();
        let ready = listened.iter().filter(|slug| self.session.tail.fresh(slug)).count();
        (ready, listened.len())
    }

    /// What `ad` shows of an artist: what plays — the match, and nothing
    /// it has not found. Before an artist's first match the screen holds
    /// the tops and fills in; it never shows a release to take it back
    /// (Joel, 2026-10-21: "why show what will never play?").
    fn discography_view(&self, slug: &str) -> Vec<crate::discography::TailTrack> {
        self.session.tail.of(slug).to_vec()
    }

    /// A card with no `discography/` file: harvest it from MusicBrainz
    /// behind, once (0029 §4). It reports as `Job::Released`.
    fn release(&mut self, slug: &str) {
        if crate::releases::path_of(&self.session.catalog_dir, slug).exists() || self.session.releasing.contains(slug) {
            return;
        }
        let Some(mbid) = self.session.catalog.cards.get(slug).and_then(|c| c.mbid.clone()) else {
            return;
        };
        self.session.releasing.insert(slug.to_string());
        let tx = self.jobs_tx.clone();
        let slug = slug.to_string();
        tokio::task::spawn_local(async move {
            let result = tokio::task::spawn_blocking(move || crate::releases::harvest(&mbid))
                .await
                .unwrap_or_else(|e| Err(format!("the harvest was interrupted ({e})")));
            let _ = tx.send(Job::Released { slug, result });
        });
    }

    // --- the discography modal (`ad`) ---------------------------------------

    /// What a gesture aims at: the **highlighted** line if there is one,
    /// the current track otherwise. The selection plays nothing, it is
    /// visible; so it is in charge when it exists.
    fn target(&self) -> Option<crate::engine::Stop> {
        // at the home the axis is not on screen: a highlight left behind
        // by `q` must not steer a gesture, what plays is the target (Joel,
        // 23/09/2026)
        self.session.timeline.target(self.selection.filter(|_| self.screen != Screen::Home)).cloned()
    }

    /// Open the discography. The tail is usually cached already (`:warm`,
    /// an encore); otherwise it is harvested here, the only async moment
    /// of the whole modal.
    async fn open_explore(&mut self) {
        let Some(stop) = self.target() else {
            say!(self, "(nothing playing)");
            return;
        };
        if stop.slug.is_empty() {
            say!(self, "({} — off-catalog, no card to fix)", stop.artist);
            return;
        }
        self.open_explore_of(&stop.slug, &stop.artist).await;
        // on the track's own album, the cursor on it (Joel, 2026-11-17);
        // still matching, it lands when the discography does
        if let Some(screen) = self.explore.as_mut().filter(|s| s.slug == stop.slug) {
            if !screen.aim(stop.uri.as_deref(), &stop.title) && !screen.loading {
                screen.notice = format!("({} is not in the discography — tA opens its album)", stop.title);
            }
        }
    }

    /// `tA` — the targeted track's album (Joel, 2026-11-17): in the
    /// discography when it holds it, the cursor on the track; otherwise the
    /// album as Spotify has it, alone, fetched behind (`Job::Album`). Off
    /// the catalog too: a track only needs its recording.
    async fn track_album(&mut self) {
        let Some(stop) = self.target() else {
            say!(self, "(nothing playing)");
            return;
        };
        if !stop.slug.is_empty() {
            let tail = self.session.tail.of(&stop.slug);
            // the recording named, or the copy of the title the player takes
            let held = match &stop.uri {
                Some(uri) => tail.iter().any(|t| &t.uri == uri),
                None => crate::discography::find(tail, &stop.title).is_some(),
            };
            // never matched yet: `ad` matches, and lands when it is there
            if held || !self.session.tail.has(&stop.slug) {
                self.open_explore().await;
                return;
            }
        }
        let artist_id = self.artist_id_of(&stop.slug);
        let uri = stop.uri.clone().or_else(|| match self.session.web.try_lock().ok()?.cached(&stop.title, &stop.artist, artist_id.as_deref())? {
            Resolved::Track(uri) => Some(uri),
            _ => None,
        });
        let Some(uri) = uri else {
            say!(self, "({} — not found on Spotify yet, its album is unknown)", stop.title);
            return;
        };
        let Some(id) = uri.strip_prefix("spotify:track:").map(String::from) else {
            say!(self, "({} — not a Spotify track, no album)", stop.title);
            return;
        };
        say!(self, "… the album of {}", stop.title);
        self.spotify_used.set(std::time::Instant::now());
        let web = self.session.web.clone();
        let tx = self.jobs_tx.clone();
        tokio::task::spawn_local(async move {
            let result = async {
                let track = web.lock().await.get_json(&format!("https://api.spotify.com/v1/tracks/{id}?market=from_token")).await?;
                let album = track["album"]["id"].as_str().ok_or("the track carries no album")?.to_string();
                web.lock().await.get_json(&format!("https://api.spotify.com/v1/albums/{album}?market=from_token")).await
            }
            .await;
            let _ = tx.send(Job::Album { stop, uri, result });
        });
    }

    /// The discography of one artist with a card — from the axis, or from
    /// the home's collection.
    async fn open_explore_of(&mut self, slug: &str, artist: &str) {
        let stop = crate::engine::Stop {
            slug: slug.to_string(),
            artist: artist.to_string(),
            title: String::new(),
            source: crate::engine::Source::Outside,
            head: None,
            encore: false,
            uri: None,
        };
        // a harvest from before the dates cannot make an album: the cache
        // is regenerable and outside the repo, redo it rather than show it
        // wrong
        if self.session.tail.has(&stop.slug) && !self.session.tail.dated(&stop.slug) {
            self.session.tail.forget(&stop.slug);
        }
        // the screen opens on what we have — the tops, the learned — and
        // the discography comes behind, saying so (Joel, 08/09/2026)
        let loading = match self.harvest(&stop.slug, false) {
            Ok(known) => !known,
            // no file yet: MusicBrainz first, then the match (0029 §4)
            Err(_) if self.session.releasing.contains(&stop.slug) => true,
            Err(why) => {
                say!(self, "⏹ {why}");
                false
            }
        };
        let playing = self.session.timeline.current.as_ref().map(|s| s.title.clone());
        let shown = self.discography_view(&stop.slug);
        let mut screen = crate::explore::Explore::open(
            &stop.slug,
            &self.session.catalog.cards[&stop.slug],
            &shown,
            &self.session.learned,
            playing.as_deref(),
        );
        if screen.albums.is_empty() && !loading {
            say!(self, "(nothing to show from {} — neither discography nor tops)", stop.artist);
            return;
        }
        // a match redone behind changes nothing on screen: only the very
        // first one says it is coming
        if loading {
            screen.loading = true;
            screen.notice = "… matching on Spotify — tops first".to_string();
        }
        crate::keys::set_modal(true);
        self.explore = Some(screen);
    }

    /// The modal's keys (`keys::parse_modal`). It never returns `false`:
    /// forkstify is not quit from a list of tracks.
    fn on_explore_key(&mut self, cmd: Cmd) -> bool {
        // the close guard only holds for the esc that follows
        if !matches!(cmd, Cmd::Escape) {
            if let Some(screen) = self.explore.as_mut() {
                screen.confirm_close = false;
            }
        }
        // a lone album of an artist with no card: nothing to learn nor to
        // write, and no artist to set off from — it only plays
        let cardless = self.explore.as_ref().is_some_and(|screen| screen.slug.is_empty());
        if cardless && matches!(cmd, Cmd::Track('l' | 'b') | Cmd::AlbumTop | Cmd::AlbumNow | Cmd::Auto) {
            if let Some(screen) = self.explore.as_mut() {
                screen.notice = "(off-catalog — e, ti and a play from here, nothing is learned)".into();
            }
            return true;
        }
        match cmd {
            Cmd::Track('l') => self.explore_measure(true),
            Cmd::Track('b') => self.explore_measure(false),
            Cmd::Track('i') => self.explore_insert(),
            Cmd::Enqueue => self.explore_enqueue(),
            Cmd::AlbumQueue => self.explore_album_queue(),
            Cmd::AlbumNow => self.explore_album_now(),
            Cmd::Auto => self.explore_enter(),
            Cmd::Escape => self.close_explore(),
            Cmd::Typing(line) => self.typed = line.unwrap_or_default(),
            Cmd::Pending(seq) => self.typed = seq,
            other => {
                let Some(screen) = self.explore.as_mut() else { return true };
                // what is visible is not said: only a gesture with no
                // visible effect leaves a line
                screen.notice.clear();
                match other {
                    Cmd::Up => screen.move_by(-1),
                    Cmd::Down => screen.move_by(1),
                    Cmd::Top => screen.go_top(),
                    Cmd::Bottom => screen.go_bottom(),
                    Cmd::PageDown => screen.album_by(1),
                    Cmd::PageUp => screen.album_by(-1),
                    Cmd::Prev => screen.fold(),
                    Cmd::Next => screen.unfold(),
                    Cmd::Sort => screen.toggle_sort(),
                    Cmd::Filter => screen.cycle_filter(),
                    Cmd::AlbumTop => screen.top_album(ALBUM_TOPS),
                    // `a`/`A` are handled outside this arm: they touch the
                    // queue, and the queue is not the modal's to reach
                    // through `screen`
                    Cmd::AlbumQueue | Cmd::AlbumNow => {}
                    Cmd::Undo => screen.undo(),
                    Cmd::Search(query) => screen.search(&query),
                    Cmd::Unknown(seq) => screen.notice = format!("({seq} does nothing here)"),
                    _ => {}
                }
            }
        }
        true
    }

    /// `tl` / `tb` in the modal: these are **measures**, they write to
    /// `learned/` at once and without asking (0013) — 0017 will commit them
    /// with the rest. Nothing to do with the batch of tops.
    fn explore_measure(&mut self, like: bool) {
        let Some(mut screen) = self.explore.take() else { return };
        let Some(title) = screen.track().map(|track| track.title.clone()) else {
            screen.notice = "(move onto a track)".into();
            self.explore = Some(screen);
            return;
        };
        if like {
            if self.session.learned.track_liked(&screen.slug, &title) {
                self.session.learned.unlike_track(&screen.slug, &title);
                screen.notice = format!("♡ {title} — like removed");
            } else {
                self.session.learned.like_track(&screen.slug, &title);
                screen.notice = format!("♥ {title} — liked");
            }
            // the same track may be sitting in the queue behind the modal
            let slug = screen.slug.clone();
            self.remark(&slug, &title);
        } else {
            self.session.learned.ban_track(&screen.slug, &title);
            self.session.timeline.queue.retain(|stop| stop.title != title);
            screen.notice = format!("⊘ {title} — never again");
        }
        screen.refresh(&self.session.learned);
        self.explore = Some(screen);
    }

    /// `e` — queue the track without closing. An edit only counts for the
    /// engine at the next launch; the queue plays tonight, and that is how
    /// we leave the discography.
    fn explore_enqueue(&mut self) {
        let Some(mut screen) = self.explore.take() else { return };
        let Some((title, source, uri)) =
            screen.track().map(|track| (track.title.clone(), mark_of(track), track.uri.clone()))
        else {
            screen.notice = "(move onto a track)".into();
            self.explore = Some(screen);
            return;
        };
        self.session.timeline.queue.push_back(crate::engine::Stop {
            slug: screen.slug.clone(),
            artist: screen.name.clone(),
            title: title.clone(),
            source,
            head: None,
            // the encore's ↻ glyph: it is the same gesture, the list says so
            encore: true,
            // the row's own recording: the live take on a live album
            uri,
        });
        screen.notice = format!("↻ {title} — queued ({} up next)", self.session.timeline.queue.len());
        self.explore = Some(screen);
    }

    /// `ti` in the discography — the highlighted track **right after what
    /// plays**, the modal staying open (Joel, 2026-10-21): the `ti` of the
    /// listening, without the search, the anchor being what plays. Marked
    /// "inserted (ti)" in the list, as there.
    fn explore_insert(&mut self) {
        let Some(mut screen) = self.explore.take() else { return };
        let Some((title, source, uri)) =
            screen.track().map(|track| (track.title.clone(), mark_of(track), track.uri.clone()))
        else {
            screen.notice = "(move onto a track)".into();
            self.explore = Some(screen);
            return;
        };
        self.session.timeline.queue.push_front(crate::engine::Stop {
            slug: screen.slug.clone(),
            artist: screen.name.clone(),
            title: title.clone(),
            source,
            head: Some(crate::engine::Head { label: title.clone(), reason: "inserted (ti)".to_string() }),
            encore: false,
            uri,
        });
        screen.notice = match &self.session.timeline.current {
            Some(current) => format!("→ {title} — next, after {}", current.title),
            None => format!("→ {title} — next"),
        };
        self.explore = Some(screen);
    }

    /// `a` in the discography — **the whole album at the end of the
    /// queue**, in its own order, the modal staying open: the sibling of
    /// `e`, which queues one track (Joel, 2026-09-28). The album is the
    /// one the cursor is in, header line or track row alike; banned
    /// tracks are left out.
    fn explore_album_queue(&mut self) {
        let Some(mut screen) = self.explore.take() else { return };
        let queued: Option<(String, Vec<(String, crate::engine::Source, Option<String>)>)> =
            screen.album_playlist().map(|(album, tracks)| {
                let tracks = tracks
                    .into_iter()
                    .map(|track| (track.title.clone(), mark_of(track), track.uri.clone()))
                    .collect();
                (album, tracks)
            });
        let Some((album, tracks)) = queued else {
            screen.notice = "(nothing playable in this album)".into();
            self.explore = Some(screen);
            return;
        };
        let count = tracks.len();
        for (title, source, uri) in tracks {
            self.session.timeline.queue.push_back(crate::engine::Stop {
                slug: screen.slug.clone(),
                artist: screen.name.clone(),
                title,
                source,
                head: None,
                // the encore's ↻ glyph, like `e`: it is the same gesture,
                // a handful of tracks at once
                encore: true,
                uri,
            });
        }
        screen.notice =
            format!("↻ {album} — {count} track(s) queued ({} up next)", self.session.timeline.queue.len());
        self.explore = Some(screen);
    }

    /// `A` in the discography — **the whole album as the playlist**: what
    /// was still to come is dropped, the album opens a fresh journey in
    /// its own order and the branches fork from the artist afterwards
    /// (Joel, 2026-09-28). The same thing ⏎ does on an album line, from
    /// anywhere inside the album. The capital is the heavy one, as `f!` is
    /// to `f` while listening.
    fn explore_album_now(&mut self) {
        let Some(mut screen) = self.explore.take() else { return };
        let titles: Option<Vec<(String, Option<String>)>> = screen
            .album_playlist()
            .map(|(_, tracks)| tracks.into_iter().map(|track| (track.title.clone(), track.uri.clone())).collect());
        let Some(titles) = titles else {
            screen.notice = "(nothing playable in this album)".into();
            self.explore = Some(screen);
            return;
        };
        let (slug, name) = (screen.slug.clone(), screen.name.clone());
        crate::keys::set_modal(false);
        self.album_requested = Some((slug, name, titles));
        // `start_album` closes the modal: it starts a journey from nothing
        self.explore = Some(screen);
    }

    /// ⏎ — write the batch: **one read, one write, one commit**. That is
    /// the point of the pending state (maquette 1a): fix five tops in one
    /// thought, it makes a single commit.
    fn explore_write(&mut self) {
        let Some(mut screen) = self.explore.take() else { return };
        if screen.pending.is_empty() {
            screen.notice = "(nothing to write — a measure is already taken)".into();
            self.explore = Some(screen);
            return;
        }
        let done = crate::edit::set_tops(
            &self.session.catalog_dir,
            &screen.slug,
            &screen.name,
            &screen.adds(),
            &screen.removes(),
        );
        match done {
            Ok(edit) => {
                let summary = edit.summary.clone();
                screen.notice = match crate::edit::commit(&self.session.catalog_dir, &edit) {
                    Ok(()) => format!("✓ {summary} — committed (engine sees it next launch)"),
                    Err(why) => format!("✓ {summary} — written, but not committed ({why})"),
                };
                screen.written();
            }
            Err(why) => screen.notice = format!("(nothing done: {why})"),
        }
        self.explore = Some(screen);
    }

    /// ⏎ — write the batch if there is one (one commit, as before), then,
    /// on a track, **start a new seed from it**: the track plays, the
    /// branches fork from its artist (Joel, 11/09/2026). On an album line,
    /// enter only writes.
    fn explore_enter(&mut self) {
        let pending = self.explore.as_ref().is_some_and(|screen| !screen.pending.is_empty());
        if pending {
            self.explore_write();
        }
        let Some(screen) = self.explore.as_mut() else { return };
        if let Some(track) = screen.track() {
            if track.banned {
                screen.notice = format!("(⊘ {} is banned — tl takes it back)", track.title);
            } else {
                let choice = Choice::Track { slug: screen.slug.clone(), title: track.title.clone(), uri: track.uri.clone() };
                crate::keys::set_modal(false);
                self.start_requested = Some(choice);
            }
            return;
        }
        // on an album line: start a seed of the whole album (Joel,
        // 14/09/2026). The same gesture as `A`, through the same helper so
        // the two cannot disagree on the order
        if screen.album_here().is_some() {
            self.explore_album_now();
        }
    }

    /// esc — close. With pending edits, the first esc warns: they are not
    /// written, and nothing on screen would say so once the modal is
    /// closed.
    fn close_explore(&mut self) {
        let Some(mut screen) = self.explore.take() else { return };
        if !screen.pending.is_empty() && !screen.confirm_close {
            screen.confirm_close = true;
            screen.notice = format!(
                "⚑ {} unwritten edit(s) — ⏎ to write, esc again to discard them",
                screen.pending.len()
            );
            self.explore = Some(screen);
            return;
        }
        crate::keys::set_modal(false);
        if !screen.pending.is_empty() {
            say!(self, "(discography closed — {} edit(s) discarded)", screen.pending.len());
        }
        self.tui.clear();
    }

    /// `:` commands — 0013 makes every key the shortcut of one. Only
    /// `:size` is served so far: it replaces the old `b<n>`, which the
    /// move to raw mode dropped on the way.
    /// `:catalog` — the state in one line, then what is under it.
    /// The screen's height, for what scrolls: the terminal's, or a
    /// generous guess when it cannot be asked.
    fn tui_height(&self) -> u16 {
        self.tui.height().unwrap_or(40)
    }

    /// `ae` — the card in `$EDITOR`, right here (Joel, 20/09/2026). The
    /// key reader parks, the terminal goes back to the editor, the
    /// alternate screen too; when the editor closes, the card is read
    /// again: readable and changed, it is committed and the engine follows
    /// on the spot; unreadable, it is said and left uncommitted to fix.
    /// The loop blocks meanwhile — the sound goes on in its own thread,
    /// but a track ending waits for the editor to close.
    fn edit_card(&mut self, stop: &crate::engine::Stop) {
        if stop.slug.is_empty() || !self.session.catalog.cards.contains_key(&stop.slug) {
            say!(self, "({} has no card — :generate them first, then ae)", stop.artist);
            return;
        }
        let path = crate::edit::card_path(&self.session.catalog_dir, &stop.slug);
        let name = self.session.catalog.cards[&stop.slug].name.clone();
        let before = std::fs::read_to_string(&path).unwrap_or_default();
        if !self.in_editor(&path) {
            return;
        }
        let after = std::fs::read_to_string(&path).unwrap_or_default();
        if after == before {
            say!(self, "({name} — unchanged)");
            return;
        }
        match toml::from_str::<crate::catalog::Card>(&after) {
            Ok(card) => {
                self.session.catalog.cards.insert(stop.slug.clone(), card);
                let edit = crate::edit::edited_by_hand(&self.session.catalog_dir, &stop.slug, &name);
                match crate::edit::commit(&self.session.catalog_dir, &edit) {
                    Ok(()) => say!(self, "✓ {name} — edited by hand, committed"),
                    Err(why) => say!(self, "⏹ {name} — edited, not committed: {why}"),
                }
                self.recompute();
            }
            Err(why) => say!(self, "⏹ {name} — the card does not read: {} — ae again to fix it, nothing committed", why.message()),
        }
    }

    /// Hand the terminal to `$EDITOR` on one file and take it back when it
    /// closes: the key reader parks, the screen goes back to the editor.
    /// Without that, a terminal editor shares the keyboard with forkstify —
    /// the `q` of a `:wq` quit it (Joel, 2026-10-20, `o` on a conflict that
    /// went through `xdg-open`). False when no editor ran: none named (the
    /// path is said instead — opening it elsewhere could not be waited
    /// for), or one that failed to start.
    fn in_editor(&mut self, path: &std::path::Path) -> bool {
        let editor = std::env::var("VISUAL")
            .or_else(|_| std::env::var("EDITOR"))
            .ok()
            .filter(|e| !e.trim().is_empty());
        let Some(editor) = editor else {
            say!(self, "→ {} — no $EDITOR: set one, or :catalog shell to edit it there", path.display());
            return false;
        };
        crate::keys::suspend_reader(true);
        std::thread::sleep(std::time::Duration::from_millis(150));
        crate::keys::raw_pause();
        self.tui.suspend();
        let status = std::process::Command::new("sh")
            .arg("-c")
            .arg(format!("{editor} \"$1\""))
            .arg("forkstify")
            .arg(path)
            .status();
        crate::keys::raw_resume();
        crate::keys::drain_input();
        self.tui.resume();
        crate::keys::suspend_reader(false);
        // painted right here, whatever comes next: the screen must not
        // stay blank until the next gesture
        self.paint();
        if let Err(why) = status {
            say!(self, "⏹ {editor}: {why}");
            return false;
        }
        true
    }

    fn catalog_status(&mut self) {
        let status = crate::fork::status(&self.session.catalog_dir);
        if status.merging || status.pending {
            // a stopped merge: resuming is what :catalog is for then
            match crate::fork::resume(&self.session.catalog_dir) {
                Ok(update) => {
                    self.conflicts.clear();
                    if let Ok(mut catalog) = Catalog::load(&self.session.catalog_dir) {
                        self.session.learned.weave_into(&mut catalog);
                        self.session.catalog = catalog;
                        self.recompute();
                    }
                    self.tell(format!("⇅ {}", update.word));
                    return;
                }
                Err(why) => self.tell(format!("⊘ {why}")),
            }
        }
        let mut lines = status.lines();
        let (ready, all) = self.warm_count();
        let at = lines.len().saturating_sub(2);
        lines.insert(at, format!("  discographies ready  {ready} / {all} — matched with Spotify in the background, the most familiar first"));
        self.overlay = Some(("C — the catalog".into(), lines));
    }

    /// `Cd`, `Cp`, `Cu`: git off the loop, the answer comes back as a job.
    fn catalog_gesture(&mut self, key: char) {
        if self.catalog_busy {
            self.tell("(the catalog is busy — one gesture at a time)".to_string());
            return;
        }
        let dir = self.session.catalog_dir.clone();
        let tx = self.jobs_tx.clone();
        let what = match key {
            'd' => "… C diff — fetch upstream, comparing to the reference",
            'p' => "… C propose — fetch upstream, worktree proposal, commit, push",
            _ => "… C update — learned committed, fetch upstream, merge, index",
        };
        self.tell(what.to_string());
        self.catalog_busy = true;
        tokio::task::spawn_local(async move {
            let job = tokio::task::spawn_blocking(move || match key {
                'd' => Job::Diffed(crate::fork::diff(&dir)),
                'p' => Job::Proposed(crate::fork::propose(&dir)),
                _ => Job::Updated(crate::fork::update(&dir)),
            })
            .await
            .unwrap_or_else(|e| Job::Diffed(Err(format!("interrupted ({e})"))));
            let _ = tx.send(job);
        });
    }

    /// `o` — the first card a stopped merge waits on, in `$EDITOR`, the
    /// terminal handed over as for `ae`; once it reads with no marker left,
    /// it is added for the merge and `o` moves to the next.
    fn open_conflict(&mut self) {
        let Some(slug) = self.conflicts.first().cloned() else {
            self.tell("(nothing to open — o opens a card a merge stopped on)".to_string());
            return;
        };
        let path = crate::edit::card_path(&self.session.catalog_dir, &slug);
        if !self.in_editor(&path) {
            return;
        }
        // resolved = no marker left and a card that reads: added for the
        // merge, and the next one is a key away
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        let marked = text.lines().any(|l| l.starts_with("<<<<<<<") || l.starts_with("=======") || l.starts_with(">>>>>>>"));
        if marked {
            return self.tell(format!("⊘ {slug} — conflict markers left: o to open it again"));
        }
        if let Err(why) = toml::from_str::<crate::catalog::Card>(&text) {
            return self.tell(format!("⊘ {slug} — the card does not read ({}): o to open it again", why.message()));
        }
        let added = std::process::Command::new("git").arg("-C").arg(&self.session.catalog_dir).args(["add", "--"]).arg(&path).status();
        if !added.is_ok_and(|s| s.success()) {
            return self.tell(format!("⏹ {slug} — resolved, but git add failed: by hand, then :catalog"));
        }
        self.conflicts.retain(|s| *s != slug);
        match self.conflicts.first() {
            Some(next) => self.tell(format!("✓ {slug} resolved — o opens {next} ({} left)", self.conflicts.len())),
            None => self.tell(format!("✓ {slug} resolved — the last one: :catalog completes the update")),
        }
    }

    /// `:catalog shell` — the desktop's terminal, opened in the fork, for
    /// what the gestures do not cover: a `git log`, a card by hand (Joel,
    /// 23/09/2026). `xdg-terminal-exec` — the default-terminal
    /// specification, what Omarchy sets `$TERMINAL` to — takes the
    /// directory; failing that, `$TERMINAL` is launched from it. Its own
    /// process group, so closing the terminal forkstify runs in does not
    /// take the new one down.
    fn catalog_shell(&mut self) {
        use std::os::unix::process::CommandExt;
        use std::process::{Command, Stdio};
        let dir = self.session.catalog_dir.clone();
        let quiet = |mut command: Command| {
            command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).process_group(0);
            command
        };
        let mut launch = Command::new("xdg-terminal-exec");
        launch.arg(format!("--dir={}", dir.display()));
        let spawned = quiet(launch).spawn().or_else(|why| match std::env::var("TERMINAL") {
            Ok(terminal) => {
                let mut launch = Command::new(terminal);
                launch.current_dir(&dir);
                quiet(launch).spawn()
            }
            Err(_) => Err(why),
        });
        match spawned {
            Ok(_) => self.tell(format!("→ a terminal in {}", dir.display())),
            Err(why) => self.tell(format!("⏹ no terminal ({why}) — the fork is at {}", dir.display())),
        }
    }

    fn colon(&mut self, text: &str) {
        let mut words = text.split_whitespace();
        match (words.next(), words.next()) {
            (Some("size"), Some(n)) => match n.parse::<usize>() {
                Ok(n) if (1..=9).contains(&n) => {
                    self.size = n;
                    say!(self, "Branch size: {n}");
                }
                _ => say!(self, "Size expected between 1 and 9."),
            },
            (Some("size"), None) => say!(self, "Branch size: {}", self.size),
            (Some("comfort"), Some(n)) => match n.parse::<u8>() {
                Ok(n) if n <= 5 => {
                    self.session.comfort = Comfort::new(n);
                    crate::config::remember_comfort(n);
                    say!(self, "Comfort zone: {n} — {}", comfort_word(n));
                    // the dial changes which branches make sense from here
                    self.recompute();
                    self.preview();
                }
                _ => say!(self, "Comfort expected between 0 (exploration) and 5 (cocoon)."),
            },
            (Some("warm"), _) => self.warm_requested = true,
            // `fw` spelled out: the rest of the line names the artist
            (Some("wander"), _) => {
                self.wander_requested = Some(text.split_whitespace().skip(1).collect::<Vec<_>>().join(" "));
            }
            // `ad` spelled out (0013: every key is the shortcut of a
            // command)
            (Some("discography"), _) => self.explore_requested = true,
            (Some("album"), _) => self.album_wanted = true,
            // the personal overlay is computed, not stored
            // :search opens the modal — empty, or prefilled with the text
            (Some("search"), _) => {
                self.search_requested = Some(text.trim().trim_start_matches("search").trim().to_string());
            }
            // :generate — bring in a missing artist, then start from them
            // (0016). The card comes in a few seconds. A last word shaped
            // like a MBID replaces the search by name (Joel, 09/09/2026);
            // and if the artist was proposed as a gap, its branch is
            // taken, not a jump to them.
            (Some("generate"), Some(_)) => {
                self.generate_asked(text.trim().trim_start_matches("generate"));
            }
            (Some("generate"), None) => {
                say!(self, "usage: :generate <artist name> [mbid]")
            }
            // the setup, replayed: the session closes on it and home comes
            // back after (workstream A, `docs/design/before-release.md`)
            (Some("setup"), _) => self.leave = Some(crate::setup::Replay::All),
            (Some("library"), _) => self.leave = Some(crate::setup::Replay::Library),
            (Some("sync"), _) | (Some("push"), _) => self.resync(),
            // the catalog, as commands (workstream B): the state in one line,
            // the three gestures, and the way out of the local mode
            (Some("catalog"), None) => self.catalog_status(),
            // every connection drawn with `ac`, in one block (Joel,
            // 23/09/2026) — read-only: setting one goes through `ac`
            (Some("connections"), _) => self.connections_overlay(),
            // what the agent proposes: the list, or one artist — `again`
            // asks anew rather than showing what waits (2026-10-07)
            (Some("suggest"), None) | (Some("suggest"), Some("all")) => self.suggest_all(false),
            (Some("suggest"), Some("more")) => self.suggest_all(true),
            (Some("suggest"), Some(_)) => {
                let mut words: Vec<&str> = text.split_whitespace().skip(1).collect();
                let again = words.last() == Some(&"again");
                if again {
                    words.pop();
                }
                let name = words.join(" ");
                match self.session.catalog.search_names(&name, 1).into_iter().next() {
                    Some(slug) => self.suggest_for(&slug, again),
                    None => say!(self, "({name}: no card of that name)"),
                }
            }
            (Some("catalog"), Some("diff")) => self.catalog_gesture('d'),
            (Some("catalog"), Some("propose")) => self.catalog_gesture('p'),
            (Some("catalog"), Some("update")) => self.catalog_gesture('u'),
            (Some("catalog"), Some("shell")) => self.catalog_shell(),
            (Some("catalog"), Some("fork")) => match text.split_whitespace().nth(2) {
                Some(url) => match crate::fork::fork(&self.session.catalog_dir, url) {
                    Ok(word) => say!(self, "✓ {word}"),
                    Err(why) => say!(self, "⏹ {why}"),
                },
                None => say!(self, "usage: :catalog fork <url of your fork>"),
            },
            (Some("catalog"), Some(other)) => say!(self, "(:catalog {other} — diff, propose, update, shell, or fork <url>)"),
            (Some("comfort"), None) => say!(self, 
                "Comfort zone: {} — {}",
                self.session.comfort.value(),
                comfort_word(self.session.comfort.value())
            ),
            (Some(other), _) => self.not_yet(&format!(":{other}"), "this command"),
            (None, _) => {}
        }
    }

    /// Keep where we stopped, so the home screen can offer to resume.
    fn remember(&self) {
        let Some(stop) = &self.session.timeline.current else { return };
        crate::home::remember(&LastSession {
            slug: stop.slug.clone(),
            name: stop.artist.clone(),
            title: stop.title.clone(),
            at: "just now".to_string(),
            // the whole journey, so resume brings it all back (Joel, 14/09/2026)
            past: self.session.timeline.past.clone(),
            current: Some(stop.clone()),
            queue: self.session.timeline.queue.iter().cloned().collect(),
            rounds: self.session.rounds.clone(),
        });
    }

    /// `r` — resume the saved journey: its history, the track that was
    /// playing, and what was still to come. An old save that predates the
    /// full journey falls back to starting from the last track (Joel,
    /// 14/09/2026).
    async fn restore(&mut self, saved: LastSession) {
        let (Some(current), false) = (saved.current, saved.rounds.is_empty()) else {
            self.start_journey(Choice::Track { slug: saved.slug, title: saved.title, uri: None }).await;
            return;
        };
        if self.session.timeline.current.is_some() {
            self.session.sound.stop();
        }
        self.session.timeline.current = None;
        self.session.loading = false;
        self.progress = None;
        self.selection = None;
        self.overlay = None;
        self.help_open = false;
        self.explore = None;
        self.notices.borrow_mut().clear();
        self.session.branches.clear();
        self.session.wandering = None;
        self.session.timeline.past = saved.past;
        self.session.timeline.queue = saved.queue.into_iter().collect();
        self.session.rounds = saved.rounds;
        self.screen = Screen::Session;
        self.tui.clear();
        // replay the track that was on air; the queue and history are back
        let _ = self.load_stop(current).await;
        self.recompute();
        self.render();
    }

    /// Say what an edit did, and commit it. An edit that leaves no
    /// readable trace is not one (0013).
    fn report(&self, done: Result<crate::edit::Edit, String>) {
        match done {
            Ok(edit) => {
                let summary = edit.summary.clone();
                match crate::edit::commit(&self.session.catalog_dir, &edit) {
                    Ok(()) => say!(self, "✓ {summary} — committed"),
                    Err(why) => say!(self, "✓ {summary} — written, but not committed ({why})"),
                }
                // the catalog in memory does not move: the edit counts at
                // the next launch, and it is better said
                say!(self, "  (the engine will take it into account next launch)");
            }
            Err(why) => say!(self, "(nothing done: {why})"),
        }
    }

    /// `fw` / `:wander [artist]` (feedback no. 6, settled on 2026-09-11):
    /// leave the universe. Bare, the engine draws heads far from the
    /// journey; with a name, the head is that artist of the catalog.
    /// It **proposes**, it does not apply (Joel, 28/09/2026): the far
    /// directions take the branch column and hold it, `f<n>` takes one
    /// like any branch, `fr` gives the playlist's own directions back.
    fn wander(&mut self, target: &str) {
        if self.session.rounds.is_empty() {
            say!(self, "(nothing is playing — fw wanders from a journey)");
            return;
        }
        let target = target.trim();
        let slug = if target.is_empty() {
            None
        } else {
            match self.session.catalog.search_names(target, 1).into_iter().next() {
                Some(slug) => Some(slug),
                None => {
                    say!(self, "(no \"{target}\" in the catalog — :generate {target} brings them in)");
                    return;
                }
            }
        };
        let named = slug.as_ref().map(|s| self.session.catalog.cards[s].name.clone());
        self.session.wandering = Some(slug);
        self.recompute();
        if self.session.branches.is_empty() {
            // nothing came of it: put the wander back down rather than
            // leave an empty column standing
            self.session.wandering = None;
            self.recompute();
            match named {
                Some(name) => say!(self, "(nothing of {name} left to play — the branches stay as they were)"),
                None => say!(self, "(nowhere far enough to wander — everything near is played)"),
            }
            return;
        }
        match named {
            Some(name) => say!(self, "\n↝ wander to {name} — f<n> takes it, fr comes back"),
            None => say!(self, "\n↝ wander — f<n> takes one, fr comes back to the playlist"),
        }
    }

    /// The session to librespot is opened again by itself, and the walk
    /// picks up at the track it was holding. It used to be "q then
    /// relaunch" on screen, and the evening stopped there (Joel,
    /// 2026-09-29).
    ///
    /// Called on the one-second tick, and it **does not wait**: opening a
    /// session takes seconds, and a dead access point takes all of the
    /// timeout. The work goes to a job, like a resolve or a harvest, so
    /// the keyboard stays answering while it tries.
    ///
    /// Only `alive()` triggers it — the session saying it is gone. A run
    /// of tracks that end in silence (`dry_tracks`) is a different
    /// ailment, more often a region lock than a broken session, and
    /// reopening on it would cut the sound for nothing.
    fn watch_sound(&mut self) {
        if self.session.sound.alive() {
            self.session.sound_retry = None;
            return;
        }
        let now = std::time::Instant::now();
        let first = self.session.sound_retry.is_none();
        let Some(wait) = next_attempt(self.session.sound_retry, now) else { return };
        if first {
            say!(self, "\n⟳ librespot — session lost, opening it again…");
        }
        // a zero wait marks "a job is out"; the answer sets the real one
        self.session.sound_retry = Some((now, std::time::Duration::ZERO));
        self.session.sound_next_wait = wait;
        let tx = self.jobs_tx.clone();
        tokio::task::spawn_local(async move {
            let result = match tokio::time::timeout(RECONNECT_TIMEOUT, crate::sound::Sound::connect()).await {
                Ok(opened) => opened.map_err(|why| why.to_string()),
                Err(_) => Err("no answer in time".to_string()),
            };
            let _ = tx.send(Job::Reconnected(Box::new(result)));
        });
    }

    /// The reconnection came back. On success the old `Sound` is dropped
    /// here — which stops the player that went with the dead session — and
    /// the **new** event channel goes back to the loop: the one it holds
    /// belongs to that player and closes with it, which the next `recv`
    /// would read as the end of the session.
    async fn reconnected(&mut self, result: Result<crate::sound::Sound, String>) -> Option<PlayerEventChannel> {
        let fresh = match result {
            Ok(sound) => sound,
            Err(why) => {
                let wait = self.session.sound_next_wait;
                self.session.sound_retry = Some((std::time::Instant::now(), wait));
                say!(self, "⏹ librespot — {why}; trying again in {}s", wait.as_secs());
                return None;
            }
        };
        // the old player lets go of the sound card before the new one ever
        // asks for it; dropping it here takes its event channel with it
        self.session.sound.stop();
        self.session.sound = fresh;
        self.session.sound_retry = None;
        // the Web API was blamed for the same outage: let the next call
        // say whether it is really down
        self.session.web_ok = true;
        let events = self.session.sound.events();
        // a track shown as playing when the session went is not playing
        // any more, and the fresh player holds nothing: put it back at the
        // head so the walk resumes **on it** rather than skipping it. The
        // one that failed to load is already there (`Advance::Blocked`).
        if let Some(stop) = self.session.timeline.current.take() {
            self.session.loading = false;
            self.progress = None;
            self.session.timeline.queue.push_front(stop);
        }
        // a session that went while paused stays paused: that is still
        // what the listener asked for, and `p` picks the queue back up
        if self.session.paused {
            say!(self, "✓ librespot — session back (paused: p starts again)");
            return Some(events);
        }
        say!(self, "✓ librespot — session back");
        if !self.session.timeline.queue.is_empty() {
            if let Advance::Blocked(why) = self.advance().await {
                self.blocked(&why);
            }
        }
        Some(events)
    }

    /// A gesture the grammar accepts but the code does not serve yet. Saying
    /// so beats a silent no-op: the key is right, the wiring is missing.
    fn not_yet(&self, keys: &str, what: &str) {
        say!(self, "\n{keys} — {what}: decided (0015), not wired yet.");
    }

    /// A `:` line, on either screen (Joel, 23/09/2026). `colon` reads it
    /// and leaves flags; here they are acted on — with the loop, which the
    /// keyboard does not have. False when the session is leaving for the
    /// setup.
    async fn run_colon(&mut self, text: &str) -> bool {
        self.colon(text);
        if self.leave.is_some() {
            return false;
        }
        if let Some(query) = self.search_requested.take() {
            self.open_finder(None, &query);
        }
        if let Some(target) = self.wander_requested.take() {
            self.wander(&target);
        }
        if std::mem::take(&mut self.warm_requested) {
            match self.aimed_artist() {
                Some((Some(slug), name)) => {
                    // `:warm` means "go and get it now": forget any cached
                    // harvest first, so an empty one no longer blocks the
                    // retry (Joel, 14/09/2026 — Jarvis Cocker stuck at 0)
                    self.session.tail.forget(&slug);
                    match self.harvest(&slug, false) {
                        Ok(true) => say!(self, "✓ discography of {name} — {} tracks already cached", self.session.tail.of(&slug).len()),
                        Ok(false) => say!(self, "… discography of {name} being fetched"),
                        Err(why) => say!(self, "⏹ {why}"),
                    }
                }
                Some((None, name)) => say!(self, "({name} has no card — ad generates it)"),
                None => say!(self, "(nothing highlighted — ↑↓ to choose)"),
            }
        }
        // `ad` spelled out: the modal over the listening, or over the home
        // on the highlighted line — an artist without a card is generated
        // first, as `ad` does there (0016)
        if std::mem::take(&mut self.explore_requested) {
            if self.screen != Screen::Home {
                self.open_explore().await;
            } else {
                match self.aimed_artist() {
                    Some((Some(slug), name)) => self.open_explore_of(&slug, &name).await,
                    Some((None, name)) => {
                        let slug = crate::generate::slugify(&name);
                        self.generate(&slug, Some(&name), None, None, After::Explore);
                    }
                    None => say!(self, "(nothing highlighted — ↑↓ to choose)"),
                }
            }
        }
        if std::mem::take(&mut self.album_wanted) {
            self.track_album().await;
        }
        true
    }

    /// The artist a `:warm` or `:discography` is aimed at: at the home the
    /// highlighted line of the collection — none when nothing is
    /// highlighted —, when listening the one under the needle: the
    /// highlighted row, otherwise what plays (0020), not the end of the
    /// branch chain, which is no longer what sounds (Joel, 14/09/2026).
    fn aimed_artist(&self) -> Option<(Option<String>, String)> {
        if self.screen == Screen::Home {
            return self.home.highlighted(&self.session.catalog, &self.session.learned);
        }
        let stop = self.target()?;
        let slug = self.card_of(&stop);
        let name = slug
            .as_ref()
            .map(|s| self.session.catalog.cards[s].name.clone())
            .unwrap_or_else(|| stop.artist.clone());
        Some((slug, name))
    }

    /// The `:` line is a namespace of its own (Joel, 23/09/2026): as soon
    /// as it opens, the helper lists the commands, narrowed to the word
    /// being typed — `:c` leaves catalog and comfort. It closes with the
    /// line, since the line's end is what clears the overlays.
    fn follow_line(&mut self, line: &str) {
        let Some(typed) = line.strip_prefix(':') else { return };
        if !self.help_open {
            self.overlay_scroll = 0;
            self.help_open = true;
            self.help_auto = true;
        }
        self.commands_help(typed);
    }

    /// The commands level of the helper: one table for both screens, every
    /// command works on both (Joel, 23/09/2026).
    fn commands_help(&mut self, typed: &str) {
        const COMMANDS: &[(&str, &str)] = &[
            (":search [text]", "search — the modal: catalog then Spotify, enter takes"),
            (":generate <name> [mbid]", "bring in a missing artist — the id by hand if the name is not enough"),
            (":discography", "the artist's discography by album — shortcut ad"),
            (":album", "the track's album — shortcut tA"),
            (":connections", "every connection drawn with ac, by artist"),
            (":suggest [all]", "what the agent proposed and waits — asks about the orphans only when nothing waits"),
            (":suggest more", "ask about the next ten orphans — artists you like that nothing ties to the others"),
            (":suggest <artist> [again]", "the agent proposes around one artist — shortcut aS"),
            (":warm", "fetch the artist's discography now — the long tail"),
            (":wander [artist]", "propose far away, or that artist — shortcut fw"),
            (":size <n>", "branch size, 1 to 9"),
            (":comfort <n>", "comfort zone, 5 cocoon → 0 exploration"),
            (":catalog", "the fork's state in one line"),
            (":catalog diff|propose|update", "the three gestures — Cd, Cp, Cu"),
            (":catalog shell", "a terminal in the fork"),
            (":catalog fork <url>", "leave the local mode — rare, no key"),
            (":sync", "commit and push the learned now"),
            (":setup", "replay a step of the setup — catalog, identity, connection, library…"),
            (":library", "harvest the library again — steps 4, 5 and 7 of the setup"),
        ];
        let word = typed.split_whitespace().next().unwrap_or("");
        let mut lines: Vec<String> = COMMANDS
            .iter()
            .filter(|(command, _)| command[1..].starts_with(word))
            .map(|(command, what)| format!("   {command:<30} {what}"))
            .collect();
        if lines.is_empty() {
            lines.push(format!(" (no command starts with {word})"));
        }
        lines.push(String::new());
        lines.push(" enter runs · esc closes".into());
        self.overlay = Some((": — the commands".to_string(), lines));
    }

    /// The key helper follows what is typed (Joel, 07/09/2026): open, it
    /// goes down to the level typed and back up on ⌫. Closed, **a
    /// namespace typed opens its level on its own** — `t` shows `tl`,
    /// `ts`… without space (Joel, 23/09/2026); space is only needed for
    /// the entry level. A helper opened that way closes on ⌫, since the
    /// entry level was never asked for.
    fn follow_typing(&mut self, seq: &str) {
        let level = seq.chars().next();
        if self.help_open {
            if level.is_none() && self.help_auto {
                self.overlay = None;
                self.help_open = false;
            } else {
                self.help(level);
            }
        } else if let Some(namespace) = level.filter(|k| self.has_level(*k)) {
            // it takes the place of whatever block was shown, scrolled or not
            self.overlay_scroll = 0;
            self.help_open = true;
            self.help_auto = true;
            self.help(Some(namespace));
        }
    }

    /// The namespaces the helper has a level for — the ones `help` lists
    /// on their own, not through the entry table. `c` and `g` wait for a
    /// second key too, but they are not namespaces.
    fn has_level(&self, namespace: char) -> bool {
        let home = self.screen == Screen::Home;
        match namespace {
            'f' | 'e' => !home,
            't' | 'a' | 'C' => true,
            _ => false,
        }
    }

    /// Space, the leader: what can I type from here? With a namespace
    /// half-typed, only that namespace — which-key, in a terminal. **One
    /// table for both screens** (Joel, 23/09/2026), and each screen shows
    /// only the rows that mean something on it: a key of the other screen
    /// is left out, not marked — Joel saw the marks and preferred less.
    fn help(&mut self, namespace: Option<char>) {
        use Where::*;
        let home = self.screen == Screen::Home;
        let rows: &[(&str, &str, Where)] = match namespace {
            Some('f') if !home => &[
                ("f<n>", "branch n, at the end of the branch", Both),
                ("fn<n>", "branch n, after the track", Both),
                ("f!<n>", "branch n, after the track, the rest dropped", Both),
                ("fg<n>", "generate — the card of gap n, the branch stays on show", Both),
                ("fp", "peek — preview the branches", Both),
                ("fr", "reroll — three others, from the playlist", Both),
                ("fu", "undo — back to the previous branch", Both),
                ("fw", "wander — propose far away, or `fw <artist>`", Both),
            ],
            Some('e') if !home => &[
                ("e<n>", "n encores, at the end of the branch", Both),
                ("en<n>", "n encores, after the track", Both),
                ("e!<n>", "n encores, the rest dropped", Both),
            ],
            Some('t') => &[
                ("tl", "like — more often: I like this track", Both),
                ("ts", "skip — less often: not for me (and skips)", Both),
                ("tb", "ban — never again this one", Both),
                ("tm", "mark — set aside", Both),
                ("td", "door — make it a door (card, one commit)", Both),
                ("ta", "about — album, featuring, year, and why this track", Both),
                ("tg", "google — the track and its artist in the browser", Both),
                ("tA", "album — the track's album, in the discography or as Spotify has it", Both),
                ("ti", "insert — insert a track here, via search", Both),
                ("ad", "tops are fixed in the discography", Both),
            ],
            Some('C') => &[
                ("Cd", "diff — what this catalog has beyond the reference", Both),
                ("Cp", "propose — offer those cards to the reference, one pull request", Both),
                ("Cu", "update — bring the reference into the fork (a merge)", Both),
                (":catalog", "the state in one line", Both),
                (":catalog shell", "a terminal in the fork", Both),
                (":catalog fork <url>", "out of the local mode — rare, no key", Both),
            ],
            Some('a') => &[
                ("al", "like — this artist, more often", Both),
                ("as", "skip — this artist, less often", Both),
                ("ab", "ban — never again this artist", Both),
                ("ad", "discography — their discography, by album", Both),
                ("ag", "google — the artist in the browser", Both),
                ("ae", "edit — the card in $EDITOR, committed when it changed", Both),
                ("ac", "connect — yours: the ones drawn (enter undraws), then search to draw one", Both),
                ("aS", "suggest — Claude Code proposes artists of yours to tie to this one", Both),
            ],
            // the entry level: the keys, then the two lines, then the
            // legend (Joel, 23/09/2026)
            _ => &[
                ("1-9", "take a branch · at the home, start on an entry of the blocks", Both),
                ("\u{2191}\u{2193} gg G", "highlight — a row of the axis, an artist of the collection", Both),
                ("enter", "auto — draw among the branches · at the home, start on the highlighted line, else random", Both),
                ("f", "the branch — its keys open on f", Listening),
                ("e", "encore — its keys open on e", Listening),
                ("t", "the track — its keys open on t · at the home, what plays underneath", Both),
                ("a", "the artist — its keys open on a", Both),
                ("h l \u{2190} \u{2192}", "previous / next track", Both),
                ("J K", "move the highlighted line one step", Listening),
                ("p", "pause / play", Both),
                ("c<n>", "comfort zone, 5 cocoon → 0 exploration", Both),
                ("cc", "adjust comfort with the arrows", Both),
                ("x", "remove — the highlighted track out of the queue (not a ban) · at the home, the artist out of the liked", Both),
                ("s", "the order: familiarity → a-z → last played", Home),
                ("v", "the view: liked ⇄ all", Home),
                ("r", "back to listening · else resume the last journey", Home),
                ("C", "the catalog — its keys open on C", Both),
                ("q", "quit · while listening, back to the home", Both),
                ("/text", "filter a list — the collection, the discography", Both),
                (":", "the commands — their list opens on :", Both),
                ("♪♥↳·+~", "top · liked · door · tail · non-top · off-catalog", Both),
            ],
        };
        let title = match namespace {
            Some('f') if !home => "f — the branch",
            Some('e') if !home => "e — encore",
            Some('t') if !home => "t — the track",
            Some('t') => "t — what plays underneath",
            Some('a') => "a — the artist",
            Some('C') => "C — the catalog",
            _ => "the keys",
        };
        let here = if home { Home } else { Listening };
        // a block lays over the screen; it does not go down into the log,
        // whose bottom must never move
        let mut lines: Vec<String> = rows
            .iter()
            .filter(|(_, _, screen)| *screen == Both || *screen == here)
            .map(|(keys, what, _)| format!("   {keys:<10} {what}"))
            .collect();
        // it is a key helper: the key typed here performs the action
        lines.push(String::new());
        lines.push(match namespace {
            Some(_) if self.help_auto => " one key = the action · ⌫ or esc close · space for all the keys".into(),
            Some(_) => " one key = the action · ⌫ back · esc close".into(),
            None => " one key = the action · esc close".into(),
        });
        self.overlay = Some((title.to_string(), lines));
    }

    /// `p`, and the desktop's ⏯: hold or start again, whichever we are
    /// not doing.
    async fn play_pause(&mut self) {
        self.set_paused(!self.session.paused).await;
    }

    /// Hold, or start again — said outright rather than toggled. MPRIS
    /// has `Play` and `Pause` beside `PlayPause`, and they mean what they
    /// say: asking a playing player to play changes nothing (Joel,
    /// 2026-09-30).
    async fn set_paused(&mut self, paused: bool) {
        if self.session.paused == paused {
            return;
        }
        self.session.paused = paused;
        if paused {
            self.session.sound.pause();
            return;
        }
        // the track ended while we were holding: librespot has nothing
        // left to resume and would answer nothing at all, which left the
        // list stuck for good. Act on that end now (Joel, 2026-09-30).
        if let Some((finished, refused)) = self.session.over_while_paused.take() {
            self.on_track_over(finished, refused).await;
            return;
        }
        // nothing loaded but a queue waiting: the player is a fresh one,
        // opened after the session was lost, and `resume` has nothing to
        // resume. Start the head instead (Joel, 2026-09-29).
        if self.session.timeline.current.is_none() && !self.session.timeline.queue.is_empty() {
            self.resume_queue().await;
            return;
        }
        self.session.sound.resume();
    }

    /// Start the head of the queue when there is nothing on air — after a
    /// session was opened again, or any other time the player holds
    /// nothing while the walk still has somewhere to go.
    async fn resume_queue(&mut self) {
        if let Advance::Blocked(why) = self.advance().await {
            self.blocked(&why);
        }
    }

    /// Back up one branch: drop the last round and replay the artist we were
    /// on before it. Distinct from `u`, which undoes a *gesture* (0015).
    async fn fork_undo(&mut self) {
        if self.session.rounds.len() <= 1 {
            say!(self, "\n(already at the seed)");
            return;
        }
        self.session.rounds.pop();
        // the ledger says where we were before this branch; the list, once
        // the branch is out of it, says what was played
        let current = state_of(&self.session.rounds).1;
        self.session.timeline.queue.clear();
        let (_, _, _, _, played) = self.state();
        let stops = crate::engine::encore(
            &self.session.catalog,
            &current,
            &self.session.learned,
            &self.session.tail,
            self.session.comfort,
            &played,
            self.size,
            &mut self.session.rng,
        );
        self.start_segment(vec![current], stops, false).await;
    }
}

/// Where a track of the discography comes from, for the playlist's glyph.
/// The **like first** (0018), as everywhere else: `e` and `a` used to
/// queue a liked top under the top's ♪ (Joel, 2026-09-29). The modal's own
/// `card_top` is read rather than the card's list, since it knows the
/// exact string even when the discography spells the title otherwise.
fn mark_of(track: &crate::explore::Track) -> crate::engine::Source {
    if track.liked {
        crate::engine::Source::Liked
    } else if track.is_top() {
        crate::engine::Source::Top
    } else {
        crate::engine::Source::Tail
    }
}

/// The note of a drawn connection in the `ac` modal: which way it was
/// drawn, and how close — rewritten in place when ← → move it.
fn drawn_note(outgoing: bool, name: &str, proximity: u8) -> String {
    if outgoing {
        format!("yours → {name} — closeness {proximity}")
    } else {
        format!("yours ← {name} — closeness {proximity}, drawn from there")
    }
}

/// A connection `ac` is asking about: to draw, or already drawn and
/// reopened to set its closeness or undraw it (Joel, 23/09/2026). `from`
/// is the side that holds it in `learned/` — a connection drawn from the
/// other artist is edited there, whichever side `ac` was opened on.
struct LinkPending {
    from_slug: String,
    from_name: String,
    to_slug: String,
    to_name: String,
    /// The closeness on offer: `h`/`l` move it a notch, a digit jumps.
    proximity: u8,
    /// Already in `learned/`: ⏎ sets, `x` undraws, esc leaves it.
    drawn: bool,
}

impl LinkPending {
    /// What `ac` asks, in one line — the record left in the log. The scale
    /// itself is in the toast, which stays on screen until it is answered.
    fn question(&self) -> String {
        let LinkPending { from_name, to_name, proximity, .. } = self;
        if self.drawn {
            format!("→ {from_name} → {to_name} — closeness {proximity} · h l move · a digit jumps · ⏎ sets it · x undraws · esc leaves it")
        } else {
            format!("→ {from_name} → {to_name} — how close? {proximity} · h l move · a digit jumps · ⏎ draws it · esc draws nothing")
        }
    }

    /// The same question laid out: **the five closenesses, each with what
    /// it means and the link kinds that sit there** (Joel, 28/09/2026 —
    /// "1 farthest … 5 closest" said the ends and left the middle to
    /// guess). The kinds come from the **active catalog's** grid, so a
    /// fork that moved `similar` to 3 is read here as it is on disk
    /// (0010); a level no kind defaults to shows its words alone. `▸`
    /// marks the closeness on offer, which `h`/`l` and the digits move.
    fn scale(&self, proximities: &HashMap<String, u8>) -> String {
        let mut lines = vec![
            if self.drawn {
                format!("→ {} → {} — closeness {}", self.from_name, self.to_name, self.proximity)
            } else {
                format!("→ {} → {} — how close?", self.from_name, self.to_name)
            },
            String::new(),
        ];
        for (level, meaning) in CLOSENESS {
            let mut kinds: Vec<&str> = proximities
                .iter()
                .filter(|(_, at)| **at == level)
                .map(|(kind, _)| kind.as_str())
                .collect();
            kinds.sort_unstable();
            let kinds =
                if kinds.is_empty() { String::new() } else { format!(" ({})", kinds.join(", ")) };
            let here = if level == self.proximity { "▸" } else { " " };
            lines.push(format!("{here} {level}  {meaning}{kinds}"));
        }
        lines.push(String::new());
        lines.push("h l move · a digit jumps".to_string());
        lines.push(
            if self.drawn {
                "⏎ sets it · x undraws · esc leaves it"
            } else {
                "⏎ draws it · esc draws nothing"
            }
            .to_string(),
        );
        lines.join("\n")
    }
}

/// Where a row of the key helper means something: one table for both
/// screens, each showing only its own rows (Joel, 23/09/2026).
#[derive(Clone, Copy, PartialEq)]
enum Where {
    Both,
    Listening,
    Home,
}

#[cfg(test)]
mod proposal_tests {
    use super::{
        abridged_body, next_attempt, LinkPending, RECONNECT_FIRST_WAIT, RECONNECT_MAX_WAIT,
    };
    use std::collections::HashMap;
    use std::time::{Duration, Instant};

    /// The rhythm of a session being opened again (2026-09-29): at once on
    /// the first loss, one attempt at a time, the wait doubling up to a
    /// minute so a dead access point is not asked once a second.
    #[test]
    fn a_lost_session_is_retried_on_a_widening_wait() {
        let now = Instant::now();
        // the first loss: try at once, and wait five seconds if it fails
        assert_eq!(next_attempt(None, now), Some(RECONNECT_FIRST_WAIT));
        // an attempt is out (a zero wait): nothing else is launched
        assert_eq!(next_attempt(Some((now, Duration::ZERO)), now), None);
        // it failed, the wait is on: hold until it runs out…
        let failed = Some((now, RECONNECT_FIRST_WAIT));
        assert_eq!(next_attempt(failed, now + Duration::from_secs(1)), None);
        // …then try again, and wait twice as long next time
        assert_eq!(
            next_attempt(failed, now + RECONNECT_FIRST_WAIT),
            Some(RECONNECT_FIRST_WAIT * 2)
        );
        // the wait has a ceiling
        assert_eq!(
            next_attempt(Some((now, RECONNECT_MAX_WAIT)), now + RECONNECT_MAX_WAIT),
            Some(RECONNECT_MAX_WAIT)
        );
    }

    /// `ac` lays the whole scale out (28/09/2026): the five closenesses,
    /// each with what it means and the kinds the **active catalog** puts
    /// there. The one on offer is marked, and a level no kind defaults to
    /// stands on its words alone.
    #[test]
    fn the_closeness_question_lists_the_five_and_their_kinds() {
        let proximities: HashMap<String, u8> = [("member", 5u8), ("similar", 4), ("collab", 4), ("influence", 2)]
            .into_iter()
            .map(|(kind, at)| (kind.to_string(), at))
            .collect();
        let pending = LinkPending {
            from_slug: "the-cure".into(),
            from_name: "The Cure".into(),
            to_slug: "siouxsie".into(),
            to_name: "Siouxsie".into(),
            proximity: 4,
            drawn: false,
        };
        let text = pending.scale(&proximities);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines[0], "→ The Cure → Siouxsie — how close?", "{text}");
        // the kinds come from the grid, sorted, and only where there are any
        assert!(lines.contains(&"  1  a distant echo"), "{text}");
        assert!(lines.contains(&"  2  an influence, far back (influence)"), "{text}");
        assert!(lines.contains(&"  3  a family or a scene"), "{text}");
        assert!(lines.contains(&"▸ 4  they go together (collab, similar)"), "{text}");
        assert!(lines.contains(&"  5  almost the same universe (member)"), "{text}");
        assert_eq!(lines[lines.len() - 2], "h l move · a digit jumps", "{text}");
        assert!(text.ends_with("⏎ draws it · esc draws nothing"), "{text}");
        // the rows have to fit the toast, 44 characters wide inside, or
        // the table folds and stops being one
        for line in &lines {
            assert!(line.chars().count() <= 44, "too wide: {line}");
        }
    }

    /// The confirmation shows two new cards and counts the rest; the
    /// edited cards stay whole.
    #[test]
    fn the_confirmation_abridges_the_new_cards_only() {
        let body = "## New cards (4) — pipeline output, nothing to read\n\n- a · generated\n- b · generated\n- c · generated\n- d · generated\n\n## Edited cards (2) — please read\n\n- x +1 −0 · tops\n  source: listening\n- y +2 −1 · member\n\nForkstify: proposal 0.1.0\n";
        let lines = abridged_body(body);
        let text = lines.join("\n");
        assert!(text.contains("- a · generated\n- b · generated\n… 2 more, one line each"), "{text}");
        assert!(!text.contains("- c"), "{text}");
        assert!(text.contains("- x +1 −0 · tops\n  source: listening\n- y +2 −1 · member"), "{text}");
        assert!(text.ends_with("Forkstify: proposal 0.1.0"), "{text}");
    }
}

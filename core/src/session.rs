//! A listening session: everything a journey needs that is not a screen
//! (0033, slice 1) — the catalog it reads and edits, the learned layer, the
//! harvested discographies, the Spotify reader, the sound, the timeline, the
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
use crate::spotify::{Reader, Resolved};
use crate::notice::{Notice, Short, Skip};
use crate::reason::Reason;
use librespot_core::SpotifyUri;
use librespot_playback::player::{PlayerEvent, PlayerEventChannel};
use rand::distributions::{Distribution, WeightedIndex};
use crate::timeline::Timeline;
use rand::rngs::ThreadRng;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;

/// Past this point of the track, "previous" restarts it instead of going
/// back — three seconds, as players have learned to do.
pub const RESTART_AFTER_MS: u32 = 3_000;

/// How many branches may auto-advance in a row with nothing reaching the
/// speakers before the music stops and asks for a hand (Joel, 11/09/2026).
pub const MAX_DRY_ADVANCES: u32 = 4;

/// How many **tracks** may end in a row with nothing having come out before
/// the music stops and says so. The branch guard above counts branches, so
/// a single branch could still march twenty-eight tracks past in silence —
/// which is what a lost Spotify session looks like from inside (Joel,
/// 2026-09-25). Three: one unplayable track among playable ones is an
/// accident, three in a row is a wall.
pub const MAX_DRY_TRACKS: u32 = 3;

/// How long to wait before opening the session again after a first
/// failure, and the ceiling the wait doubles up to: an access point that
/// is not coming back must not be asked once a second.
pub const RECONNECT_FIRST_WAIT: std::time::Duration = std::time::Duration::from_secs(5);

pub const RECONNECT_MAX_WAIT: std::time::Duration = std::time::Duration::from_secs(60);

/// How long one attempt is given. Without it a connection that never
/// answers would leave the retry marked "a job is out" for good, and the
/// session would never be tried again.
pub const RECONNECT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(20);

/// `fw` — how many far directions it proposes at once. Three, like the
/// branches it replaces in the column: the numbers stay the numbers.
pub const WANDER_BRANCHES: usize = 3;

/// What came of trying to load one stop.
pub enum Load {
    Playing,
    /// Spotify has no such track: skip it, the walk goes on.
    Missing,
    /// The lookup never went through. The stop comes back untouched so the
    /// caller can put it away instead of losing it.
    Failed(crate::engine::Stop, String),
}

/// What came of trying to move forward.
pub enum Advance {
    Playing,
    /// Nothing left ahead — time to take a branch.
    Exhausted,
    /// An outage, not an end: the walk holds where it is.
    Blocked(String),
}

/// Whether to open the session again **now**, and with what wait if this
/// attempt fails in turn. `None` means hold: either an attempt is already
/// out — a zero wait marks it — or the backoff has not run out. Pure, so
/// the rhythm can be read without a Spotify session in the room.
pub fn next_attempt(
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

/// A journey framed by a patch (0073): the patch, by slug and name, its
/// artists that have a card here, and — when it is not applied — its
/// text, laid over the catalog in memory for the journey.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Frame {
    pub slug: String,
    pub name: String,
    pub artists: Vec<String>,
    #[serde(default)]
    pub text: Option<String>,
    /// Where it was looked at from, when it is no official one.
    #[serde(default)]
    pub address: Option<String>,
}

/// An album of a journey by album (0063): its tracks, how many played to
/// their end, and whether it was counted listened to whole.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AlbumHeard {
    pub slug: String,
    pub title: String,
    pub tracks: Vec<String>,
    #[serde(default)]
    pub played: usize,
    #[serde(default)]
    pub counted: bool,
}

impl AlbumHeard {
    /// One of its tracks played to its end: true the once it crosses
    /// `share` of the album, when it is counted listened to whole.
    pub fn track_played(&mut self, share: f32) -> bool {
        self.played += 1;
        let needed = (share * self.tracks.len() as f32).ceil().max(1.0);
        if !self.counted && self.played as f32 >= needed {
            self.counted = true;
            return true;
        }
        false
    }
}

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

/// When a chosen branch or an encore should start.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum When {
    /// Once the current branch has played out (the default).
    EndOfBranch,
    /// Right after the current track, keeping what was queued.
    Now,
    /// Right after the current track, dropping what was queued.
    NowForce,
}

/// What was meant for the artist **once it has a card**. Generation takes
/// a few seconds; the intent is kept with it, or the gesture would get
/// lost on the way.
pub enum After {
    /// The search: start from the artist, with this track as the opening
    /// if there was one.
    Play { title: Option<String>, uri: Option<String> },
    /// A gap branch: taken like the others, where the key asked for it.
    /// `proximity` is the link's, the branch's weight.
    Branch { when: When, reason: Reason, proximity: u8 },
    /// `fg<n>` — the card of a gap, and nothing queued: the gap turns into
    /// a branch on show, walked like the others, and the gaps are refreshed
    /// around the fresh card (Joel, 19–20/09/2026).
    Gap { reason: Reason, proximity: u8 },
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
    /// An artist of the library the backlog found behind (0094, 4):
    /// nobody waits on it — the card joins the catalog without a word.
    Behind,
}

/// What a background task hands back to the session.
/// What a background job brings back.
pub enum Job {
    Resolved { title: String, artist: String, result: Resolved },
    /// `tA` outside the discography: the Spotify album of a recording.
    Album { stop: crate::engine::Stop, uri: String, result: Result<crate::spotify::Album, String> },
    Searched { query: String, result: Result<Vec<crate::spotify::SearchHit>, String> },
    /// `quiet`: fetched behind for a proposed branch, nobody asked —
    /// nothing to say, whatever comes back.
    /// The tail, complete or not, and whether Spotify plays none of it.
    Harvested { slug: String, result: Result<(Vec<crate::discography::TailTrack>, Vec<crate::discography::TailTrack>), String>, quiet: bool },
    Generated { slug: String, after: After, result: Result<crate::generate::Draft, String> },
    /// One item of the backlog fetched behind (0094, 4), or why not.
    Backfilled { item: crate::backlog::Item, result: Result<crate::backlog::Backfill, String> },
    /// A record asked for by its MusicBrainz page (0101), and the
    /// discography fetched with it when the card had no file.
    Recorded { slug: String, result: Result<crate::record::Found, String> },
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
    /// A selection proposed (0056), and its pull request when `gh` opened one.
    ProposedSelection(Result<crate::fork::Proposal, String>, Option<Result<String, String>>),
    Updated(Result<crate::fork::Update, String>),
    PullRequest(Result<String, String>),
    /// Albums and covers of tracks by their address (`fetch_art`).
    Art(Result<Vec<(String, crate::spotify::Art)>, String>),
    /// What the agent answered about one artist, asked from the app.
    Suggested { slug: String, ask: crate::suggest::Ask, result: Result<Vec<crate::suggest::Proposal>, String> },
    /// A card's missing Spotify id, looked up from its tops.
    SpotifyFound { slug: String, result: Result<Option<String>, String> },
    /// Spotify's top tracks of a card born raw (0085), by their titles.
    SpotifyTops { slug: String, id: String, result: Result<Vec<String>, String> },
    /// A card drafted for a preview, not written.
    Previewed { slug: String, result: Result<crate::generate::Draft, String> },
    /// The reference fetched, or not (`Command::FetchReference`).
    ReferenceFetched(Result<(), String>),
    /// A patch fetched from its address (0067) — to look inside, or, with
    /// `take`, to move the applied one of that slug to it.
    PatchFetched { address: String, take: Option<String>, result: Result<String, String> },
}

/// The needle: a position sampled at an instant, a duration, and whether
/// time is running. librespot only speaks at starts, pauses and seeks; the
/// seconds in between are ours to count.
/// A track as `want_art` takes it: slug, title, artist, address.
pub(crate) type Track = (String, String, String, Option<String>);

pub struct Progress {
    pub position_ms: u32,
    pub duration_ms: u32,
    pub sampled: std::time::Instant,
    pub running: bool,
}

impl Progress {
    pub fn now(&self) -> (u32, u32) {
        let elapsed = if self.running { self.sampled.elapsed().as_millis() as u32 } else { 0 };
        let position = self.position_ms.saturating_add(elapsed);
        let position = if self.duration_ms > 0 { position.min(self.duration_ms) } else { position };
        (position, self.duration_ms)
    }
}

/// What a background job leaves for the interface to show, once the
/// session has done its part — a modal to open, a list to refresh, a
/// question to put (0033: the session answers, the interface shows).
pub enum Answer {
    /// `tA` outside the discography: the Spotify album of a recording.
    Album { stop: crate::engine::Stop, uri: String, tracks: Vec<crate::discography::TailTrack> },
    /// Spotify's answer to a search, for this query.
    Searched { query: String, found: Result<Vec<crate::search::Found>, String> },
    /// An artist's discography moved: a modal open on it shows it again —
    /// still loading while the match is incomplete.
    Discography { slug: String, loading: bool },
    /// An artist's discography could not be harvested, or holds nothing.
    DiscographyStopped { slug: String, why: Option<String> },
    /// The card is there; what was meant for it is the interface's: play
    /// it, open its discography, offer it as a seed, or only show it.
    CardReady { slug: String, name: String, after: After },
    /// `Cd`: what the catalog holds beyond the reference.
    Diffed(crate::fork::Diff),
    /// `Cp`: the proposal pushed, its pull request to confirm.
    Proposed(crate::fork::Proposal),
    /// `Cu` stopped on conflicting cards.
    Conflicts(Vec<(String, String)>),
    /// Covers arrived: the card on show, if any, asks again for its tops'.
    Covers { slug: String },
    /// The agent answered about this artist — or failed, said in a notice:
    /// its card, if on show, asks again.
    Suggested { slug: String },
    /// A preview's draft is there, or failed: the page on it asks again.
    Previewed { slug: String },
    /// The reference was fetched: "changed by me" asks again.
    ReferenceFetched,
    /// A patch at this address arrived, or failed: the page on it asks
    /// again (`Question::PatchAt`).
    PatchFetched { address: String },
    /// The applied patches changed behind: the patches page asks again.
    Patches,
}

/// What the sync last said: through or not, its word, when (seconds
/// since the epoch).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct SyncSeen {
    pub ok: bool,
    pub word: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub at: u64,
}

pub struct Session {
    /// **The session owns its catalog** since 09/09/2026: a generated card
    /// must exist for the engine at once, not at the next launch
    /// (`docs/design/on-the-fly-generation.md`).
    pub(crate) catalog: Catalog,
    /// Where the cards live: an edit modifies and commits them (0013).
    pub(crate) catalog_dir: PathBuf,
    pub(crate) learned: Learned,
    /// The long tail, harvested on demand (0012 §1, fourth source).
    pub(crate) tail: Tail,
    pub(crate) sound: Sound,
    /// What forkstify reads from Spotify, through the session (0048),
    /// shared with the background tasks: a lock serializes the searches.
    pub(crate) reader: Arc<Mutex<Reader>>,
    pub(crate) rng: ThreadRng,
    pub(crate) rounds: Vec<Round>,
    pub(crate) timeline: Timeline,
    /// Which librespot play request is the current track's, to filter
    /// stale events.
    pub(crate) requests: crate::sound::Requests,
    pub(crate) paused: bool,
    /// The comfort dial (0001).
    pub(crate) comfort: Comfort,
    /// What Spotify's reading last answered. A file on disk cannot say it.
    pub(crate) web_ok: bool,
    /// The current track ended **while paused**, and the end was not acted
    /// on — a paused player has no business moving on (Joel, 2026-09-23).
    /// What it was: `(finished, refused)`.
    pub(crate) over_while_paused: Option<(bool, bool)>,
    /// A reconnection to librespot being backed off: when the last attempt
    /// was, and how long to wait before the next. `None` while the session
    /// holds (Joel, 2026-09-29).
    pub(crate) sound_retry: Option<(std::time::Instant, std::time::Duration)>,
    /// The wait to apply if the attempt now out comes back a failure.
    pub(crate) sound_next_wait: std::time::Duration,
    /// A `fw` stands: `Some(None)` a bare wander, `Some(Some(slug))` one
    /// aimed at an artist (Joel, 28/09/2026).
    pub(crate) wandering: Option<Option<String>>,
    /// The branches on offer at the next fork.
    pub(crate) branches: Vec<Branch>,
    /// Links towards artists with no card yet — the gaps (0016).
    pub(crate) missing: Vec<Missing>,
    /// Cards being generated, by slug.
    pub(crate) generating: HashSet<String>,
    /// The current track is being resolved: it is the current one, nothing
    /// sounds yet.
    pub(crate) loading: bool,
    /// Spotify discographies being harvested right now, so a second `ad`
    /// or `e<n>` does not launch the same job twice.
    pub(crate) harvesting: HashMap<String, bool>,
    /// The cards whose `discography/` file is being harvested from
    /// MusicBrainz, so a second `ad` does not ask again.
    pub(crate) releasing: HashSet<String>,
    /// Those among them asked behind the listener's back (a branch shown,
    /// the warm-up): they end in silence, whatever came of them.
    releasing_quiet: HashSet<String>,
    /// When an artist's discography last came to nothing: the page told so
    /// reads its card again, which must not ask again at once — it did, a
    /// notice a round, for as long as the hub was silent (Joel, 2026-12-28,
    /// DVA's card).
    pub(crate) stopped: HashMap<String, std::time::Instant>,
    /// Albums and covers by track address, from Spotify when the tail has
    /// none for a row (`fetch_art`) — this machine's cache.
    pub(crate) art: HashMap<String, crate::spotify::Art>,
    /// The addresses asked for once this launch: a failure is not asked
    /// again every second.
    pub(crate) art_asked: HashSet<String>,
    /// The addresses learnt from the resolution cache, by (title, artist):
    /// read without the lock, which a search in flight holds.
    pub(crate) known: HashMap<(String, String), String>,
    /// The rows resolved only for their cover, launched once.
    pub(crate) resolving: HashSet<(String, String)>,
    /// What the agent proposed and the listener has not settled — local
    /// state, also the cache (`suggest::Store`); both interfaces file in it.
    pub(crate) suggestions: crate::suggest::Store,
    /// The artists the agent is being asked about from the app's card.
    pub(crate) suggesting: HashSet<String>,
    /// The cards drafted to be looked at before being kept (Joel,
    /// 2026-12-04): nothing written until "keep this card" — then exactly
    /// this draft, with no second round of calls. For the session only.
    pub(crate) previews: HashMap<String, Result<crate::generate::Draft, String>>,
    pub(crate) previewing: HashSet<String>,
    /// The patches fetched from an address (0067), to look inside before
    /// applying — by address, for the session only.
    pub(crate) patches_fetched: HashMap<String, Result<String, String>>,
    pub(crate) patches_fetching: HashSet<String>,
    /// The cards without a Spotify id being looked up, and those already
    /// looked up this session — found or not, once is enough.
    pub(crate) seeking_spotify: HashSet<String>,
    sought_spotify: HashSet<String>,
    /// Where background tasks hand their answers back; the loop that owns
    /// the session reads the other end.
    pub(crate) jobs_tx: tokio::sync::mpsc::UnboundedSender<Job>,
    /// What the session has said since the interface last listened
    /// (0033 §4): structured, worded by the interface.
    pub(crate) notices: std::cell::RefCell<Vec<Notice>>,
    /// The command that takes back the last gesture, when there is an
    /// exact one — what an interface offers as "undo" beside its notice.
    undo: std::cell::RefCell<Option<crate::frontier::Command>>,
    /// The sync's last word, and when it last went through (0058's
    /// profile page): read from the notices the host tells.
    synced: std::cell::RefCell<(Option<SyncSeen>, Option<u64>)>,
    /// A catalog gesture (`C`) is under way: one at a time.
    pub(crate) catalog_busy: bool,
    /// How many tracks a branch holds (`:size`).
    pub(crate) size: usize,
    /// Where the needle is in the current track, as librespot last said it
    /// — extrapolated by the clock while it plays (mockup 2b).
    pub(crate) progress: Option<Progress>,
    /// The draw behind the app's five doors (0061): held so the doors stay
    /// put while the home is up, changed by "other doors".
    pub(crate) doors_draw: u64,
    /// A journey by album (0063): the rhythm it keeps to its end, and the
    /// albums it queued, in order.
    pub(crate) by_album: bool,
    pub(crate) albums: Vec<AlbumHeard>,
    /// A journey framed by a patch (0073).
    pub(crate) frame: Option<Frame>,
    /// Branches auto-chosen in a row without a single track reaching the
    /// speakers. A track that is region-locked ends the instant it starts,
    /// so a run of unplayable tracks would cycle branches forever without a
    /// sound (Joel, 11/09/2026). Reset the moment anything actually plays.
    pub(crate) dry_advances: u32,
    /// Tracks ended in a row with nothing played. Independent of
    /// `sound.alive()`, which librespot leaves false-negative when the
    /// connections to the access point drop quietly: the count is what the
    /// ear would notice, so it does not need the session to own up.
    pub(crate) dry_tracks: u32,
    /// The track looped on (0036): it starts again each time it plays
    /// through. Held as the track itself, so it lapses the moment another
    /// one plays — `Next`, a jump, a branch taken now.
    pub(crate) repeat: Option<crate::engine::Stop>,
    /// The background warm-up (Joel, 2026-10-21): which artist it is
    /// matching, when it may take the next one, and the last time the
    /// player itself asked Spotify — the warm-up stays out of its way.
    pub(crate) warming: Option<String>,
    pub(crate) warm_next: std::time::Instant,
    /// The backlog (0094): whether an item is being fetched, and when to
    /// look at it next.
    pub(crate) backfilling: bool,
    pub(crate) backfill_next: std::time::Instant,
    /// The artists named by hand this session (0097, 2): their outcome is
    /// told, where the backlog's own finds join without a word.
    pub(crate) identifying: HashSet<String>,
    pub(crate) spotify_used: std::cell::Cell<std::time::Instant>,
    /// The free search's last query, by number: a search behind stops
    /// when another was typed since.
    searching: Arc<std::sync::atomic::AtomicU64>,
    /// Spotify's tops of the cards born raw (0085), kept on this machine;
    /// the artists asked for them this run, and the one being read.
    spotify_tops: crate::spotify_tops::SpotifyTops,
    tops_asked: HashSet<String>,
    reading_tops: Option<String>,
}

/// 0053 §7, once on each machine: what the map counted as known on
/// 2026-12-07 is written added. A marker in the profile's state directory
/// says it was done.
fn migrate_added(learned: &mut Learned) {
    let marker = crate::config::state_dir().join("migrated-0053");
    if marker.exists() {
        return;
    }
    learned.migrate_added();
    let _ = std::fs::create_dir_all(crate::config::state_dir());
    let _ = std::fs::write(&marker, crate::learned::today_iso());
}

/// 0055 §7, once on each machine: the links written into my cards beyond
/// the reference's move into my layer — a link of mine, or one of the
/// reference's marked removed — and those cards go back to the
/// reference's links, in one commit. The connections of before are read
/// as links already (`learned::parse`). True when a card moved.
fn migrate_links(dir: &std::path::Path, learned: &mut Learned, catalog: &Catalog) -> bool {
    let marker = crate::config::state_dir().join("migrated-0055");
    if marker.exists() {
        return false;
    }
    // no reference to compare with yet (a fork never fetched): next time
    if crate::fork::reference_card(dir, "-").is_err() && !crate::sync::is_local(dir) {
        return false;
    }
    let mut paths = Vec::new();
    let mut slugs: Vec<String> = crate::fork::changed_cards(dir).into_iter().filter(|(_, added)| !added).map(|(s, _)| s).collect();
    slugs.sort();
    for slug in slugs {
        let Ok(Some(reference)) = crate::fork::reference_card(dir, &slug) else { continue };
        let path = crate::edit::card_path(dir, &slug);
        let Ok(mine) = std::fs::read_to_string(&path) else { continue };
        let links = |text: &str| -> Vec<crate::catalog::Link> {
            toml::from_str::<crate::catalog::Card>(text).map(|c| c.links).unwrap_or_default()
        };
        let (ours, theirs) = (links(&mine), links(&reference));
        let same = |a: &crate::catalog::Link, b: &crate::catalog::Link| a.kind == b.kind && a.proximity == b.proximity && a.note == b.note;
        let mut moved = false;
        for link in &ours {
            if theirs.iter().any(|t| t.to == link.to && same(t, link)) {
                continue;
            }
            let how = (link.kind != crate::catalog::AUDIENCE).then(|| link.kind.clone());
            let why = link.note.iter().cloned().collect();
            learned.carry_link(&slug, &link.to, crate::learned::MyLink { strength: catalog.proximity(link), how, why, removed: false, added_on: None });
            moved = true;
        }
        for link in theirs.iter().filter(|t| !ours.iter().any(|o| o.to == t.to)) {
            learned.carry_link(&slug, &link.to, crate::learned::MyLink { removed: true, ..Default::default() });
            moved = true;
        }
        if moved {
            let restored = crate::edit::links_as_reference(&mine, &reference);
            if std::fs::write(&path, restored).is_ok() {
                paths.push(path);
            }
        }
    }
    let _ = std::fs::create_dir_all(crate::config::state_dir());
    let _ = std::fs::write(&marker, crate::learned::today_iso());
    let Some(first) = paths.first().cloned() else { return false };
    let edit = crate::edit::Edit {
        summary: format!("Links moved to the learned layer ({} card(s), 0055)", paths.len()),
        body: Some("My links are mine and never proposed: the cards go back to the reference's links.".to_string()),
        path: first,
        also: paths[1..].to_vec(),
        removed: Vec::new(),
        kind: "edit",
    };
    let _ = crate::edit::commit(dir, &edit);
    true
}

/// 0057, once: the tops I had changed in the cards move into the learned
/// layer, and the cards get the reference's tops back, in one commit.
fn migrate_tops(dir: &std::path::Path, learned: &mut Learned) -> bool {
    let marker = crate::config::state_dir().join("migrated-0057");
    if marker.exists() {
        return false;
    }
    if crate::fork::reference_card(dir, "-").is_err() && !crate::sync::is_local(dir) {
        return false;
    }
    let tops = |text: &str| toml::from_str::<crate::catalog::Card>(text).map(|c| c.tops).unwrap_or_default();
    let mut paths = Vec::new();
    let mut slugs: Vec<String> = crate::fork::changed_cards(dir).into_iter().filter(|(_, added)| !added).map(|(s, _)| s).collect();
    slugs.sort();
    for slug in slugs {
        let Ok(Some(reference)) = crate::fork::reference_card(dir, &slug) else { continue };
        let path = crate::edit::card_path(dir, &slug);
        let Ok(mine) = std::fs::read_to_string(&path) else { continue };
        let (ours, theirs) = (tops(&mine), tops(&reference));
        if ours == theirs {
            continue;
        }
        for title in ours.iter().filter(|t| !theirs.contains(t)) {
            learned.set_top(&slug, title, Some(true));
        }
        for title in theirs.iter().filter(|t| !ours.contains(t)) {
            learned.set_top(&slug, title, Some(false));
        }
        if std::fs::write(&path, crate::edit::array_as_reference(&mine, &reference, "tops")).is_ok() {
            paths.push(path);
        }
    }
    let _ = std::fs::create_dir_all(crate::config::state_dir());
    let _ = std::fs::write(&marker, crate::learned::today_iso());
    let Some(first) = paths.first().cloned() else { return false };
    let edit = crate::edit::Edit {
        summary: format!("Top tracks moved to the learned layer ({} card(s), 0057)", paths.len()),
        body: Some("My top tracks are mine and never proposed: the cards go back to the reference's tops.".to_string()),
        path: first,
        also: paths[1..].to_vec(),
        removed: Vec::new(),
        kind: "edit",
    };
    let _ = crate::edit::commit(dir, &edit);
    true
}

impl Session {
    // --- reading the session (0032, level 1): what the interfaces show;
    // changing it goes through commands ---

    pub fn catalog(&self) -> &Catalog {
        &self.catalog
    }
    pub fn catalog_dir(&self) -> &std::path::Path {
        &self.catalog_dir
    }
    pub fn learned(&self) -> &Learned {
        &self.learned
    }
    /// What the agent proposed, waiting — the terminal's `:suggest` screen
    /// files and settles in the same list as the app.
    pub fn suggestions(&self) -> &crate::suggest::Store {
        &self.suggestions
    }
    pub fn suggestions_mut(&mut self) -> &mut crate::suggest::Store {
        &mut self.suggestions
    }
    pub fn tail(&self) -> &Tail {
        &self.tail
    }
    pub fn timeline(&self) -> &Timeline {
        &self.timeline
    }
    pub fn rounds(&self) -> &[Round] {
        &self.rounds
    }
    pub fn branches(&self) -> &[Branch] {
        &self.branches
    }
    pub fn missing(&self) -> &[Missing] {
        &self.missing
    }
    pub fn comfort(&self) -> Comfort {
        self.comfort
    }
    pub fn size(&self) -> usize {
        self.size
    }
    pub fn paused(&self) -> bool {
        self.paused
    }
    pub fn loading(&self) -> bool {
        self.loading
    }
    pub fn progress(&self) -> Option<&Progress> {
        self.progress.as_ref()
    }
    pub fn web_ok(&self) -> bool {
        self.web_ok
    }
    /// Is librespot's session still usable?
    pub fn sound_alive(&self) -> bool {
        self.sound.alive()
    }
    /// What the session said since it was last asked — taken.
    pub fn take_notices(&self) -> Vec<Notice> {
        self.notices.borrow_mut().drain(..).collect()
    }

    /// The way back from the gesture just made, if it has an exact one —
    /// taken once, with the notices it goes with.
    pub fn take_undo(&self) -> Option<crate::frontier::Command> {
        self.undo.borrow_mut().take()
    }

    fn offer_undo(&self, command: crate::frontier::Command) {
        *self.undo.borrow_mut() = Some(command);
    }

    /// A session on a catalog, its learned layer and its tail, with the
    /// sound opened and the reader ready, at this comfort. Background jobs answer
    /// on `jobs_tx`, whose other end the owner reads.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        catalog: Catalog,
        catalog_dir: PathBuf,
        learned: Learned,
        tail: Tail,
        sound: Sound,
        reader: Reader,
        comfort: Comfort,
        jobs_tx: tokio::sync::mpsc::UnboundedSender<Job>,
    ) -> Session {
        let mut learned = learned;
        migrate_added(&mut learned);
        let mut catalog = catalog;
        if migrate_links(&catalog_dir, &mut learned, &catalog) | migrate_tops(&catalog_dir, &mut learned) {
            // the cards moved on disk: read again, my links laid over
            if let Ok(mut again) = Catalog::load(&catalog_dir) {
                learned.weave_into(&mut again);
                catalog = again;
            }
        }
        let mut session = Session {
            catalog,
            catalog_dir,
            learned,
            tail,
            sound,
            reader: Arc::new(Mutex::new(reader)),
            rng: rand::thread_rng(),
            rounds: Vec::new(),
            timeline: Timeline::default(),
            requests: Default::default(),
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
            releasing_quiet: HashSet::new(),
            stopped: HashMap::new(),
            art: crate::spotify::load_art(),
            art_asked: HashSet::new(),
            known: HashMap::new(),
            resolving: HashSet::new(),
            suggestions: crate::suggest::Store::load(),
            suggesting: HashSet::new(),
            previews: HashMap::new(),
            previewing: HashSet::new(),
            patches_fetched: HashMap::new(),
            patches_fetching: HashSet::new(),
            seeking_spotify: HashSet::new(),
            sought_spotify: HashSet::new(),
            jobs_tx,
            notices: std::cell::RefCell::new(Vec::new()),
            undo: std::cell::RefCell::new(None),
            synced: std::cell::RefCell::new((None, None)),
            catalog_busy: false,
            size: 3,
            progress: None,
            doors_draw: rand::random(),
            by_album: false,
            frame: None,
            albums: Vec::new(),
            dry_advances: 0,
            dry_tracks: 0,
            repeat: None,
            warming: None,
            warm_next: std::time::Instant::now() + std::time::Duration::from_secs(60),
            backfilling: false,
            identifying: HashSet::new(),
            backfill_next: std::time::Instant::now() + std::time::Duration::from_secs(20),
            spotify_used: std::cell::Cell::new(std::time::Instant::now()),
            searching: Arc::new(std::sync::atomic::AtomicU64::new(0)),
            spotify_tops: crate::spotify_tops::SpotifyTops::load(),
            tops_asked: HashSet::new(),
            reading_tops: None,
        };
        let raw: Vec<String> = session.raw_cards();
        for slug in raw {
            session.lay_spotify_tops(&slug);
        }
        session.refresh_horizon();
        // the names index, loaded and refreshed behind (0088) — never in
        // the tests, which would reach GitHub
        if !cfg!(test) {
            crate::names::start();
        }
        session
    }


    /// The Spotify id of the artist behind a stop, when its card carries
    /// one: what the resolution holds the search's hits to (23/09/2026).
    pub fn artist_id_of(&self, slug: &str) -> Option<String> {
        self.catalog.cards.get(slug).and_then(|card| card.spotify.clone())
    }

    /// Carry over to the shown gaps what the session is generating, so the
    /// column says it instead of staying mute.
    pub fn mark_pending(&mut self) {
        for missing in &mut self.missing {
            missing.pending = self.generating.contains(&missing.slug);
        }
    }

    /// Bring a fresh card into the session: the disk, the commit — it is an
    /// edit (0013) — then the catalog **in memory**, without which it would
    /// only exist at the next launch. Over a card that exists, this is a
    /// regeneration: the file is rewritten, the commit says who it was, and
    /// when the artist behind the slug changed, what was learned about the
    /// old one goes in the same commit (Joel, 23/09/2026). Returns whether
    /// it did.
    pub fn adopt(&mut self, draft: crate::generate::Draft, vector: Option<Vec<f32>>) -> Result<bool, String> {
        let card = crate::catalog::Card::read(&draft.toml)
            .map_err(|e| format!("the composed card does not read back ({e})"))?;
        // the text the vector came from, fingerprinted into the index so a
        // later regeneration knows this line is current (2026-09-21)
        let text = crate::embed::text_of(&draft.slug, &card, &self.catalog.cards);
        let (mut edit, identity_changed) = match self.catalog.cards.get(&draft.slug) {
            Some(old) => crate::edit::regenerate_card(
                &self.catalog_dir,
                &draft.slug,
                &draft.name,
                &draft.toml,
                draft.tops,
                draft.links,
                &old.name,
            )?,
            None => (
                crate::edit::create_card(
                    &self.catalog_dir,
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
        crate::edit::confirm_audience(&self.catalog_dir, &mut edit, &draft.slug, &card.tags, &mut self.catalog.cards)?;
        let mut learned_dropped = false;
        if identity_changed {
            if let Some(path) = self.learned.forget(&draft.slug) {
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
        let discography = crate::releases::path_of(&self.catalog_dir, &draft.slug);
        // the same artist found again keeps the albums its file holds,
        // pasted by hand or not (0059 §4)
        let kept = (!identity_changed).then(|| crate::releases::read(&self.catalog_dir, &draft.slug)).flatten();
        match &draft.discography {
            Some(d) => {
                let mut d = d.clone();
                if let Some(old) = &kept {
                    crate::releases::keep_albums(&mut d, old);
                }
                edit.also.push(crate::releases::write_file(&self.catalog_dir, &draft.slug, &d)?)
            }
            None if identity_changed && discography.exists() => {
                std::fs::remove_file(&discography).map_err(|e| format!("old discography not removed ({e})"))?;
                edit.removed.push(discography);
            }
            None => {}
        }
        // the vector goes in the same commit (0019): the index shipped with
        // the fork never lags behind its cards
        if let Some(vector) = &vector {
            edit.also.push(crate::embed::write_vector(&self.catalog_dir, &draft.slug, &text, vector)?);
        }
        crate::edit::commit(&self.catalog_dir, &edit)?;
        self.catalog.cards.insert(draft.slug.clone(), card);
        self.weave_artist(&draft.slug);
        self.lay_spotify_tops(&draft.slug);
        if let Some(vector) = vector {
            self.catalog.vectors.insert(draft.slug, vector);
        }
        Ok(learned_dropped)
    }

    /// Give the stops of an artist who just got a card their slug: they
    /// were inserted from a Spotify search, off the map, under the name the
    /// card was asked for (Joel, 10/09/2026 — `tl` said "nothing to learn"
    /// on a track that was playing).
    pub fn attach_stops(&mut self, slug: &str) {
        let Some(card) = self.catalog.cards.get(slug) else { return };
        let tops = card.tops.clone();
        let learned = &self.learned;
        let stops = self.timeline.past.iter_mut().chain(self.timeline.current.iter_mut()).chain(self.timeline.queue.iter_mut());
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
    /// The engine's view of the journey: context, current artist, universe,
    /// visited artists, played tracks.
    pub fn engine_state(&self) -> (Vec<String>, String, Vec<String>, HashSet<String>, HashSet<String>) {
        let (mut context, mut current, mut universe, mut visited, mut played) =
            state_of(&self.rounds);
        visited.extend(self.learned.excluded_artists().cloned());
        played.extend(self.learned.banned_tracks().cloned());
        let axis = || self.timeline.axis();
        played.extend(axis().map(|stop| stop.title.clone()));
        for stop in axis().filter(|stop| self.catalog.cards.contains_key(&stop.slug)) {
            if !universe.contains(&stop.slug) {
                universe.push(stop.slug.clone());
            }
            visited.insert(stop.slug.clone());
        }
        let segment = crate::engine::segment_of(axis(), |slug| self.catalog.cards.contains_key(slug));
        if let Some(last) = segment.last() {
            current = last.clone();
            context = segment;
        }
        (context, current, universe, visited, played)
    }

    /// The address of a card's top in the artist's harvested discography,
    /// when the tail is there and names it.
    pub fn tail_uri(&self, slug: &str, title: &str) -> Option<String> {
        self.tail_track(slug, title).map(|t| t.uri.clone())
    }

    /// The recording a title plays from the discography: on an album its
    /// like names (0062), else the original edition (0028).
    pub fn tail_track(&self, slug: &str, title: &str) -> Option<&crate::discography::TailTrack> {
        if slug.is_empty() {
            return None;
        }
        let tracks = self.tail.of(slug);
        let albums = self.learned.liked_albums(slug, title);
        if !albums.is_empty() {
            let mine: Vec<crate::discography::TailTrack> =
                tracks.iter().filter(|t| albums.contains(&t.album)).cloned().collect();
            if let Some(found) = crate::discography::find(&mine, title) {
                return tracks.iter().find(|t| t.uri == found.uri);
            }
        }
        crate::discography::find(tracks, title)
    }

    /// The recording a stop plays, as the discography knows it: its own
    /// address first, else the one `tail_track` would take.
    pub fn recording(&self, stop: &crate::engine::Stop) -> Option<&crate::discography::TailTrack> {
        if stop.slug.is_empty() {
            return None;
        }
        stop.uri
            .as_ref()
            .and_then(|uri| self.tail.of(&stop.slug).iter().find(|t| &t.uri == uri))
            .or_else(|| self.tail_track(&stop.slug, &stop.title))
    }

    /// The gaps, computed again around the context **and** a fresh card:
    /// its own links to the void show in turn — the catalog growing along
    /// its links, one step further. The next recompute reads the playlist
    /// as it stands, like `fr` (Joel, 20/09/2026).
    pub fn refresh_gaps(&mut self, fresh: &str) {
        let (mut context, _, _, visited, _) = self.engine_state();
        if !context.iter().any(|slug| slug == fresh) {
            context.push(fresh.to_string());
        }
        self.missing = crate::engine::missing_neighbors(&self.catalog, &context, &visited);
        // "not interested" (a ban) is never offered as a gap either
        self.missing.retain(|m| !self.learned.is_excluded(&m.slug));
        self.missing.retain(|m| !self.branches.iter().any(|b| b.artists.first() == Some(&m.slug)));
        self.missing.truncate(3);
        self.mark_pending();
    }

    /// A source is fixed when a track is drawn, so liking one afterwards
    /// left the old glyph in the list (Joel, 2026-09-23). Put the right one
    /// back on every line holding this track: played, playing, still to come.
    pub fn remark(&mut self, slug: &str, title: &str) {
        let marks: Vec<crate::engine::Source> = self
            .timeline
            .past
            .iter()
            .chain(self.timeline.current.iter())
            .chain(self.timeline.queue.iter())
            .map(|stop| crate::engine::current_source(&self.catalog, &self.tail, &self.learned, stop))
            .collect();
        for (stop, mark) in self
            .timeline
            .past
            .iter_mut()
            .chain(self.timeline.current.iter_mut())
            .chain(self.timeline.queue.iter_mut())
            .zip(marks)
        {
            if stop.slug == slug && stop.title == title {
                stop.source = mark;
            }
        }
    }

    /// Is this stop's artist one of **yours** — the ones the home lists
    /// under "liked"? That is the question asked of the playlist at a
    /// glance (Joel, 2026-09-25). The same reading as the home's filter,
    /// so the two never disagree: a gesture here on the artist,
    /// or your Spotify library, minus anyone you set aside.
    ///
    /// It works off-catalog too: `liked` falls back on the artist's name
    /// when the slug is empty, which is the case of a track just inserted.
    pub fn liked_artist(&self, stop: &crate::engine::Stop) -> bool {
        let slug = self.card_of(stop).unwrap_or_default();
        self.learned.liked(&slug, &stop.artist)
    }

    /// The card this stop belongs to: its own slug, or the one its
    /// artist's name resolves to. A track inserted from Spotify carries no
    /// slug until its card lands (0016), and a card written under another
    /// name — "Ye" for Kanye West — is still found by the slug.
    ///
    /// `None` means no card, and the gesture says so. It used to fall back
    /// on the journey's last artist, which is **someone else**: an encore
    /// on an inserted Kanye West track sanded Orelsan (Joel, 2026-09-25).
    pub fn card_of(&self, stop: &crate::engine::Stop) -> Option<String> {
        crate::engine::card_of(&self.catalog.cards, stop)
    }

    /// The artists the warm-up prepares, in its order (Joel, 2026-10-21):
    /// what is about to play — the current artist, the queue, the branches
    /// on show —, then a framed patch's artists (0073), then the artists
    /// listened to, the most familiar first.
    /// Banned artists, cards without a Spotify id or a `discography/`
    /// file, and matches still fresh are left out.
    pub fn warm_order(&self) -> Vec<String> {
        let mut soon: Vec<String> = Vec::new();
        let stops = self.timeline.current.iter().chain(self.timeline.queue.iter()).chain(self.branches.iter().flat_map(|b| b.stops.iter()));
        for stop in stops {
            if !stop.slug.is_empty() && !soon.contains(&stop.slug) {
                soon.push(stop.slug.clone());
            }
        }
        // a journey framed by a patch: its artists next, the ones to
        // discover among them seldom matched yet (0073)
        for slug in self.frame.iter().flat_map(|f| f.artists.iter()) {
            if !soon.contains(slug) {
                soon.push(slug.clone());
            }
        }
        let mut listened: Vec<(f32, String)> = self
            .catalog
            .cards
            .iter()
            .map(|(slug, card)| (self.learned.familiarity01(slug, &card.name), slug.clone()))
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
    pub fn warmable(&self, slug: &str) -> bool {
        self.catalog.cards.get(slug).is_some_and(|card| card.spotify.is_some())
            && !self.learned.is_excluded(slug)
            && crate::releases::path_of(&self.catalog_dir, slug).exists()
    }

    /// `:catalog`'s count: of the artists the warm-up prepares, how many
    /// have a fresh match.
    pub fn warm_count(&self) -> (usize, usize) {
        let listened: Vec<&String> = self
            .catalog
            .cards
            .iter()
            .filter(|(slug, card)| self.learned.familiarity01(slug, &card.name) > 0.0)
            .map(|(slug, _)| slug)
            .filter(|slug| self.warmable(slug))
            .collect();
        let ready = listened.iter().filter(|slug| self.tail.fresh(slug)).count();
        (ready, listened.len())
    }

    /// Say something to whoever drives the session.
    pub fn tell(&self, notice: Notice) {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        match &notice {
            Notice::Synced { word } => {
                *self.synced.borrow_mut() = (Some(SyncSeen { ok: true, word: word.clone(), at: now }), Some(now));
            }
            Notice::SyncFailed { why } => {
                self.synced.borrow_mut().0 = Some(SyncSeen { ok: false, word: why.clone(), at: now });
            }
            _ => {}
        }
        self.notices.borrow_mut().push(notice);
    }

    /// The sync's last word, and when it last went through.
    pub fn sync_seen(&self) -> (Option<SyncSeen>, Option<u64>) {
        self.synced.borrow().clone()
    }

    /// Start a segment: record it, make it the future, play its first track.
    /// `opening` = the seed's own tops (already the first round, don't push).
    /// A segment that **opens** — a seed, a whole album, the artist `fu`
    /// backs up to. The queue is its own: these all start from nothing,
    /// and each one cleared it just before calling. A branch does not come
    /// through here; it has a `when` saying where it lands, and goes
    /// through `take_branch` (2026-09-30).
    pub async fn start_segment(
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
            self.rounds[0].tracks = tracks;
        } else {
            self.rounds.push(Round { artists, tracks });
        }
        self.timeline.queue = stops.into();
        if let Advance::Blocked(why) = self.advance().await {
            self.blocked(&why);
            return;
        }
        // branches for this segment are computed once, up front, so `1`-`3`
        // and `p` work anytime; they are only *shown* on the last track
        self.recompute();
        self.render();
    }

    /// Load a stop as the current track. If the cache knows its address it
    /// plays now; otherwise it is **shown now and looked up behind** — the
    /// screen never waits for Spotify (Joel, 08/09/2026). The answer comes
    /// back through `Job::Resolved`.
    pub async fn load_stop(&mut self, stop: crate::engine::Stop) -> Load {
        // No session to Spotify, no track: the address may be in hand and
        // librespot still has nothing to open it with. This is a fault of
        // the connection, not of these tracks, so it holds the queue like
        // any other — the whole list used to march by in silence instead
        // (Joel, 2026-09-25, and the same wall that morning: eight
        // connections to the access point fell to none while the playlist
        // emptied). `alive()` was drawn in the header and read nowhere else.
        if !self.sound.alive() {
            self.web_ok = false;
            return Load::Failed(stop, "the session to Spotify is gone".to_string());
        }
        let artist_id = self.artist_id_of(&stop.slug);
        // the recording the gesture named first, then the artist's own
        // discography: harvested by id, it cannot hand over a namesake's
        // track, which the title search can
        let known = match stop.uri.clone().or_else(|| self.tail_uri(&stop.slug, &stop.title)) {
            Some(uri) => Some(Resolved::Track(uri)),
            None => self
                .reader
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
                    self.play_track(track);
                    // a load plays at once: a pause left from before (a
                    // journey started while the last one was held) would
                    // park the track's end and never move on (Joel,
                    // 2026-12-13 — an album paused, then a journey by
                    // track stuck after its first track)
                    self.paused = false;
                    self.over_while_paused = None;
                    self.timeline.current = Some(stop);
                    self.loading = false;
                    Load::Playing
                }
                Err(_) => {
                    self.tell(Notice::skipped(&stop, Skip::UnreadableUri));
                    Load::Missing
                }
            },
            Some(Resolved::Absent) => {
                self.tell(Notice::skipped(&stop, Skip::NotOnSpotify));
                Load::Missing
            }
            Some(Resolved::Failed(why)) => {
                self.web_ok = false;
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
                // what still sounds meanwhile is the track before: its end
                // is not this one's
                self.requests.dropped();
                self.timeline.current = Some(stop);
                self.loading = true;
                Load::Playing
            }
        }
    }

    /// Hand a track to librespot. Until it says the request has started,
    /// whatever it still says is about the track before.
    fn play_track(&mut self, track: SpotifyUri) {
        self.requests.asked();
        self.sound.play(track);
    }

    /// Ask Spotify for a track's address, off the loop. The cache inside
    /// `Reader` remembers the answer; the loop hears of it as a job.
    pub fn spawn_resolve(&self, title: &str, artist: &str, artist_id: Option<String>) {
        self.spotify_used.set(std::time::Instant::now());
        let web = self.reader.clone();
        let tx = self.jobs_tx.clone();
        let (title, artist) = (title.to_string(), artist.to_string());
        tokio::task::spawn_local(async move {
            let result = web.lock().await.resolve(&title, &artist, artist_id.as_deref()).await;
            let _ = tx.send(Job::Resolved { title, artist, result });
        });
    }

    /// An outage stops the walk rather than turning every remaining track
    /// into a "not found". Nothing is lost — the queue kept its head.
    pub fn blocked(&self, why: &str) {
        // a lost session opens again by itself now (Joel, 2026-09-29):
        // what the reader needs is what is going on, not an order
        self.tell(Notice::Interrupted { why: why.to_string(), sound_alive: self.sound.alive() });
    }

    /// Move to the next track (the current one falls into the past). No
    /// recursion — the caller decides what to do with the outcome (keeps
    /// the async futures sized).
    pub async fn advance(&mut self) -> Advance {
        // moving on is leaving the loop (0036)
        self.repeat = None;
        if let Some(current) = self.timeline.current.take() {
            // a track that never played does not enter the past
            if !self.loading {
                self.timeline.past.push(current);
            }
        }
        self.loading = false;
        while let Some(stop) = self.timeline.queue.pop_front() {
            match self.load_stop(stop).await {
                Load::Playing => return Advance::Playing,
                Load::Missing => {}
                Load::Failed(stop, why) => {
                    // a fault that has nothing to do with these tracks must
                    // not consume them: put the head back and hold
                    self.timeline.queue.push_front(stop);
                    return Advance::Blocked(why);
                }
            }
        }
        Advance::Exhausted
    }

    /// Step back to the previous track, like a player's "previous". The
    /// current track goes back to the front of the queue so `j` returns to it.
    pub async fn back(&mut self) {
        // like any player: "previous" first restarts the current track,
        // and only goes back to the previous one a second time — or when
        // still at its start (Joel, 08/09/2026)
        let position = self.progress.as_ref().map_or(0, |p| p.now().0);
        if self.timeline.current.is_some() && !self.loading && position > RESTART_AFTER_MS {
            self.sound.restart();
            return;
        }
        self.repeat = None;
        let interrupted = self.timeline.current.take();
        loop {
            match self.timeline.past.pop() {
                Some(previous) => match self.load_stop(previous).await {
                    Load::Playing => {
                        if let Some(current) = interrupted {
                            self.timeline.queue.push_front(current);
                        }
                        return;
                    }
                    Load::Missing => {}
                    Load::Failed(stop, why) => {
                        // keep the past intact, stay where we were
                        self.timeline.past.push(stop);
                        self.timeline.current = interrupted;
                        self.blocked(&why);
                        return;
                    }
                },
                None => {
                    self.timeline.current = interrupted;
                    self.tell(Notice::AtFirstTrack);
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
    pub async fn next(&mut self) {
        match self.advance().await {
            Advance::Playing => {}
            // nothing ahead and nothing prepared: draw
            Advance::Exhausted => self.auto_advance().await,
            Advance::Blocked(why) => self.blocked(&why),
        }
    }

    pub async fn on_track_over(&mut self, finished: bool, refused: bool) {
        // read before clearing: what the track had played says whether it
        // ended on its own or was cut short
        let played_ms = self.progress.as_ref().map_or(0, |p| p.now().0);
        self.progress = None;
        // A track that ends without having played is not a skip we asked
        // for, and it used to pass in silence — a whole morning of tracks
        // marching by with nothing said (Joel, 2026-09-25). A stop we
        // caused lands here too, but always with a position behind it.
        if !finished {
            if let Some(stop) = self.timeline.current.clone() {
                if refused {
                    self.tell(Notice::skipped(&stop, Skip::Refused));
                } else if played_ms == 0 {
                    self.tell(Notice::skipped(&stop, Skip::Silent));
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
                if let Some(stop) = self.timeline.current.take() {
                    self.timeline.queue.push_front(stop);
                }
                self.blocked(&format!("{MAX_DRY_TRACKS} tracks in a row came out silent"));
                self.render();
                return;
            }
        }
        // a track played through is the only thing that counts as a listen
        if finished {
            if let Some(stop) = self.timeline.current.clone() {
                if !stop.slug.is_empty() {
                    self.learned.played(&stop.slug, &stop.title);
                    crate::journey::heard_one();
                    self.album_track_heard(&stop);
                }
            }
        }
        // the loop (0036): the same track again — each pass counted above
        if finished && self.repeat.is_some() && self.repeat == self.timeline.current {
            let stop = self.timeline.current.clone().expect("compared to Some");
            match self.load_stop(stop).await {
                Load::Playing => return,
                Load::Missing => {}
                Load::Failed(stop, why) => {
                    // hold like any outage: the track waits at the head
                    self.repeat = None;
                    if let Some(current) = self.timeline.current.take() {
                        self.timeline.past.push(current);
                    }
                    self.timeline.queue.push_front(stop);
                    self.blocked(&why);
                    return;
                }
            }
        }
        self.next().await;
    }

    /// Start a chosen branch (records it, plays its first track, shows it).
    /// Show what plays now and what comes next; on the segment's last track,
    /// show the branches instead of an empty "up next" (Joel, 04/09/2026).
    /// The axis and the panel are drawn from the state: nothing is left to
    /// print here. The method stays as an anchor for the existing calls.
    pub fn render(&self) {}

    /// See the branches on demand, wherever we are in the segment (`p`).
    /// A richer "preview then pick ahead" belongs to the future GUI.
    /// `fp` — the panel no longer hides, it is always on the right. The key
    /// stays to say so rather than do nothing.
    pub fn preview(&self) {
        self.tell(Notice::BranchesAlwaysShown);
    }

    /// Play an exact Spotify uri now (from `/` search), as a fresh segment.
    pub async fn play_uri(&mut self, round_artists: Vec<String>, stop: crate::engine::Stop, uri: &str) {
        let Ok(track) = SpotifyUri::from_uri(uri) else {
            self.tell(Notice::UnreadableUri);
            return;
        };
        if let Some(current) = self.timeline.current.take() {
            self.timeline.past.push(current);
        }
        let off_map = round_artists.is_empty();
        self.rounds.push(Round { artists: round_artists, tracks: vec![stop.title.clone()] });
        self.timeline.queue.clear();
        self.tell(Notice::Playing { source: stop.source, title: stop.title.clone(), artist: stop.artist.clone() });
        self.play_track(track);
        self.timeline.current = Some(stop);
        if off_map {
            self.tell(Notice::OffCatalog);
        }
        self.recompute();
        self.render();
    }


    /// Resolve the *next* track's uri ahead of time so the transition is
    /// instant instead of waiting on `/v1/search` when the current track
    /// ends. The next track is a pending branch's first stop if one is
    /// waiting, otherwise the head of the queue; nothing to do at an
    /// undecided last track (we don't guess the auto-pick — later, maybe).
    /// resolve() caches, so this is a no-op once warmed.
    pub async fn prefetch_next(&mut self) {
        let Some(stop) = self.timeline.queue.front() else { return };
        let (slug, title, artist) = (stop.slug.clone(), stop.title.clone(), stop.artist.clone());
        if self.tail_uri(&slug, &title).is_some() {
            return;
        }
        let artist_id = self.artist_id_of(&slug);
        // an identified card: its discography is what the track will be
        // resolved from, so that is what to fetch ahead
        if artist_id.is_some() && !self.tail.has(&slug) {
            let _ = self.harvest(&slug, true);
            return;
        }
        // already known, or lock held by a call in flight: nothing to launch
        let known = self
            .reader
            .try_lock()
            .map(|web| web.cached(&title, &artist, artist_id.as_deref()).is_some())
            .unwrap_or(true);
        if !known {
            self.spawn_resolve(&title, &artist, artist_id);
        }
    }

    /// A track of a journey by album played to its end (0063): past the
    /// share `album_heard_share`, its album counts listened to whole, once.
    fn album_track_heard(&mut self, stop: &crate::engine::Stop) {
        let share = crate::config::tuning().album_heard_share;
        let Some(album) = self.albums.iter_mut().rev().find(|a| a.slug == stop.slug && a.tracks.contains(&stop.title)) else {
            return;
        };
        if album.track_played(share) {
            let (slug, title) = (album.slug.clone(), album.title.clone());
            self.learned.album_listened(&slug, &title);
        }
    }

    /// The fork of a journey by album (0063): three albums after the last
    /// one queued, the albums of this journey left out.
    fn propose_albums(&mut self) {
        self.missing.clear();
        let from = self
            .albums
            .last()
            .map(|a| a.slug.clone())
            .or_else(|| self.timeline.queue.back().or(self.timeline.current.as_ref()).map(|s| s.slug.clone()))
            .unwrap_or_default();
        // the tied artists' discographies, fetched behind: an album needs
        // its tracks before it can be offered
        let missing: Vec<String> = std::iter::once(from.clone())
            .chain(crate::albums::tied(&self.catalog, &from).into_iter().map(|(slug, ..)| slug))
            .filter(|slug| !self.tail.has(slug))
            .take(8)
            .collect();
        for slug in missing {
            let _ = self.harvest(&slug, true);
        }
        let heard: HashSet<(String, String)> = self.albums.iter().map(|a| (a.slug.clone(), a.title.clone())).collect();
        self.branches = crate::albums::propose(&self.catalog, &self.tail, &self.learned, self.comfort, &from, &heard, &mut self.rng);
    }

    pub fn recompute(&mut self) {
        // no session: no branch to propose — the home recomputes only when
        // one is live, and an edit made there must not ask for more
        if self.rounds.is_empty() {
            self.branches.clear();
            self.missing.clear();
            return;
        }
        // a journey by album keeps its rhythm to its end (0063)
        if self.by_album {
            self.propose_albums();
            for branch in &mut self.branches {
                if let Some(first) = branch.artists.first() {
                    branch.weight *= self.learned.weight(first);
                }
            }
            return;
        }
        let (context, _, universe, visited, played) = self.engine_state();
        match self.wandering.clone() {
            // a `fw` stands: the column holds the far directions, track
            // after track, until `f<n>` takes one or `fr` gives the
            // playlist's own back (Joel, 28/09/2026)
            Some(target) => {
                self.branches = crate::engine::wander(
                    &self.catalog, &context, &universe, target.as_deref(), &self.learned,
                    &self.tail, self.comfort, &visited, &played, self.size, WANDER_BRANCHES,
                    &mut self.rng,
                );
                // a wander leaves the universe on purpose: the gaps around
                // the artist we are leaving have nothing to say about it
                self.missing.clear();
            }
            None => {
                let frame: Option<HashSet<String>> = self.frame.as_ref().map(|f| f.artists.iter().cloned().collect());
                self.branches = crate::engine::propose_within(
                    &self.catalog, &context, &universe, &self.learned, &self.tail, self.comfort,
                    &visited, &played, self.size, frame.as_ref(), &mut self.rng,
                );
                // the links that lead nowhere: no longer thrown away, they
                // are proposed (0016 — on-the-fly generation)
                self.missing = crate::engine::missing_neighbors(&self.catalog, &context, &visited);
                // "not interested" (a ban) is never offered as a gap either
                self.missing.retain(|m| !self.learned.is_excluded(&m.slug));
                self.missing.truncate(3);
            }
        }
        // "less often" / "more often" ride on the branches that
        // start with the artist concerned (0014)
        for branch in &mut self.branches {
            if let Some(first) = branch.artists.first() {
                branch.weight *= self.learned.weight(first);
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
    pub fn harvest_proposed(&mut self) {
        if !self.comfort.wants_tail() {
            return;
        }
        let slugs: Vec<String> = self
            .branches
            .iter()
            .flat_map(|branch| branch.artists.iter().cloned())
            .filter(|slug| !self.tail.has(slug))
            .collect();
        for slug in slugs {
            let _ = self.harvest(&slug, true);
        }
    }

    /// Take a branch (by weight) and start playing it. The draw is over the
    /// branches *on show*: proposing three then playing a fourth made
    /// "enter" unreadable (Joel, 05/09/2026).
    pub async fn auto_advance(&mut self) {
        // a wall of unplayable tracks (region-locked, pulled from Spotify)
        // must not spin the branches forever with nothing on air: after a
        // few dry rounds, stop and hand it back (Joel, 11/09/2026)
        if self.dry_advances >= MAX_DRY_ADVANCES {
            self.dry_advances = 0;
            self.tell(Notice::NothingWouldPlay { branches: MAX_DRY_ADVANCES });
            return;
        }
        self.dry_advances += 1;
        if self.branches.is_empty() {
            // a gap is not a branch: it needs the network before it can
            // play, and a random draw does not keep anyone waiting (0016)
            match self.missing.len() {
                0 => self.tell(Notice::DeadEnd),
                count => self.tell(Notice::OnlyGaps { count }),
            }
            return;
        }
        let weights: Vec<f32> = self.branches.iter().map(|b| b.weight.max(0.1)).collect();
        let index = WeightedIndex::new(&weights).unwrap().sample(&mut self.rng);
        let branch = self.branches.swap_remove(index);
        self.take_branch(branch, When::EndOfBranch).await;
    }

    /// Put a branch in the queue, where the key asked for it. Separate from
    /// `choose` because a generated card comes by the same path, several
    /// seconds after the keystroke.
    pub async fn take_branch(&mut self, branch: crate::engine::Branch, when: When) {
        // a branch taken settles where we go: the wander, if one stood, has
        // done its job and the next directions read the playlist again
        self.wandering = None;
        // nothing on air — the seed has not started, or a fault left the
        // walk holding: the branch has to be *started*, not only queued.
        // It used to go through `start_segment`, which **replaced the
        // queue** for anything but `fn<n>`: a branch taken between two
        // tracks, or after a block, threw away everything still to come
        // (Joel, 2026-09-30 — `f1` ate the last Drake track). Where the
        // branch lands is `when`'s business, here as anywhere.
        let starting = self.timeline.current.is_none();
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
        // an album taken (0063): kept, to count it heard and leave it out
        // of the next forks
        if self.by_album {
            if let Some(slug) = branch.artists.first() {
                self.albums.push(AlbumHeard {
                    slug: slug.clone(),
                    title: branch.label.clone(),
                    tracks: stops.iter().map(|s| s.title.clone()).collect(),
                    played: 0,
                    counted: false,
                });
            }
        }
        self.rounds.push(Round {
            artists: branch.artists,
            tracks: stops.iter().map(|s| s.title.clone()).collect(),
        });
        match when {
            When::EndOfBranch => {
                self.timeline.queue.extend(stops);
            }
            When::Now => {
                for stop in stops.into_iter().rev() {
                    self.timeline.queue.push_front(stop);
                }
            }
            When::NowForce => {
                self.timeline.queue.clear();
                self.timeline.queue.extend(stops);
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

    /// Play the selected line. What preceded it in the queue goes to the
    /// past: we jump *to* a track, we do not pull it out of order.
    pub async fn play_at(&mut self, index: usize) {
        let Some(stop) = self.timeline.jump_to(index) else { return };
        if let Load::Failed(stop, why) = self.load_stop(stop).await {
            self.timeline.queue.push_front(stop);
            self.blocked(&why);
        }
    }

    /// Move within what plays. The needle moves at once; librespot's
    /// `Seeked` confirms it. False when nothing plays.
    pub fn seek(&mut self, position_ms: u32) -> bool {
        let Some(p) = self.progress.as_mut().filter(|_| self.requests.current().is_some()) else {
            self.tell(Notice::NothingPlaying);
            return false;
        };
        let position_ms = if p.duration_ms > 0 { position_ms.min(p.duration_ms.saturating_sub(1)) } else { position_ms };
        p.position_ms = position_ms;
        p.sampled = std::time::Instant::now();
        self.sound.seek(position_ms);
        true
    }

    /// Keep the needle in step with what librespot says: position at every
    /// start, pause and seek, duration at every track change. Returns true
    /// when the screen should follow. Events of a request that is not the
    /// current one are ignored — a skipped track may still speak.
    pub fn follow_needle(&mut self, event: &PlayerEvent) -> bool {
        use PlayerEvent::*;
        let mine = |id: &u64| Some(*id) == self.requests.current();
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

    /// Play a catalogue stop now, as a fresh segment — its address is
    /// looked up behind, like any other.
    pub async fn play_stop_now(&mut self, round_artists: Vec<String>, stop: crate::engine::Stop) {
        if let Some(current) = self.timeline.current.take() {
            if !self.loading {
                self.timeline.past.push(current);
            }
        }
        self.loading = false;
        self.rounds.push(Round { artists: round_artists, tracks: vec![stop.title.clone()] });
        self.timeline.queue.clear();
        let _ = self.load_stop(stop).await;
        self.recompute();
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
    pub fn harvest(&mut self, slug: &str, quiet: bool) -> Result<bool, String> {
        if self.tail.fresh(slug) {
            return Ok(true);
        }
        let releases = crate::releases::read(&self.catalog_dir, slug);
        let usable = self.tail.has(slug);
        if self.harvesting.contains_key(slug) {
            return Ok(usable);
        }
        // one match behind at a time: each is minutes on the shared client
        // id, and a branch on show does not need it now — the next need
        // asks again. What the listener asks for always goes.
        if quiet && !self.harvesting.is_empty() {
            return if usable { Ok(true) } else { Err("another discography is being matched".to_string()) };
        }
        let card = &self.catalog.cards[slug];
        let Some(spotify_id) = card.spotify.clone() else {
            // the card was born without one (MusicBrainz links none):
            // looked for, from its tops, and the match follows
            let name = card.name.clone();
            return Err(if self.seek_spotify(slug) {
                format!("looking for {name}'s Spotify id")
            } else {
                format!("{name} has no Spotify id in its card")
            });
        };
        let Some(releases) = releases else {
            let name = card.name.clone();
            self.release(slug, quiet);
            return if usable { Ok(true) } else { Err(format!("no discography of {name} yet — reading the hub's files")) };
        };
        // an old tail plays on while the new match runs: nobody waits on it
        let quiet = quiet || usable;
        if !quiet {
            self.spotify_used.set(std::time::Instant::now());
        }
        self.harvesting.insert(slug.to_string(), quiet);
        let web = self.reader.clone();
        let tx = self.jobs_tx.clone();
        let slug = slug.to_string();
        tokio::task::spawn_local(async move {
            let result = Reader::discography(&web, &spotify_id, &releases)
                .await
                .map_err(|why| format!("unreachable ({why})"));
            let _ = tx.send(Job::Harvested { slug, result, quiet });
        });
        Ok(usable)
    }

    /// The background warm-up, on the second's tick: one artist at a time,
    /// `warm_pause_seconds` between two, never within a minute of the
    /// player's own calls nor while another match runs — so a track to
    /// play or an `ad` never queues behind it. Says nothing; `:catalog`
    /// counts what is ready.
    pub fn warm(&mut self) {
        let now = std::time::Instant::now();
        if now < self.warm_next || self.warming.is_some() || !self.harvesting.is_empty() {
            return;
        }
        if now.duration_since(self.spotify_used.get()) < std::time::Duration::from_secs(60) {
            return;
        }
        // a card born raw plays nothing until it has tops: those first
        if self.reading_tops.is_none() {
            if let Some(slug) = self.raw_cards().into_iter().find(|slug| self.wants_spotify_tops(slug)) {
                self.warm_next = now + std::time::Duration::from_secs_f32(crate::config::tuning().warm_pause_seconds);
                self.read_spotify_tops(&slug);
                return;
            }
        }
        let Some(slug) = self.warm_order().into_iter().find(|slug| !self.tail.fresh(slug)) else {
            // everything is ready: look again in a while
            self.warm_next = now + std::time::Duration::from_secs(600);
            return;
        };
        self.warm_next = now + std::time::Duration::from_secs_f32(crate::config::tuning().warm_pause_seconds);
        if matches!(self.harvest(&slug, true), Ok(_)) && self.harvesting.contains_key(&slug) {
            self.warming = Some(slug);
        }
    }

    /// The backlog, on the second's tick (0094, 4; 0096, 4): one item at a
    /// time — an artist the hub's files did not identify, a discography
    /// they could not be read for —, asked of the files again behind,
    /// never while the listener's own generations or harvests run. Files
    /// that do not answer are asked again later, a longer wait each time;
    /// an artist they do not know stays to identify by hand, looked up
    /// again every six hours.
    pub fn backfill(&mut self) {
        let now = std::time::Instant::now();
        if self.backfilling || now < self.backfill_next {
            return;
        }
        if !self.generating.is_empty() || !self.releasing.is_empty() || crate::setup::covering() {
            self.backfill_next = now + std::time::Duration::from_secs(10);
            return;
        }
        let _held = crate::backlog::hold();
        let mut backlog = crate::backlog::Backlog::load();
        let at = crate::backlog::now();
        let item = loop {
            let Some(item) = backlog.due(at) else {
                // nothing due: look again when the next one is, within ten minutes
                let wait = backlog.next_due().map_or(600, |next| next.saturating_sub(at).clamp(1, 600));
                self.backfill_next = now + std::time::Duration::from_secs(wait);
                return;
            };
            // what was done meanwhile, by a gesture or a harvest: no longer wanted
            let settled = match &item {
                crate::backlog::Item::Discography { slug } => {
                    !self.catalog.cards.get(slug).is_some_and(|c| c.mbid.is_some())
                        || crate::releases::path_of(&self.catalog_dir, slug).exists()
                }
                crate::backlog::Item::Artist { name, spotify } => crate::library::card_finder(&self.catalog)(name, spotify),
            };
            if !settled {
                break item;
            }
            backlog.done(&item);
            let _ = backlog.save();
        };
        let mbid = match &item {
            crate::backlog::Item::Discography { slug } => self.catalog.cards.get(slug).and_then(|c| c.mbid.clone()),
            // the MBID given by hand, if any (0097, 2)
            crate::backlog::Item::Artist { name, .. } => backlog.mbid_of(name),
        };
        let known = crate::generate::Known::of(&self.catalog);
        self.backfilling = true;
        let tx = self.jobs_tx.clone();
        let heard = crate::spotify::heard(self.reader.clone(), tokio::runtime::Handle::current());
        tokio::task::spawn_local(async move {
            let asked = item.clone();
            let result = tokio::task::spawn_blocking(move || crate::backlog::fetch(&asked, mbid.as_deref(), &known, &heard))
                .await
                .unwrap_or_else(|e| Err(format!("interrupted ({e})")));
            let _ = tx.send(Job::Backfilled { item, result });
        });
    }

    /// An item of the backlog back: written and taken off the list, or put
    /// back for later.
    fn backfilled(&mut self, item: crate::backlog::Item, result: Result<crate::backlog::Backfill, String>) {
        self.backfilling = false;
        self.backfill_next = std::time::Instant::now() + std::time::Duration::from_secs(2);
        let _held = crate::backlog::hold();
        let mut backlog = crate::backlog::Backlog::load();
        // named by hand this session: what comes of it is told (0097, 2)
        let told = match &item {
            crate::backlog::Item::Artist { name, .. } if self.identifying.remove(name) => Some(name.clone()),
            _ => None,
        };
        match result {
            Ok(crate::backlog::Backfill::Discography(d)) => {
                if let crate::backlog::Item::Discography { slug } = &item {
                    match crate::releases::commit_one(&self.catalog_dir, slug, &d) {
                        Ok(_) => backlog.done(&item),
                        Err(why) => backlog.later(&item, &why, crate::backlog::now()),
                    }
                }
            }
            // a card of that slug came meanwhile, or is another artist's:
            // never written over from behind
            Ok(crate::backlog::Backfill::Card(draft))
                if self.catalog.cards.contains_key(&draft.slug) || self.catalog.slug_of_mbid(&draft.mbid).is_some() =>
            {
                backlog.done(&item)
            }
            Ok(crate::backlog::Backfill::Card(draft)) => {
                backlog.done(&item);
                if draft.discography.is_none() {
                    backlog.add(crate::backlog::Item::Discography { slug: draft.slug.clone() });
                }
                // born as a card asked for is, without a word unless named
                // by hand
                let after = if told.is_some() { After::Card } else { After::Behind };
                self.mark_pending();
                let _ = self.jobs_tx.send(Job::Generated { slug: draft.slug.clone(), after, result: Ok(draft) });
            }
            Err(why) => {
                if let Some(name) = told {
                    self.tell(Notice::GenerationFailed { name, why: why.clone() });
                }
                if crate::backlog::is_final(&why) {
                    backlog.unknown(&item, &why, crate::backlog::now());
                } else {
                    backlog.later(&item, &why, crate::backlog::now());
                }
            }
        }
        let _ = backlog.save();
    }

    /// A card with no `discography/` file: harvest it from MusicBrainz
    /// behind, once (0029 §4). It reports as `Job::Released`. Asked
    /// quietly, one at a time, and only when nothing else is harvested:
    /// the next need asks again, and what the listener asks for always
    /// goes (2026-12-19).
    pub fn release(&mut self, slug: &str, quiet: bool) {
        if crate::releases::path_of(&self.catalog_dir, slug).exists() || self.releasing.contains(slug) {
            return;
        }
        if quiet && !self.releasing.is_empty() {
            return;
        }
        if quiet {
            self.releasing_quiet.insert(slug.to_string());
        }
        let Some(mbid) = self.catalog.cards.get(slug).and_then(|c| c.mbid.clone()) else {
            return;
        };
        self.releasing.insert(slug.to_string());
        let tx = self.jobs_tx.clone();
        let slug = slug.to_string();
        tokio::task::spawn_local(async move {
            let result = tokio::task::spawn_blocking(move || crate::releases::harvest(&mbid))
                .await
                .unwrap_or_else(|e| Err(format!("the harvest was interrupted ({e})")));
            let _ = tx.send(Job::Released { slug, result });
        });
    }

    /// A card's discography harvested from MusicBrainz again, over its
    /// file (0064), keeping the Spotify albums pasted by hand (0059 §4).
    /// It reports as `Job::Released`, and the Spotify match is made anew.
    /// `false` when it cannot be: no card, no MBID, or already under way.
    pub fn release_again(&mut self, slug: &str) -> bool {
        if self.releasing.contains(slug) {
            return false;
        }
        let Some(mbid) = self.catalog.cards.get(slug).and_then(|c| c.mbid.clone()) else {
            return false;
        };
        let old = crate::releases::read(&self.catalog_dir, slug);
        self.stopped.remove(slug);
        // asked by hand: the hub is tried now, silent a moment ago or not
        crate::mb::try_again();
        self.releasing.insert(slug.to_string());
        let tx = self.jobs_tx.clone();
        let slug = slug.to_string();
        tokio::task::spawn_local(async move {
            let result = tokio::task::spawn_blocking(move || {
                crate::releases::harvest(&mbid).map(|mut d| {
                    if let Some(old) = &old {
                        crate::releases::keep_albums(&mut d, old);
                    }
                    d
                })
            })
            .await
            .unwrap_or_else(|e| Err(format!("the harvest was interrupted ({e})")));
            let _ = tx.send(Job::Released { slug, result });
        });
        true
    }

    /// A record the harvest leaves out, added by its MusicBrainz page
    /// (0101): read behind, it reports as `Job::Recorded`. A card with no
    /// file yet is harvested first, so the record joins the others.
    pub fn add_record(&mut self, slug: &str, musicbrainz: &str) -> bool {
        let Some(page) = crate::record::parse(musicbrainz) else {
            self.tell(Notice::RecordIdNotUnderstood { text: musicbrainz.trim().to_string() });
            return false;
        };
        let Some(card) = self.catalog.cards.get(slug) else { return false };
        let name = card.name.clone();
        let Some(mbid) = card.mbid.clone() else {
            self.tell(Notice::RecordNotAdded { name, why: "its card has no MusicBrainz id".into() });
            return false;
        };
        if !self.releasing.insert(slug.to_string()) {
            self.tell(Notice::RecordNotAdded { name, why: "its discography is being fetched — try again in a moment".into() });
            return false;
        }
        let path = crate::releases::path_of(&self.catalog_dir, slug);
        let tx = self.jobs_tx.clone();
        let slug = slug.to_string();
        tokio::task::spawn_local(async move {
            let result = tokio::task::spawn_blocking(move || crate::record::fetch(&page, &mbid, &path))
                .await
                .unwrap_or_else(|e| Err(format!("interrupted ({e})")));
            let _ = tx.send(Job::Recorded { slug, result });
        });
        true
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
    pub fn watch_sound(&mut self) {
        if self.sound.alive() {
            self.sound_retry = None;
            return;
        }
        let now = std::time::Instant::now();
        let first = self.sound_retry.is_none();
        let Some(wait) = next_attempt(self.sound_retry, now) else { return };
        if first {
            self.tell(Notice::SoundLost);
        }
        // a zero wait marks "a job is out"; the answer sets the real one
        self.sound_retry = Some((now, std::time::Duration::ZERO));
        self.sound_next_wait = wait;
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
    pub async fn reconnected(&mut self, result: Result<crate::sound::Sound, String>) -> Option<PlayerEventChannel> {
        let fresh = match result {
            Ok(sound) => sound,
            Err(why) => {
                let wait = self.sound_next_wait;
                self.sound_retry = Some((std::time::Instant::now(), wait));
                self.tell(Notice::SoundRetry { why: why.to_string(), wait_secs: wait.as_secs() });
                return None;
            }
        };
        // the old player lets go of the sound card before the new one ever
        // asks for it; dropping it here takes its event channel with it
        self.sound.stop();
        self.sound = fresh;
        self.requests = Default::default();
        self.sound_retry = None;
        // the Web API was blamed for the same outage: let the next call
        // say whether it is really down
        self.web_ok = true;
        let events = self.sound.events();
        // a track shown as playing when the session went is not playing
        // any more, and the fresh player holds nothing: put it back at the
        // head so the walk resumes **on it** rather than skipping it. The
        // one that failed to load is already there (`Advance::Blocked`).
        if let Some(stop) = self.timeline.current.take() {
            self.loading = false;
            self.progress = None;
            self.timeline.queue.push_front(stop);
        }
        // a session that went while paused stays paused: that is still
        // what the listener asked for, and `p` picks the queue back up
        if self.paused {
            self.tell(Notice::SoundBack { paused: true });
            return Some(events);
        }
        self.tell(Notice::SoundBack { paused: false });
        if !self.timeline.queue.is_empty() {
            if let Advance::Blocked(why) = self.advance().await {
                self.blocked(&why);
            }
        }
        Some(events)
    }

    /// `p`, and the desktop's ⏯: hold or start again, whichever we are
    /// not doing.
    pub async fn play_pause(&mut self) {
        self.set_paused(!self.paused).await;
    }

    /// Hold, or start again — said outright rather than toggled. MPRIS
    /// has `Play` and `Pause` beside `PlayPause`, and they mean what they
    /// say: asking a playing player to play changes nothing (Joel,
    /// 2026-09-30).
    pub async fn set_paused(&mut self, paused: bool) {
        if self.paused == paused {
            return;
        }
        self.paused = paused;
        if paused {
            self.sound.pause();
            return;
        }
        // the track ended while we were holding: librespot has nothing
        // left to resume and would answer nothing at all, which left the
        // list stuck for good. Act on that end now (Joel, 2026-09-30).
        if let Some((finished, refused)) = self.over_while_paused.take() {
            self.on_track_over(finished, refused).await;
            return;
        }
        // nothing loaded but a queue waiting: the player is a fresh one,
        // opened after the session was lost, and `resume` has nothing to
        // resume. Start the head instead (Joel, 2026-09-29).
        if self.timeline.current.is_none() && !self.timeline.queue.is_empty() {
            self.resume_queue().await;
            return;
        }
        self.sound.resume();
    }

    /// Start the head of the queue when there is nothing on air — after a
    /// session was opened again, or any other time the player holds
    /// nothing while the walk still has somewhere to go.
    pub async fn resume_queue(&mut self) {
        if let Advance::Blocked(why) = self.advance().await {
            self.blocked(&why);
        }
    }

    /// Enqueue more of the current artist. `when` says where they land
    /// (0015): at the end of the branch, right after the current track, or
    /// right after it with the rest dropped.
    pub async fn encore(&mut self, row: Option<usize>, count: usize, when: When) {
        // the encore's artist is the one of the highlighted line, else of
        // what plays (0020) — not the end of the chain of branches, which
        // is no longer what plays since choosing a branch queues it (Joel,
        // 09/09/2026). Off-catalog track: the last known artist, as for
        // the branches.
        let Some(stop) = self.timeline.target(row).cloned() else {
            self.tell(Notice::NothingPlaying);
            return;
        };
        let Some(current) = self.card_of(&stop) else {
            self.tell(Notice::NoCardYet { artist: stop.artist.clone() });
            return;
        };
        let (_, _, _, _, played) = self.engine_state();
        // sanding is where depth is wanted: if the card's unplayed tops
        // cannot serve the whole request, go and get the tail first (0012 §1)
        let card = &self.catalog.cards[&current];
        let unplayed = card.tops.iter().filter(|t| !played.contains(*t)).count();
        let tail = if unplayed < count {
            match self.harvest(&current, false) {
                Ok(true) => None,
                Ok(false) => Some(Short::TailComing),
                Err(why) => Some(Short::TailFailed(why)),
            }
        } else {
            None
        };
        let (_, _, _, _, played) = self.engine_state();
        let mut stops = crate::engine::encore(
            &self.catalog,
            &current,
            &self.learned,
            &self.tail,
            self.comfort,
            &played,
            count,
            &mut self.rng,
        );
        for stop in &mut stops {
            stop.encore = true;
        }
        // the list shows what was added (↻): only speak when the request
        // is not served, and say why
        if stops.len() < count {
            let name = self.catalog.cards[&current].name.clone();
            let why = match tail {
                Some(why) => why,
                None if self.comfort.value() == 5 => Short::CocoonClosed,
                None => Short::TailExhausted,
            };
            self.tell(Notice::EncoreShort { served: stops.len(), name, why });
        }
        if stops.is_empty() {
            return;
        }
        self.rounds.push(Round { artists: Vec::new(), tracks: stops.iter().map(|s| s.title.clone()).collect() });
        // `now` lands behind the highlighted line when it is still to
        // come (Joel, 09/09/2026), right after what plays otherwise
        let at = row.and_then(|row| self.timeline.queued(row)).map_or(0, |at| at + 1);
        match when {
            When::EndOfBranch => self.timeline.queue.extend(stops),
            When::Now | When::NowForce => {
                if when == When::NowForce {
                    self.timeline.queue.truncate(at);
                }
                for (offset, stop) in stops.into_iter().enumerate() {
                    self.timeline.queue.insert(at + offset, stop);
                }
            }
        }
        self.render();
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
    pub fn generate(&mut self, slug: &str, hint: Option<&str>, mbid: Option<&str>, spotify: Option<&str>, after: After) {
        let existing = self.catalog.cards.get(slug).map(|c| c.name.clone());
        if let Some(name) = &existing {
            if mbid.is_none() {
                // nothing to generate: what was meant for the artist still
                // happens, by the same path as a fresh card
                self.tell(Notice::CardExists { name: name.clone() });
                let _ = self.jobs_tx.send(Job::Existing { slug: slug.to_string(), after });
                return;
            }
        }
        if !self.generating.insert(slug.to_string()) {
            let name = crate::generate::pretty(slug);
            self.tell(Notice::CardUnderway { name });
            return;
        }
        self.mark_pending();
        let name = hint.map(String::from).unwrap_or_else(|| crate::generate::pretty(slug));
        self.tell(Notice::GeneratingCard { name, was: existing.clone() });
        let known = crate::generate::Known::of(&self.catalog);
        let spotify = spotify.map(String::from).or_else(|| self.learned.spotify_of(slug));
        let (asked, hint, mbid) = (slug.to_string(), hint.map(String::from), mbid.map(String::from));
        let reported = asked.clone();
        let tx = self.jobs_tx.clone();
        let heard = crate::spotify::heard(self.reader.clone(), tokio::runtime::Handle::current());
        tokio::task::spawn_local(async move {
            let result = tokio::task::spawn_blocking(move || {
                let mut draft = crate::generate::draft(&asked, hint.as_deref(), mbid.as_deref(), spotify.as_deref(), &known, Some(&heard))?;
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

    /// A gap branch just got its card: from now on it is taken like any
    /// other — **walked** like any other, the fresh card leading and other
    /// artists after it, not an encore of the head (Joel, 20/09/2026).
    pub async fn branch_to(&mut self, slug: &str, when: When, reason: Reason, proximity: u8) {
        let Some(branch) = self.branch_of(slug, reason, proximity) else {
            self.tell(Notice::NothingToPlayFrom { name: self.catalog.cards[slug].name.clone() });
            return;
        };
        self.take_branch(branch, when).await;
        self.render();
    }

    /// The branch a fresh card leads, from where the playlist stands.
    pub fn branch_of(&mut self, slug: &str, reason: Reason, proximity: u8) -> Option<crate::engine::Branch> {
        let (context, _, _, visited, played) = self.engine_state();
        crate::engine::branch_from(
            &self.catalog, &context, slug, reason, proximity as f32, &self.learned, &self.tail,
            self.comfort, &visited, &played, self.size, &mut self.rng,
        )
    }

    /// Choosing a branch **adds it to what is already decided** instead of
    /// replacing it (Joel, 06/09/2026): chain a few choices and the rest of
    /// the evening is set. The next branches are then proposed from the
    /// **end** of the queue, not from what plays — the "chain" of the
    /// mockups.
    pub async fn choose(&mut self, n: usize, when: When) {
        // gaps are numbered after the branches: choosing one asks for its
        // card, and the branch is taken when it arrives
        if n > self.branches.len() && n <= self.branches.len() + self.missing.len() {
            let missing = &self.missing[n - self.branches.len() - 1];
            let (slug, reason, proximity) = (missing.slug.clone(), missing.why.clone(), missing.proximity);
            self.generate(&slug, None, None, None, After::Branch { when, reason, proximity });
            return;
        }
        if n == 0 || n > self.branches.len() {
            self.tell(Notice::ChoiceNotUnderstood);
            return;
        }
        let branch = self.branches.remove(n - 1);
        self.take_branch(branch, when).await;
    }

    /// `fg<n>` — the card of gap n, without taking it: the gap becomes a
    /// branch on show, and the column stays as it was read. `f<n>` still
    /// takes it when the card is there (Joel, 19/09/2026).
    pub fn generate_gap(&mut self, n: usize) {
        if n >= 1 && n <= self.branches.len() {
            self.tell(Notice::GapHasCard { n });
            return;
        }
        if n == 0 || n > self.branches.len() + self.missing.len() {
            self.tell(Notice::ChoiceNotUnderstood);
            return;
        }
        let missing = &self.missing[n - self.branches.len() - 1];
        let (slug, reason, proximity) = (missing.slug.clone(), missing.why.clone(), missing.proximity);
        self.generate(&slug, None, None, None, After::Gap { reason, proximity });
    }

    /// `fw` / `:wander [artist]` (feedback no. 6, settled on 2026-09-11):
    /// leave the universe. Bare, the engine draws heads far from the
    /// journey; with a name, the head is that artist of the catalog.
    /// It **proposes**, it does not apply (Joel, 28/09/2026): the far
    /// directions take the branch column and hold it, `f<n>` takes one
    /// like any branch, `fr` gives the playlist's own directions back.
    pub fn wander(&mut self, target: &str) {
        if self.rounds.is_empty() {
            self.tell(Notice::WanderNoJourney);
            return;
        }
        let target = target.trim();
        let slug = if target.is_empty() {
            None
        } else {
            match self.catalog.search_names(target, 1).into_iter().next() {
                Some(slug) => Some(slug),
                None => {
                    self.tell(Notice::WanderUnknown { target: target.to_string() });
                    return;
                }
            }
        };
        let named = slug.as_ref().map(|s| self.catalog.cards[s].name.clone());
        self.wandering = Some(slug);
        self.recompute();
        if self.branches.is_empty() {
            // nothing came of it: put the wander back down rather than
            // leave an empty column standing
            self.wandering = None;
            self.recompute();
            self.tell(match named {
                Some(name) => Notice::WanderNothingOf { name },
                None => Notice::WanderNowhere,
            });
            return;
        }
        self.tell(Notice::Wandering { to: named });
    }

    /// Back up one branch: drop the last round and replay the artist we were
    /// on before it. Distinct from `u`, which undoes a *gesture* (0015).
    /// `fr` — three other branches. After a `fw`, it is what puts the
    /// wander down and reads the playlist again (Joel, 28/09/2026).
    pub fn reroll(&mut self) {
        let from_playlist = self.wandering.take().is_some();
        self.recompute();
        self.tell(Notice::Rerolled { from_playlist });
        self.preview();
    }

    pub async fn fork_undo(&mut self) {
        if self.rounds.len() <= 1 {
            self.tell(Notice::AtSeed);
            return;
        }
        self.rounds.pop();
        // the ledger says where we were before this branch; the list, once
        // the branch is out of it, says what was played
        let current = state_of(&self.rounds).1;
        self.timeline.queue.clear();
        let (_, _, _, _, played) = self.engine_state();
        let stops = crate::engine::encore(
            &self.catalog,
            &current,
            &self.learned,
            &self.tail,
            self.comfort,
            &played,
            self.size,
            &mut self.rng,
        );
        self.start_segment(vec![current], stops, false).await;
    }

    /// The track a gesture works on — the row asked, what plays otherwise
    /// (0020) — or a notice saying why there is none.
    pub fn under_needle(&self, row: Option<usize>) -> Option<crate::engine::Stop> {
        match self.timeline.target(row) {
            None => {
                self.tell(Notice::NothingUnderNeedle);
                None
            }
            Some(stop) if stop.slug.is_empty() => {
                let artist = stop.artist.clone();
                if self.generating.contains(&crate::generate::slugify(&artist)) {
                    self.tell(Notice::CardUnderwayRetry { artist });
                } else {
                    self.tell(Notice::NothingToLearn { artist });
                }
                None
            }
            Some(stop) => Some(stop.clone()),
        }
    }

    /// Say what an edit did, and commit it. An edit that leaves no
    /// readable trace is not one (0013).
    pub fn report(&self, done: Result<crate::edit::Edit, String>) {
        match done {
            Ok(edit) => {
                let summary = edit.summary.clone();
                let not_committed = crate::edit::commit(&self.catalog_dir, &edit).err();
                // the catalog in memory does not move: the edit counts at
                // the next launch, and it is better said
                self.tell(Notice::Edited { summary, not_committed });
            }
            Err(why) => self.tell(Notice::NothingDone { why }),
        }
    }

    pub async fn track_gesture(&mut self, aim: crate::frontier::TrackAim, gesture: crate::frontier::TrackGesture) {
        use crate::frontier::{TrackAim, TrackGesture};
        let (stop, row, album) = match aim {
            TrackAim::Row(row) => {
                let Some(stop) = self.under_needle(row) else { return };
                // the album of the recording, for a like (0062)
                let album = self.recording(&stop).map(|t| t.album.clone()).filter(|a| !a.is_empty());
                (stop, row, album)
            }
            TrackAim::Named { slug, artist, title, album } => (
                crate::engine::Stop {
                    slug,
                    artist,
                    title,
                    source: crate::engine::Source::Outside,
                    head: None,
                    encore: false,
                    uri: None,
                },
                // a track named outright is no row of the axis: it never
                // aims at what plays, and leaves no row to take out
                Some(usize::MAX),
                album,
            ),
        };
        let title = stop.title.clone();
        let playing = self.timeline.aims_at_playing(row);
        match gesture {
            TrackGesture::Like => {
                // a toggle: the like, or the like taken back — no penalty,
                // unlike a skip (Joel, 14/09/2026)
                // on the album it is given from, when one is known (0062)
                let on = album.as_deref();
                if self.learned.liked_on(&stop.slug, &stop.title, on) {
                    self.learned.unlike_track_on(&stop.slug, &stop.title, on);
                    self.tell(Notice::TrackUnliked { title });
                } else {
                    self.learned.like_track_on(&stop.slug, &stop.title, on);
                    self.tell(Notice::TrackLiked { title });
                }
                // a toggle: the same gesture, named, takes it back
                self.offer_undo(crate::frontier::Command::Track {
                    aim: TrackAim::Named { slug: stop.slug.clone(), artist: stop.artist.clone(), title: stop.title.clone(), album: album.clone() },
                    gesture: TrackGesture::Like,
                });
                self.remark(&stop.slug, &stop.title);
            }
            TrackGesture::Skip => {
                self.learned.skip_track(&stop.slug, &stop.title);
                if playing {
                    self.tell(Notice::TrackSkipped { title, then: crate::notice::Skipped::MovedOn });
                    self.next().await;
                } else if row.is_some_and(|row| self.timeline.remove_queued(row).is_ok()) {
                    // skipping a track still to come takes it out of the queue
                    self.tell(Notice::TrackSkipped { title, then: crate::notice::Skipped::Dequeued });
                } else {
                    self.tell(Notice::TrackSkipped { title, then: crate::notice::Skipped::Measured });
                }
            }
            TrackGesture::Ban => {
                self.learned.ban_track(&stop.slug, &stop.title);
                self.timeline.queue.retain(|s| s.title != stop.title);
                self.tell(Notice::TrackBanned { title });
                if playing {
                    self.next().await;
                }
            }
            TrackGesture::Mark => match self.learned.mark(&stop.artist, &stop.title) {
                Ok(()) => self.tell(Notice::TrackMarked { title }),
                Err(why) => self.tell(Notice::MarkFailed { why: why.to_string() }),
            },
            TrackGesture::Door => {
                // 0011: a door points to tags, the direction we are going —
                // so the next artist's, else its own
                let towards: Vec<String> = self
                    .timeline
                    .queue
                    .iter()
                    .find(|next| next.slug != stop.slug)
                    .and_then(|next| self.catalog.cards.get(&next.slug))
                    .or_else(|| self.catalog.cards.get(&stop.slug))
                    .map(|card| card.tags.iter().take(2).cloned().collect())
                    .unwrap_or_default();
                let done = crate::edit::add_door(&self.catalog_dir, &stop.slug, &stop.artist, &stop.title, &towards);
                self.report(done);
            }
        }
    }

    pub fn artist_gesture(&mut self, aim: crate::frontier::Aim, gesture: crate::frontier::ArtistGesture) {
        use crate::frontier::{Aim, ArtistGesture};
        let (slug, artist) = match aim {
            Aim::Row(row) => {
                let Some(stop) = self.under_needle(row) else { return };
                (stop.slug, stop.artist)
            }
            Aim::Card { slug, name } => (slug, name),
        };
        match gesture {
            ArtistGesture::Like => {
                let weight = self.learned.like_artist(&slug);
                self.tell(Notice::ArtistMore { artist, weight });
            }
            ArtistGesture::Skip => {
                let weight = self.learned.skip_artist(&slug);
                self.tell(Notice::ArtistLess { artist, weight });
            }
            ArtistGesture::Unlike => {
                self.learned.unlike_artist(&slug);
                self.tell(Notice::ArtistUnliked { artist });
            }
            ArtistGesture::Include => {
                self.learned.include_artist(&slug);
                self.offer_undo(crate::frontier::Command::Artist {
                    aim: Aim::Card { slug: slug.clone(), name: artist.clone() },
                    gesture: ArtistGesture::Exclude,
                });
                self.tell(Notice::ArtistIncluded { artist });
            }
            ArtistGesture::Add => {
                self.learned.add_artist(&slug);
                self.tell(Notice::ArtistAdded { artist });
            }
            ArtistGesture::Withdraw => {
                self.learned.withdraw_artist(&slug);
                self.tell(Notice::ArtistWithdrawn { artist });
            }
            ArtistGesture::Exclude => {
                self.learned.exclude_artist(&slug);
                let before = self.timeline.queue.len();
                self.timeline.queue.retain(|s| s.slug != slug);
                let removed = before - self.timeline.queue.len();
                // back in; what left the queue stays out
                self.offer_undo(crate::frontier::Command::Artist {
                    aim: Aim::Card { slug: slug.clone(), name: artist.clone() },
                    gesture: ArtistGesture::Include,
                });
                self.tell(Notice::ArtistExcluded { artist, removed });
            }
        }
        self.recompute();
    }

    /// My link between two artists (0055): its strength, then how and why
    /// if given. In the learned layer, never in a card — taste, never
    /// proposed — and laid over the catalog in memory at once.
    pub fn link(&mut self, from: &str, to: &str, strength: u8, how: Option<String>, why: Vec<String>) -> bool {
        if from == to || !self.catalog.cards.contains_key(from) {
            return false;
        }
        let how = how.filter(|k| {
            !k.is_empty() && k != crate::catalog::MINE && k != crate::catalog::AUDIENCE && self.catalog.proximities.contains_key(k)
        });
        let strength = strength.clamp(1, 5);
        let link = crate::learned::MyLink { strength, how, why: crate::learned::clean_why(&why), removed: false, added_on: None };
        self.learned.set_link(from, to, link);
        self.suggestions.settle(from, to);
        self.relink(from, to);
        let (from, to) = (self.name_of(from), self.name_of(to));
        self.tell(Notice::Linked { from, to, strength });
        self.recompute();
        true
    }

    /// The link between two artists taken away: one of the cards' is
    /// marked removed in my layer, one of mine alone is forgotten.
    pub fn unlink(&mut self, from: &str, to: &str) -> bool {
        let pair = crate::catalog::pair(from, to);
        let in_cards = self.catalog.replaced.contains(&pair) || self.cards_link(from, to);
        if in_cards {
            self.learned.set_link(from, to, crate::learned::MyLink { removed: true, ..Default::default() });
        } else if !self.learned.reset_link(from, to) {
            return false;
        }
        self.relink(from, to);
        let (from, to) = (self.name_of(from), self.name_of(to));
        self.tell(Notice::Unlinked { from, to });
        self.recompute();
        true
    }

    /// Back to the shared catalog's link between the two: mine forgotten.
    pub fn reset_link(&mut self, from: &str, to: &str) -> bool {
        if !self.learned.reset_link(from, to) {
            return false;
        }
        self.relink(from, to);
        let (from, to) = (self.name_of(from), self.name_of(to));
        self.tell(Notice::LinkReset { from, to });
        self.recompute();
        true
    }

    /// Whether a card holds a link between the two, in memory, mine aside.
    fn cards_link(&self, a: &str, b: &str) -> bool {
        [(a, b), (b, a)].iter().any(|(x, y)| self.catalog.cards.get(*x).is_some_and(|c| c.links.iter().any(|l| l.to == *y && !l.mine)))
    }

    /// One pair laid again: the cards' links between the two as on disk,
    /// then mine over them.
    fn relink(&mut self, a: &str, b: &str) {
        for (x, y) in [(a, b), (b, a)] {
            let on_disk: Vec<crate::catalog::Link> = std::fs::read_to_string(crate::edit::card_path(&self.catalog_dir, x))
                .ok()
                .and_then(|text| toml::from_str::<crate::catalog::Card>(&text).ok())
                .map(|card| card.links.into_iter().filter(|l| l.to == y).collect())
                .unwrap_or_default();
            if let Some(card) = self.catalog.cards.get_mut(x) {
                card.links.retain(|l| l.to != y);
                card.links.extend(on_disk);
            }
        }
        self.catalog.replaced.remove(&crate::catalog::pair(a, b));
        let mine = self.learned.link_between(a, b).map(|(o, t, l)| (o, t, l.clone()));
        if let Some((owner, other, link)) = mine {
            crate::learned::weave_pair(&mut self.catalog, &owner, &other, Some(&link));
        }
    }

    /// A card born here: my links to and from it laid over at once.
    fn weave_artist(&mut self, slug: &str) {
        let pairs: Vec<(String, String)> = self
            .learned
            .all_links()
            .into_iter()
            .filter(|(from, to, _)| from.as_str() == slug || to.as_str() == slug)
            .map(|(from, to, _)| (from.clone(), to.clone()))
            .collect();
        for (from, to) in pairs {
            self.relink(&from, &to);
        }
        if let Some(c) = self.catalog.cards.get_mut(slug) {
            c.tops = self.learned.tops_over(slug, &c.tops);
        }
    }

    /// An artist's name: the card's, else its slug spelled out.
    pub fn name_of(&self, slug: &str) -> String {
        self.catalog.cards.get(slug).map(|c| c.name.clone()).unwrap_or_else(|| crate::generate::pretty(slug))
    }

    /// An artist's tops changed, for me (0057): in the learned layer,
    /// never in the card — the card's are the defaults. False when it
    /// changes nothing.
    pub fn set_tops(&mut self, slug: &str, add: &[String], remove: &[String]) -> bool {
        let Some(card) = self.default_tops(slug) else {
            self.tell(Notice::NothingDone { why: "no card".to_string() });
            return false;
        };
        let before = self.learned.tops_over(slug, &card);
        for title in remove {
            self.learned.set_top(slug, title, card.contains(title).then_some(false));
        }
        for title in add {
            self.learned.set_top(slug, title, (!card.contains(title)).then_some(true));
        }
        let after = self.learned.tops_over(slug, &card);
        let added = after.iter().filter(|t| !before.contains(t)).count();
        let removed = before.iter().filter(|t| !after.contains(t)).count();
        if added + removed == 0 {
            self.tell(Notice::NothingDone { why: "the tops already said so".to_string() });
            return false;
        }
        if let Some(c) = self.catalog.cards.get_mut(slug) {
            c.tops = after;
        }
        self.tell(Notice::TopsSet { name: self.name_of(slug), added, removed });
        self.recompute();
        true
    }

    /// Back to the card's tops (0057).
    pub fn reset_tops(&mut self, slug: &str) -> bool {
        if !self.learned.reset_tops(slug) {
            return false;
        }
        if let Some(card) = self.default_tops(slug) {
            if let Some(c) = self.catalog.cards.get_mut(slug) {
                c.tops = card;
            }
        }
        self.tell(Notice::TopsReset { name: self.name_of(slug) });
        self.recompute();
        true
    }

    /// The tops the card on disk says: the defaults mine are laid over.
    fn disk_tops(&self, slug: &str) -> Option<Vec<String>> {
        let text = std::fs::read_to_string(crate::edit::card_path(&self.catalog_dir, slug)).ok()?;
        toml::from_str::<crate::catalog::Card>(&text).ok().map(|c| c.tops)
    }

    /// A card's tops before mine (0057): its own, or — born raw, with none
    /// (0085) — Spotify's, read on this machine.
    fn default_tops(&self, slug: &str) -> Option<Vec<String>> {
        let own = self.disk_tops(slug)?;
        if !own.is_empty() {
            return Some(own);
        }
        let spotify = self.catalog.cards.get(slug).and_then(|c| c.spotify.as_deref());
        Some(spotify.and_then(|id| self.spotify_tops.of(id)).unwrap_or_default())
    }

    /// The cards that may be raw: a Spotify id, and no tops but mine. The
    /// disk says for sure (`default_tops`); this only spares reading it
    /// for the cards that have tops of their own.
    fn raw_cards(&self) -> Vec<String> {
        let mut slugs: Vec<String> = self
            .catalog
            .cards
            .iter()
            .filter(|(slug, card)| card.spotify.is_some() && card.tops == self.learned.tops_over(slug, &[]))
            .map(|(slug, _)| slug.clone())
            .collect();
        slugs.sort();
        slugs
    }

    /// Lay Spotify's tops under a raw card, mine over them (0057). False
    /// when the card has tops of its own, or none were read.
    fn lay_spotify_tops(&mut self, slug: &str) -> bool {
        if self.disk_tops(slug).is_none_or(|own| !own.is_empty()) {
            return false;
        }
        let Some(id) = self.catalog.cards.get(slug).and_then(|c| c.spotify.clone()) else { return false };
        let Some(titles) = self.spotify_tops.of(&id).filter(|t| !t.is_empty()) else { return false };
        let tops = self.learned.tops_over(slug, &titles);
        if let Some(c) = self.catalog.cards.get_mut(slug) {
            c.tops = tops;
        }
        true
    }

    /// Whether a card's Spotify tops are worth reading now: raw on disk,
    /// stale or never read, not asked yet this run.
    fn wants_spotify_tops(&self, slug: &str) -> bool {
        let Some(id) = self.catalog.cards.get(slug).and_then(|c| c.spotify.as_deref()) else { return false };
        !self.tops_asked.contains(slug)
            && self.spotify_tops.stale(id)
            && self.disk_tops(slug).is_some_and(|own| own.is_empty())
    }

    /// Read a raw card's tops on Spotify, behind; `Job::SpotifyTops`.
    fn read_spotify_tops(&mut self, slug: &str) {
        let Some(id) = self.catalog.cards.get(slug).and_then(|c| c.spotify.clone()) else { return };
        self.tops_asked.insert(slug.to_string());
        self.reading_tops = Some(slug.to_string());
        let (reader, tx, slug) = (self.reader.clone(), self.jobs_tx.clone(), slug.to_string());
        tokio::task::spawn_local(async move {
            let result = reader.lock().await.top_titles(&id).await;
            let _ = tx.send(Job::SpotifyTops { slug, id, result });
        });
    }

    /// Spotify's tops read for a raw card: kept, laid under it, and the
    /// branches computed again — the artist can now be proposed.
    fn spotify_tops_read(&mut self, slug: &str, id: &str, result: Result<Vec<String>, String>) {
        if self.reading_tops.as_deref() == Some(slug) {
            self.reading_tops = None;
        }
        // a failure is asked again at the next run; an empty answer is kept
        let Ok(titles) = result else { return };
        self.spotify_tops.put(id, titles);
        if self.lay_spotify_tops(slug) {
            self.recompute();
        }
    }

    /// A card edited by hand on disk: read it again, take it in, commit it.
    /// False when it does not read — the file stays as it is, to be fixed.
    pub fn card_edited(&mut self, slug: &str) -> bool {
        let name = self.name_of(slug);
        let path = crate::edit::card_path(&self.catalog_dir, slug);
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        match crate::catalog::Card::read(&text) {
            Ok(card) => {
                self.catalog.cards.insert(slug.to_string(), card);
                self.weave_artist(slug);
                let edit = crate::edit::edited_by_hand(&self.catalog_dir, slug, &name);
                let not_committed = crate::edit::commit(&self.catalog_dir, &edit).err();
                self.tell(Notice::CardEdited { name, not_committed });
                self.recompute();
                true
            }
            Err(why) => {
                self.tell(Notice::CardUnreadable { name, why: why.message().to_string() });
                false
            }
        }
    }

    /// The reference fetched behind, for "changed by me" to compare with.
    pub fn fetch_reference(&mut self) {
        if crate::store::is_hub() {
            return;
        }
        let dir = self.catalog_dir.clone();
        let tx = self.jobs_tx.clone();
        tokio::task::spawn_local(async move {
            let result = tokio::task::spawn_blocking(move || crate::fork::fetch_reference(&dir))
                .await
                .unwrap_or_else(|e| Err(format!("interrupted ({e})")));
            let _ = tx.send(Job::ReferenceFetched(result));
        });
    }

    /// Diff, propose, update — off the loop, one at a time; the answer
    /// comes back as a job.
    pub fn catalog_gesture(&mut self, gesture: crate::frontier::CatalogGesture) {
        use crate::frontier::CatalogGesture;
        if self.catalog_busy {
            self.tell(Notice::CatalogBusy);
            return;
        }
        self.tell(Notice::CatalogWorking { gesture });
        self.catalog_busy = true;
        let dir = self.catalog_dir.clone();
        let tx = self.jobs_tx.clone();
        tokio::task::spawn_local(async move {
            let job = tokio::task::spawn_blocking(move || match gesture {
                CatalogGesture::Diff => Job::Diffed(crate::fork::diff(&dir)),
                CatalogGesture::Propose => Job::Proposed(crate::fork::propose(&dir)),
                CatalogGesture::Update => Job::Updated(crate::fork::update(&dir)),
            })
            .await
            .unwrap_or_else(|e| Job::Diffed(Err(format!("interrupted ({e})"))));
            let _ = tx.send(job);
        });
    }

    /// An artist of the library named by hand (0097, 2): its MBID kept in
    /// the backlog and asked of the hub's files at once — the card born
    /// as the backlog's are, and told; an MBID the files do not hold yet
    /// asked again at their next build.
    pub fn identify(&mut self, name: &str, musicbrainz: &str, spotify: Option<&str>) {
        let Some(mbid) = crate::generate::parse_mbid(musicbrainz.trim()) else {
            self.tell(Notice::IdNotUnderstood { what: "MusicBrainz".to_string(), text: musicbrainz.to_string() });
            return;
        };
        let spotify = match spotify.map(str::trim).filter(|t| !t.is_empty()) {
            None => String::new(),
            Some(text) => match crate::generate::parse_spotify_artist(text) {
                Some(id) => id,
                None => {
                    self.tell(Notice::IdNotUnderstood { what: "Spotify".to_string(), text: text.to_string() });
                    return;
                }
            },
        };
        if let Err(why) = crate::backlog::Backlog::update(|b| b.identified(name, &spotify, &mbid)) {
            self.tell(Notice::GenerationFailed { name: name.to_string(), why: format!("the backlog was not written ({why})") });
            return;
        }
        self.identifying.insert(name.to_string());
        self.tell(Notice::GeneratingCard { name: name.to_string(), was: None });
        self.backfill_next = std::time::Instant::now();
        self.backfill();
    }

    /// An artist of the library set aside, or taken back (0097, 3).
    pub fn set_aside(&mut self, name: &str, aside: bool) {
        if let Err(why) = crate::backlog::Backlog::update(|b| b.ignore(name, aside)) {
            self.tell(Notice::Failed { why: format!("the backlog was not written ({why})") });
        }
        if !aside {
            self.backfill_next = std::time::Instant::now();
        }
    }

    /// `:generate <name> [mbid] [spotify-id]`: what was meant for the
    /// artist once the card exists — the gap's branch if it was one, the
    /// seed offered over a running list, the journey otherwise.
    pub fn generate_named(&mut self, name: &str, mbid: Option<String>, spotify: Option<String>) {
        if name.is_empty() {
            self.tell(Notice::GenerateUsage);
            return;
        }
        let slug = crate::generate::slugify(name);
        if let Some(card) = self.catalog.cards.get(&slug).filter(|_| mbid.is_none()) {
            self.tell(Notice::CardExistsRegenerate { name: card.name.clone(), asked: name.to_string() });
            return;
        }
        let after = match self.missing.iter().find(|m| m.slug == slug) {
            Some(missing) => {
                After::Branch { when: When::EndOfBranch, reason: missing.why.clone(), proximity: missing.proximity }
            }
            // with an mbid, over a running list, do not overwrite it: make
            // the card and offer the seed instead (Joel, 11/09/2026)
            None if mbid.is_some() && (self.timeline.current.is_some() || !self.timeline.queue.is_empty()) => After::Offer,
            None => After::Play { title: None, uri: None },
        };
        self.generate(&slug, Some(name), mbid.as_deref(), spotify.as_deref(), after);
    }

    /// Tracks into the queue — at its end, or right after what plays.
    pub fn queue(&mut self, stops: Vec<crate::engine::Stop>, place: crate::frontier::Place) {
        match place {
            crate::frontier::Place::End => self.timeline.queue.extend(stops),
            crate::frontier::Place::Next => {
                for stop in stops.into_iter().rev() {
                    self.timeline.queue.push_front(stop);
                }
            }
            crate::frontier::Place::At(at) => {
                let at = at.min(self.timeline.queue.len());
                for (offset, stop) in stops.into_iter().enumerate() {
                    self.timeline.queue.insert(at + offset, stop);
                }
            }
        }
    }

    /// Clear the journey for a new one: the sound stopped, the timeline
    /// and the branches emptied.
    fn reset(&mut self) {
        if self.timeline.current.is_some() {
            self.sound.stop();
        }
        // the `Stopped` this causes is read once the new journey is in
        // place: taken for the end of its first track, it skipped it
        // (Joel, 2026-12-29)
        self.requests.dropped();
        self.timeline = crate::timeline::Timeline::default();
        self.loading = false;
        self.progress = None;
        self.branches.clear();
        self.wandering = None;
        // a new journey is by track unless it says otherwise (0063)
        self.by_album = false;
        self.albums.clear();
        // and unframed (0073): a patch heard and not applied leaves the
        // catalog
        if self.frame.take().is_some_and(|f| f.text.is_some()) {
            self.reweave();
        }
    }

    /// The horizon (0087) computed again, from the artists added to my
    /// forkstify and the journey's start, over the catalog as woven: cheap
    /// (one pass over the links), so done after every command and every
    /// weave rather than tracked.
    pub(crate) fn refresh_horizon(&mut self) {
        let excluded: std::collections::HashSet<String> = self.learned.excluded_artists().cloned().collect();
        let start = self.rounds.first().and_then(|r| r.artists.first()).cloned();
        let sources: Vec<&str> = self
            .catalog
            .cards
            .iter()
            .filter(|(slug, card)| self.learned.is_added(slug, &card.name))
            .map(|(slug, _)| slug.as_str())
            .chain(start.as_deref())
            .collect();
        let horizon = crate::horizon::of(&self.catalog, sources, &excluded);
        self.catalog.horizon = Some(horizon);
    }

    /// The catalog woven as it stands: the applied patches, the framed
    /// one if it is not applied (0073), then mine.
    pub fn weave(&self, catalog: &mut Catalog) {
        let extra = self
            .frame
            .as_ref()
            .filter(|f| !self.learned.patches().iter().any(|a| a.slug == f.slug))
            .and_then(|f| f.text.as_deref())
            .and_then(|text| crate::patch::parse(text).ok());
        self.learned.weave_with(catalog, extra.as_ref());
    }

    /// Read the catalog again and weave it, the branches left as they are.
    fn reweave(&mut self) {
        match Catalog::load(&self.catalog_dir) {
            Ok(mut catalog) => {
                self.weave(&mut catalog);
                self.catalog = catalog;
            }
            Err(why) => self.tell(Notice::CatalogNotReloaded { why: why.to_string() }),
        }
    }

    /// `Command::ListenToPatch` (0073): a journey framed by a patch — an
    /// applied one, an official one, or one looked at from its address.
    /// The first artist is drawn among its own; a patch not applied is
    /// laid over in memory for the journey.
    pub async fn listen_to_patch(&mut self, slug: &str, address: Option<&str>) -> bool {
        let found = if let Some(applied) = self.learned.patches().iter().find(|a| a.slug == slug) {
            Some((applied.patch.clone(), None, (!applied.official()).then(|| applied.source.clone())))
        } else if let Some((_, patch, text)) = crate::patch::official(&self.catalog_dir).into_iter().find(|(s, ..)| s == slug) {
            Some((patch, Some(text), None))
        } else {
            address
                .and_then(|a| self.patches_fetched.get(a).cloned())
                .and_then(|r| r.ok())
                .and_then(|text| crate::patch::parse(&text).ok().map(|p| (p, Some(text), address.map(str::to_string))))
        };
        let Some((patch, text, address)) = found else {
            self.tell(Notice::Failed { why: format!("no patch {slug} here") });
            return false;
        };
        let artists: Vec<String> = patch
            .artists
            .keys()
            .filter(|s| self.catalog.cards.contains_key(*s) && !self.learned.is_excluded(s))
            .cloned()
            .collect();
        let Some(seed) = crate::engine::draw_in(&self.catalog, &self.learned, self.comfort, &artists, &mut self.rng) else {
            self.tell(Notice::Failed { why: format!("none of {}'s artists has a card here", patch.name) });
            return false;
        };
        self.start(crate::journey::Seed::Artist(seed)).await;
        let woven = text.is_some();
        self.frame = Some(Frame { slug: slug.to_string(), name: patch.name.clone(), artists, text, address });
        if woven {
            self.reweave();
        }
        self.recompute();
        self.save_journey();
        true
    }

    /// `Command::LeaveFrame`: the journey goes on, unframed, from here.
    pub fn leave_frame(&mut self) {
        if self.frame.take().is_some_and(|f| f.text.is_some()) {
            self.reweave();
        }
        self.recompute();
        self.save_journey();
    }

    /// Start a journey from a seed: the chosen track first if the seed was
    /// one, then the seed's own tops (Joel's call, 05/09/2026).
    pub async fn start(&mut self, seed: crate::journey::Seed) {
        let (seed, opening_track) = match seed {
            crate::journey::Seed::Artist(slug) => (slug, None),
            crate::journey::Seed::Track { slug, title, uri } => (slug, Some((title, uri))),
        };
        self.reset();
        // counted for a door to come (0061): "liked, never a starting point"
        self.learned.started(&seed);
        crate::journey::begun(&seed);
        self.rounds = vec![Round { artists: vec![seed.clone()], tracks: Vec::new() }];
        // the journey's start opens the horizon around it (0087)
        self.refresh_horizon();
        let mut opening = crate::engine::encore(
            &self.catalog,
            &seed,
            &self.learned,
            &self.tail,
            self.comfort,
            &Default::default(),
            self.size,
            &mut self.rng,
        );
        if let Some((title, uri)) = opening_track {
            opening.retain(|stop| stop.title != title);
            // the glyph the track deserves, not "top" whatever it is: the
            // home's track seed is a liked one by construction (Joel,
            // 2026-09-29)
            let source = crate::engine::source_of(&self.catalog, &self.tail, &self.learned, &seed, &title);
            let artist = self.catalog.cards[&seed].name.clone();
            opening.insert(
                0,
                crate::engine::Stop { slug: seed.clone(), artist, title, source, head: None, encore: false, uri },
            );
        }
        self.start_segment(vec![seed], opening, true).await;
    }

    /// Start a journey on a whole album, in its order. With the album's
    /// title, a journey by album (0063): albums follow it, not tracks.
    pub async fn start_album(&mut self, slug: &str, name: &str, tracks: Vec<(String, Option<String>)>, album: Option<String>) {
        self.reset();
        if let Some(title) = album {
            self.by_album = true;
            self.albums.push(AlbumHeard {
                slug: slug.to_string(),
                title,
                tracks: tracks.iter().map(|(t, _)| t.clone()).collect(),
                played: 0,
                counted: false,
            });
        }
        let opening: Vec<crate::engine::Stop> = tracks
            .into_iter()
            .map(|(title, uri)| crate::engine::Stop {
                slug: slug.to_string(),
                artist: name.to_string(),
                source: crate::engine::source_of(&self.catalog, &self.tail, &self.learned, slug, &title),
                title,
                head: None,
                encore: false,
                uri,
            })
            .collect();
        self.rounds = vec![Round { artists: vec![slug.to_string()], tracks: Vec::new() }];
        self.tell(Notice::WholeAlbum { name: name.to_string() });
        self.start_segment(vec![slug.to_string()], opening, true).await;
    }

    /// Bring a saved journey back: its history, the track that was on air,
    /// what was still to come. A save without the whole journey falls back
    /// to starting from its last track.
    pub async fn resume(&mut self, saved: crate::journey::Saved) {
        let (Some(current), false) = (saved.current, saved.rounds.is_empty()) else {
            self.start(crate::journey::Seed::Track { slug: saved.slug, title: saved.title, uri: None }).await;
            return;
        };
        self.reset();
        self.timeline = crate::timeline::Timeline::from_parts(saved.past, None, saved.queue);
        self.rounds = saved.rounds;
        self.by_album = saved.by_album;
        self.albums = saved.albums;
        // framed by a patch, it stays so (0073)
        self.frame = saved.frame;
        if self.frame.as_ref().is_some_and(|f| f.text.is_some()) {
            self.reweave();
        }
        let _ = self.load_stop(current).await;
        self.recompute();
    }

    /// Keep the journey for "resume" (Joel, 14/09/2026: the whole of it).
    pub fn save_journey(&self) {
        let Some(stop) = &self.timeline.current else { return };
        crate::journey::save(&crate::journey::Saved {
            slug: stop.slug.clone(),
            name: stop.artist.clone(),
            title: stop.title.clone(),
            paused: Some(crate::journey::now()),
            past: self.timeline.past.clone(),
            current: Some(stop.clone()),
            queue: self.timeline.queue.iter().cloned().collect(),
            rounds: self.rounds.clone(),
            by_album: self.by_album,
            albums: self.albums.clone(),
            frame: self.frame.clone(),
        });
    }

    /// The free search's second half — Spotify has none for forkstify
    /// (0048): first, at once, the tracks of the discographies harvested
    /// on this computer that the query names; then, behind and only for
    /// the last query typed, what MusicBrainz finds — an artist, else an
    /// album — read on Spotify through the session (`Reader::search`).
    /// Each answer comes back as a job and replaces the one before.
    pub fn search_spotify(&self, query: String) {
        let local = self.search_harvested(&query);
        let _ = self.jobs_tx.send(Job::Searched { query: query.clone(), result: Ok(local.clone()) });
        let mine = self.searching.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
        if query.trim().chars().count() < 3 {
            return;
        }
        self.spotify_used.set(std::time::Instant::now());
        let (reader, tx, searching) = (self.reader.clone(), self.jobs_tx.clone(), self.searching.clone());
        tokio::task::spawn_local(async move {
            let latest = || searching.load(std::sync::atomic::Ordering::SeqCst) == mine;
            // typing goes on: MusicBrainz is asked once it pauses
            tokio::time::sleep(std::time::Duration::from_millis(600)).await;
            if !latest() {
                return;
            }
            let result = match crate::spotify::Reader::search(&reader, &query, &latest).await {
                Ok(found) => {
                    let mut all = local;
                    for hit in found {
                        if !all.iter().any(|h| h.uri == hit.uri) {
                            all.push(hit);
                        }
                    }
                    all.truncate(30);
                    Ok(all)
                }
                // what is here stays shown; a failure says itself only alone
                Err(_) if !local.is_empty() => Ok(local),
                Err(why) => Err(why),
            };
            if latest() {
                let _ = tx.send(Job::Searched { query, result });
            }
        });
    }

    /// The tracks of the discographies harvested on this computer that the
    /// query names — every word in the title or the artist.
    fn search_harvested(&self, query: &str) -> Vec<crate::spotify::SearchHit> {
        let words: Vec<String> = query.split_whitespace().map(crate::generate::fold_text).filter(|w| !w.is_empty()).collect();
        let mut hits = Vec::new();
        if !words.is_empty() {
            let mut cards: Vec<(&String, &crate::catalog::Card)> = self.catalog.cards.iter().collect();
            cards.sort_by(|a, b| a.0.cmp(b.0));
            for (slug, card) in cards {
                let artist = crate::generate::fold_text(&card.name);
                for track in self.tail.of(slug) {
                    let text = format!("{artist} {}", crate::generate::fold_text(&track.title));
                    if words.iter().all(|w| text.contains(w.as_str())) {
                        hits.push(crate::spotify::SearchHit {
                            title: track.title.clone(),
                            artist: card.name.clone(),
                            artist_id: card.spotify.clone().unwrap_or_default(),
                            uri: track.uri.clone(),
                            album: track.album.clone(),
                            year: track.released.get(..4).unwrap_or("").to_string(),
                            duration_ms: u64::from(track.duration_ms),
                        });
                    }
                }
            }
        }
        // one copy of a title by an artist: the first harvested
        let mut seen = HashSet::new();
        hits.retain(|h| seen.insert((h.artist.clone(), crate::discography::normalize(&h.title))));
        hits.truncate(6);
        hits
    }

    /// A background job's answer. `watching`: the artist whose discography
    /// the interface has open — what it shows, it need not be told.
    pub async fn on_job(&mut self, job: Job, watching: Option<String>) -> Option<Answer> {
        self.refresh_horizon();
        let answer = self.on_job_inner(job, watching).await;
        self.refresh_horizon();
        answer
    }

    async fn on_job_inner(&mut self, job: Job, watching: Option<String>) -> Option<Answer> {
        match job {
            // answered by the loop, which alone can swap the event channel
            Job::Reconnected(_) => None,
            Job::Suggested { slug, ask, result } => {
                self.suggesting.remove(&slug);
                let name = self.name_of(&slug);
                match result {
                    Err(why) => self.tell(Notice::SuggestFailed { name, why }),
                    Ok(proposals) => {
                        let kept = crate::suggest::keep(&ask, proposals);
                        let count = kept.len();
                        self.suggestions.put(&ask, kept);
                        self.tell(Notice::Suggested { name, count });
                    }
                }
                Some(Answer::Suggested { slug })
            }
            Job::SpotifyTops { slug, id, result } => {
                self.spotify_tops_read(&slug, &id, result);
                None
            }
            Job::SpotifyFound { slug, result } => {
                self.seeking_spotify.remove(&slug);
                let name = self.name_of(&slug);
                match result {
                    Ok(Some(id)) => {
                        if self.set_spotify_id(&slug, &id, "found through MusicBrainz") {
                            return Some(Answer::Discography { slug, loading: true });
                        }
                    }
                    Ok(None) => self.tell(Notice::SpotifyIdNotFound { name, slug: slug.clone() }),
                    Err(why) => self.tell(Notice::SpotifyIdNotFound { name: format!("{name} ({why})"), slug: slug.clone() }),
                }
                Some(Answer::DiscographyStopped { slug, why: None })
            }
            // offline, nothing to say: the last fetch serves
            Job::ReferenceFetched(result) => result.ok().map(|()| Answer::ReferenceFetched),
            Job::PatchFetched { address, take, result } => self.patch_fetched(address, take, result),
            Job::Previewed { slug, result } => {
                self.previewing.remove(&slug);
                self.previews.insert(slug.clone(), result);
                Some(Answer::Previewed { slug })
            }
            Job::Art(result) => {
                // a failure stays asked: the next launch tries again
                let found = result.ok()?;
                if found.is_empty() {
                    return None;
                }
                self.art.extend(found);
                crate::spotify::save_art(&self.art);
                watching.map(|slug| Answer::Covers { slug })
            }
            Job::Album { stop, uri, result } => {
                let album = match result {
                    Ok(album) => album,
                    Err(why) => {
                        self.tell(Notice::AlbumFailed { title: stop.title.clone(), why });
                        return None;
                    }
                };
                let tracks = crate::discography::tail_of_album(&album);
                if tracks.is_empty() {
                    self.tell(Notice::AlbumEmpty { title: stop.title.clone() });
                    return None;
                }
                Some(Answer::Album { stop, uri, tracks })
            }
            Job::Resolved { title, artist, result } => {
                let is_current =
                    self.loading && self.timeline.current.as_ref().is_some_and(|s| s.title == title && s.artist == artist);
                if !is_current {
                    // a prefetch, or a track already skipped: the cache is
                    // warm, that was the point
                    return None;
                }
                self.loading = false;
                // the api answered, whatever it answered — only a failure to
                // reach it says otherwise
                self.web_ok = !matches!(result, Resolved::Failed(_));
                match result {
                    Resolved::Track(uri) => match SpotifyUri::from_uri(&uri) {
                        Ok(track) => self.play_track(track),
                        Err(_) => {
                            if let Some(stop) = self.timeline.current.take() {
                                self.tell(Notice::skipped(&stop, Skip::UnreadableUri));
                            }
                            self.next().await;
                        }
                    },
                    Resolved::Absent => {
                        if let Some(stop) = self.timeline.current.take() {
                            self.tell(Notice::skipped(&stop, Skip::NotOnSpotify));
                        }
                        self.next().await;
                    }
                    Resolved::Failed(why) => {
                        if let Some(stop) = self.timeline.current.take() {
                            self.timeline.queue.push_front(stop);
                        }
                        self.blocked(&why);
                    }
                }
                None
            }
            Job::Searched { query, result } => {
                let found = result.map(|hits| crate::search::spotify(&self.catalog, &self.learned, hits));
                Some(Answer::Searched { query, found })
            }
            Job::Harvested { slug, result, quiet } => {
                self.harvesting.remove(&slug);
                if result.is_err() {
                    self.stopped.insert(slug.clone(), std::time::Instant::now());
                }
                if self.warming.as_deref() == Some(slug.as_str()) {
                    self.warming = None;
                    // a match that failed is most often the rate limit:
                    // the warm-up steps back ten minutes
                    if result.is_err() {
                        self.warm_next = std::time::Instant::now() + std::time::Duration::from_secs(600);
                    }
                }
                let name = self.name_of(&slug);
                // albums found whose tracks Spotify plays nowhere: said even
                // when the card is open or the harvest quiet, or the
                // artist only looks empty (Joel, 2026-12-13 — Godspeed
                // You! Black Emperor)
                let unplayable = matches!(&result, Ok((tracks, blocked)) if tracks.is_empty() && !blocked.is_empty());
                if unplayable {
                    self.tell(Notice::NothingPlayable { name: name.clone() });
                }
                let result = result.map(|(tracks, blocked)| {
                    // the branches on the table keep their tracks: a list
                    // that changes under the eyes is not wanted (Joel,
                    // 11/09/2026) — the tail serves the next draws
                    let count = tracks.len();
                    self.tail.keep(&slug, tracks, blocked);
                    count
                });
                // a track shown and waiting on this very harvest: from the
                // tail now, or the title search as a last resort
                if self.loading && self.timeline.current.as_ref().is_some_and(|s| s.slug == slug) {
                    let (title, artist) =
                        self.timeline.current.as_ref().map(|s| (s.title.clone(), s.artist.clone())).unwrap_or_default();
                    match self.tail_uri(&slug, &title).and_then(|uri| SpotifyUri::from_uri(&uri).ok()) {
                        Some(track) => {
                            self.loading = false;
                            self.play_track(track);
                        }
                        None => {
                            let artist_id = self.artist_id_of(&slug);
                            self.spawn_resolve(&title, &artist, artist_id);
                        }
                    }
                }
                let watched = watching.as_deref() == Some(slug.as_str());
                match result {
                    Ok(_) if watched => {
                        // an incomplete match: the rest is still coming
                        let loading = !self.tail.fresh(&slug);
                        return Some(Answer::Discography { slug, loading });
                    }
                    Ok(_) if quiet => {}
                    // 0 tracks is not a success: Spotify answered but gave
                    // nothing — usually the card's spotify id is off (Joel,
                    // 14/09/2026)
                    Ok(0) if unplayable => {}
                    Ok(0) => self.tell(Notice::DiscographyNoMatch { name }),
                    Ok(count) => self.tell(Notice::DiscographyMatched { name, count }),
                    Err(why) if watched => return Some(Answer::DiscographyStopped { slug, why: Some(why) }),
                    Err(_) if quiet => {}
                    Err(why) => self.tell(Notice::DiscographyFailed { name, why }),
                }
                None
            }
            Job::Generated { slug, after, result } => {
                let draft = match result {
                    Ok(draft) => draft,
                    Err(why) => {
                        self.generating.remove(&slug);
                        self.mark_pending();
                        self.tell(Notice::GenerationFailed { name: crate::generate::pretty(&slug), why });
                        return None;
                    }
                };
                // the vector, behind (0019): the text is composed now, from
                // the catalog as it is, the model runs off the loop
                let text = match toml::from_str::<crate::catalog::Card>(&draft.toml) {
                    Ok(card) => crate::embed::text_of(&slug, &card, &self.catalog.cards),
                    Err(_) => String::new(),
                };
                if !crate::embed::model_cached() {
                    self.tell(Notice::ModelDownloading { name: draft.name.clone() });
                }
                let tx = self.jobs_tx.clone();
                tokio::task::spawn_local(async move {
                    let vector = tokio::task::spawn_blocking(move || crate::embed::embed(&[text]).map(|mut v| v.remove(0)))
                        .await
                        .unwrap_or_else(|e| Err(format!("vectorization was interrupted ({e})")));
                    let _ = tx.send(Job::Vectorized { slug, after, draft, vector });
                });
                None
            }
            Job::Vectorized { slug, after, draft, vector } => {
                self.generating.remove(&slug);
                let (name, tops, links) = (draft.name.clone(), draft.tops, draft.links);
                let releases = draft.discography.as_ref().map_or(0, |d| d.releases.len());
                let caveats = draft.caveats.clone();
                let (vector, no_vector) = match vector {
                    Ok(v) => (Some(v), None),
                    Err(why) => (None, Some(why)),
                };
                let was = self.catalog.cards.get(&slug).map(|c| c.name.clone());
                // born raw (0085): Spotify's tops read now, so that the
                // journey that may set off from it has something to play
                let raw_id = (tops == 0)
                    .then(|| toml::from_str::<crate::catalog::Card>(&draft.toml).ok().and_then(|c| c.spotify))
                    .flatten();
                if let Some(id) = &raw_id {
                    if self.spotify_tops.stale(id) {
                        self.spotify_used.set(std::time::Instant::now());
                        if let Ok(titles) = self.reader.lock().await.top_titles(id).await {
                            self.spotify_tops.put(id, titles);
                        }
                    }
                    self.tops_asked.insert(slug.clone());
                }
                let born = draft.mbid.clone();
                let learned_dropped = match self.adopt(draft, vector) {
                    Ok(dropped) => dropped,
                    Err(why) => {
                        self.mark_pending();
                        self.tell(Notice::AdoptFailed { name, why });
                        return None;
                    }
                };
                // the library's artist it was wanted for leaves the
                // backlog, however the card came (0097, 2)
                let _ = crate::backlog::Backlog::update(|b| b.carded(&slug, &born));
                // a card made here is an artist added (0053); a
                // regeneration leaves its state alone
                if was.is_none() {
                    self.learned.add_artist(&slug);
                }
                // the card now exists for the engine: the link that asked
                // for it is no longer a gap
                self.missing.retain(|m| m.slug != slug);
                if !matches!(after, After::Behind) {
                    self.tell(Notice::CardGenerated {
                        name: name.clone(),
                        was,
                        tops,
                        links,
                        releases,
                        caveats,
                        no_vector,
                        learned_dropped,
                    });
                }
                // what is already on the axis for this artist — a track
                // inserted off-catalog, maybe playing right now — joins its
                // card: the measures finally have somewhere to write
                self.attach_stops(&slug);
                self.after_card(&slug, &name, after).await
            }
            Job::Existing { slug, after } => {
                let name = self.name_of(&slug);
                self.after_card(&slug, &name, after).await
            }
            Job::Diffed(result) => {
                self.catalog_busy = false;
                match result {
                    Ok(diff) => return Some(Answer::Diffed(diff)),
                    Err(why) => self.tell(Notice::CatalogFailed { gesture: crate::frontier::CatalogGesture::Diff, why }),
                }
                None
            }
            Job::Proposed(result) => {
                self.catalog_busy = false;
                match result {
                    // one proposal open at a time: the push updated it
                    Ok(proposal) if proposal.existing.is_some() => {
                        self.tell(Notice::ProposalUpdated { url: proposal.existing.clone().unwrap_or_default() })
                    }
                    Ok(proposal) if !proposal.through_gh => self.tell(Notice::ProposalInBrowser {
                        count: proposal.count,
                        head: proposal.head.clone(),
                        upstream: proposal.upstream.clone(),
                    }),
                    Ok(proposal) => return Some(Answer::Proposed(proposal)),
                    Err(why) => self.tell(Notice::CatalogFailed { gesture: crate::frontier::CatalogGesture::Propose, why }),
                }
                None
            }
            Job::ProposedSelection(result, opened) => {
                self.catalog_busy = false;
                match (result, opened) {
                    (Ok(proposal), _) if proposal.existing.is_some() => {
                        self.tell(Notice::ProposalUpdated { url: proposal.existing.clone().unwrap_or_default() })
                    }
                    (Ok(_), Some(Ok(url))) => self.tell(Notice::PullRequestOpened { url }),
                    (Ok(_), Some(Err(why))) => self.tell(Notice::PullRequestFailed { why }),
                    (Ok(proposal), None) => self.tell(Notice::ProposalInBrowser {
                        count: proposal.count,
                        head: proposal.head.clone(),
                        upstream: proposal.upstream.clone(),
                    }),
                    (Err(why), _) => self.tell(Notice::CatalogFailed { gesture: crate::frontier::CatalogGesture::Propose, why }),
                }
                None
            }
            Job::PullRequest(result) => {
                match result {
                    Ok(url) => self.tell(Notice::PullRequestOpened { url }),
                    Err(why) => self.tell(Notice::PullRequestFailed { why }),
                }
                None
            }
            Job::Updated(result) => {
                self.catalog_busy = false;
                match result {
                    Ok(update) => {
                        // the followed official patches take what came
                        // (0067, 8)
                        let followed = crate::patch::follow_official(&self.catalog_dir);
                        if !followed.is_empty() {
                            self.learned.reload_patches();
                        }
                        // the session owns its catalog: a card that arrived
                        // from the reference may fill a gap on show
                        if update.cards > 0 || !followed.is_empty() {
                            match crate::catalog::Catalog::load(&self.catalog_dir) {
                                Ok(mut catalog) => {
                                    // the cards it brought: "new", until the next ones
                                    crate::fork::note_arrivals(
                                        catalog.cards.keys().filter(|s| !self.catalog.cards.contains_key(*s)).cloned().collect(),
                                    );
                                    self.weave(&mut catalog);
                                    self.catalog = catalog;
                                    self.recompute();
                                }
                                Err(why) => self.tell(Notice::CatalogNotReloaded { why: why.to_string() }),
                            }
                        }
                        self.tell(Notice::CatalogUpdated { word: update.word });
                        // a card changed on both sides: mine kept, the
                        // reference's aside (0046, 4)
                        Some(Answer::Conflicts(update.conflicts))
                    }
                    Err(why) => {
                        self.tell(Notice::CatalogFailed { gesture: crate::frontier::CatalogGesture::Update, why });
                        None
                    }
                }
            }
            Job::Backfilled { item, result } => {
                self.backfilled(item, result);
                None
            }
            Job::Recorded { slug, result } => {
                self.releasing.remove(&slug);
                let name = self.name_of(&slug);
                match result.and_then(|found| crate::edit::add_record(&self.catalog_dir, &slug, &name, &found)) {
                    Ok(edit) => {
                        self.report(Ok(edit));
                        // held for review there, as a pasted album is
                        if crate::store::is_hub() {
                            let dir = self.catalog_dir.clone();
                            std::thread::spawn(move || crate::hub::send_discographies(&dir));
                        }
                        self.forget_tail(&slug);
                        let _ = self.harvest(&slug, false);
                    }
                    Err(why) => self.tell(Notice::RecordNotAdded { name, why }),
                }
                // the page asks again: with the record, or no longer waiting
                Some(Answer::Discography { slug, loading: false })
            }
            Job::Released { slug, result } => {
                self.releasing.remove(&slug);
                let name = self.name_of(&slug);
                let watched = watching.as_deref() == Some(slug.as_str());
                // asked behind the listener's back: nothing to tell, a
                // failure asked again by the next need (2026-12-19)
                let quiet = self.releasing_quiet.remove(&slug) && !watched;
                let written = result.and_then(|d| crate::releases::commit_one(&self.catalog_dir, &slug, &d));
                if !matches!(&written, Ok(Some(_))) {
                    self.stopped.insert(slug.clone(), std::time::Instant::now());
                }
                match written {
                    Ok(Some(n)) => {
                        if !quiet {
                            self.tell(Notice::ReleasesCommitted { name, n });
                        }
                        // what plays it comes next: the Spotify match,
                        // made anew on a file harvested again (none was
                        // made on a first one)
                        self.forget_tail(&slug);
                        if let Err(why) = self.harvest(&slug, !watched) {
                            if !quiet {
                                self.tell(Notice::Failed { why });
                            }
                        }
                        None
                    }
                    Ok(None) => {
                        if !quiet {
                            self.tell(Notice::NoReleases { name });
                        }
                        watched.then_some(Answer::DiscographyStopped { slug, why: None })
                    }
                    Err(_) if quiet => None,
                    Err(why) => {
                        self.tell(Notice::ReleasesFailed { name, why });
                        watched.then_some(Answer::DiscographyStopped { slug, why: None })
                    }
                }
            }
        }
    }

    /// What was meant for the artist, now that the card is there: a branch
    /// is the session's to take; the rest the interface does.
    async fn after_card(&mut self, slug: &str, name: &str, after: After) -> Option<Answer> {
        match after {
            After::Branch { when, reason, proximity } => self.branch_to(slug, when, reason, proximity).await,
            After::Gap { reason, proximity } => {
                match self.branch_of(slug, reason, proximity) {
                    Some(branch) => {
                        self.branches.push(branch);
                        self.tell(Notice::CardReadyBranch { name: name.to_string(), n: self.branches.len() });
                    }
                    None => self.tell(Notice::CardReadyNothing { name: name.to_string() }),
                }
                self.refresh_gaps(slug);
            }
            After::Behind => {}
            after => return Some(Answer::CardReady { slug: slug.to_string(), name: name.to_string(), after }),
        }
        None
    }

    // --- intentions the interfaces name (0032, level 1): what they may
    // change, and how ---

    /// librespot's events, for the loop that owns the session.
    pub fn sound_events(&self) -> librespot_playback::player::PlayerEventChannel {
        self.sound.events()
    }

    /// One of librespot's events. True when the screen should be drawn
    /// again.
    pub async fn on_sound_event(&mut self, event: &PlayerEvent) -> bool {
        use crate::sound::{request_started, track_finished, track_over, track_unavailable};
        // remember which track is really current…
        if let Some(id) = request_started(event) {
            self.requests.started(id);
            // a fresh track: the end kept from a paused one is not about it
            self.over_while_paused = None;
            return false;
        }
        // …and only react to the end of THAT track, not stray events from
        // one already skipped past — and never while paused: losing the
        // output, a bluetooth speaker walking away, makes librespot stop
        // the stream, which read as "the track ended" and started the next
        // one on its own (Joel, 2026-09-23)
        if self.requests.current().is_some() && track_over(event) == self.requests.current() {
            if self.paused {
                // the end must not be lost either: `p` acts on it (2026-09-30)
                self.over_while_paused = Some((track_finished(event), track_unavailable(event)));
            } else {
                self.on_track_over(track_finished(event), track_unavailable(event)).await;
                self.prefetch_next().await;
            }
            return true;
        }
        self.follow_needle(event)
    }

    /// The session ends: the sound stops.
    pub fn close(&mut self) {
        self.sound.stop();
    }

    /// The comfort dial (0001). The caller says when the branches follow
    /// (`recompute`) and when it is remembered.
    pub fn set_comfort(&mut self, comfort: Comfort) {
        self.comfort = comfort;
    }

    /// How many tracks a branch holds, 1 to 9 (`:size`).
    pub fn set_size(&mut self, size: usize) {
        self.size = size.clamp(1, 9);
    }

    /// Spotify discographies being harvested, and whether one is quiet.
    pub fn harvesting(&self) -> &HashMap<String, bool> {
        &self.harvesting
    }

    /// The cards whose MusicBrainz discography is being harvested.
    pub fn releasing(&self) -> &HashSet<String> {
        &self.releasing
    }

    /// One unplayed track of an artist — `ti` and the search's enter on an
    /// artist.
    pub fn pick_one(&mut self, slug: &str) -> Option<crate::engine::Stop> {
        let (_, _, _, _, played) = self.engine_state();
        let mut stops = crate::engine::encore(&self.catalog, slug, &self.learned, &self.tail, self.comfort, &played, 1, &mut self.rng);
        stops.pop()
    }

    /// "Propose" in "my catalog" (0056): the selection pushed, then its
    /// pull request opened at once — the screen was the confirmation.
    pub fn propose_selection(&mut self, slugs: Vec<String>, word: Option<String>) {
        if self.catalog_busy {
            self.tell(Notice::CatalogBusy);
            return;
        }
        self.tell(Notice::CatalogWorking { gesture: crate::frontier::CatalogGesture::Propose });
        self.catalog_busy = true;
        let dir = self.catalog_dir.clone();
        let tx = self.jobs_tx.clone();
        tokio::task::spawn_local(async move {
            let job = tokio::task::spawn_blocking(move || {
                let proposal = crate::fork::propose_selection(&dir, &slugs, word.as_deref());
                let opened = match &proposal {
                    Ok(p) if p.through_gh && p.existing.is_none() => Some(crate::fork::create_pull_request(p)),
                    _ => None,
                };
                Job::ProposedSelection(proposal, opened)
            })
            .await
            .unwrap_or_else(|e| Job::Proposed(Err(format!("interrupted ({e})"))));
            let _ = tx.send(job);
        });
    }

    /// `y` on a pushed proposal: open its pull request, behind.
    pub fn open_pull_request(&self, proposal: crate::fork::Proposal) {
        let tx = self.jobs_tx.clone();
        tokio::task::spawn_local(async move {
            let result = tokio::task::spawn_blocking(move || crate::fork::create_pull_request(&proposal))
                .await
                .unwrap_or_else(|e| Err(format!("interrupted ({e})")));
            let _ = tx.send(Job::PullRequest(result));
        });
    }

    /// A suggestion declined: remembered, so it never comes back.
    pub fn decline(&mut self, from: &str, to: &str) {
        self.learned.decline(from, to);
        self.suggestions.settle(from, to);
    }

    /// "Ask Claude" on an artist's card (2026-12-02): the agent is called
    /// in the background, on demand only — showing a card never calls it,
    /// each call costs the listener's tokens. One call per artist at a
    /// time; what it proposes joins what still waits.
    pub fn suggest(&mut self, slug: &str) {
        let name = self.name_of(slug);
        if self.suggesting.contains(slug) {
            return;
        }
        if !crate::suggest::agent_on_path() {
            return self.tell(Notice::NothingDone { why: "Claude Code (claude) is not on the PATH".to_string() });
        }
        let ask = match crate::suggest::ask(&self.catalog, &self.learned, slug) {
            Ok(ask) => ask,
            Err(why) => return self.tell(Notice::NothingDone { why }),
        };
        if ask.candidates.is_empty() {
            return self.tell(Notice::NothingToSuggest { name });
        }
        self.suggesting.insert(slug.to_string());
        let tx = self.jobs_tx.clone();
        let slug = slug.to_string();
        tokio::task::spawn_local(async move {
            let prompt = ask.prompt.clone();
            let result = tokio::task::spawn_blocking(move || crate::suggest::call(&prompt))
                .await
                .unwrap_or_else(|e| Err(format!("interrupted ({e})")));
            let _ = tx.send(Job::Suggested { slug, ask, result });
        });
    }

    /// Draft the card of an artist that has none, to be looked at before
    /// it is kept (Joel, 2026-12-04): the same draft as a card made at
    /// once — MusicBrainz, the discography — held, not written.
    /// `hint`: the artist's name when the caller has it.
    /// `mbid`, `spotify`: the artist's ids pasted by hand — the preview
    /// was of someone else, or of nobody (Joel, 2026-12-04): drafted again
    /// from them.
    pub fn draft_preview(&mut self, slug: &str, hint: Option<&str>, mbid: Option<&str>, spotify: Option<&str>) -> bool {
        if self.catalog.cards.contains_key(slug) || self.generating.contains(slug) {
            return false;
        }
        let forced = mbid.is_some() || spotify.is_some();
        if self.previewing.contains(slug) || (!forced && matches!(self.previews.get(slug), Some(Ok(_)))) {
            return true;
        }
        self.previews.remove(slug);
        self.previewing.insert(slug.to_string());
        let known = crate::generate::Known::of(&self.catalog);
        let spotify = spotify.map(String::from).or_else(|| self.learned.spotify_of(slug));
        let mbid = mbid.map(String::from);
        let (asked, hint) = (slug.to_string(), hint.map(String::from));
        let reported = asked.clone();
        let tx = self.jobs_tx.clone();
        let heard = crate::spotify::heard(self.reader.clone(), tokio::runtime::Handle::current());
        tokio::task::spawn_local(async move {
            let result = tokio::task::spawn_blocking(move || {
                let mut draft = crate::generate::draft(&asked, hint.as_deref(), mbid.as_deref(), spotify.as_deref(), &known, Some(&heard))?;
                match crate::releases::harvest(&draft.mbid) {
                    Ok(d) if !d.releases.is_empty() => draft.discography = Some(d),
                    Ok(_) => {}
                    Err(why) => draft.caveats.push(format!("no discography ({why})")),
                }
                Ok(draft)
            })
            .await
            .unwrap_or_else(|e| Err(format!("the preview was interrupted ({e})")));
            let _ = tx.send(Job::Previewed { slug: reported, result });
        });
        true
    }

    /// Look for the Spotify id a card lacks, through MusicBrainz (0048),
    /// in the background — once a session. False when there is nothing to look
    /// for, or it was already looked for.
    pub fn seek_spotify(&mut self, slug: &str) -> bool {
        let Some(card) = self.catalog.cards.get(slug) else { return false };
        if card.spotify.is_some() || self.seeking_spotify.contains(slug) {
            return self.seeking_spotify.contains(slug);
        }
        if !self.sought_spotify.insert(slug.to_string()) {
            return false;
        }
        self.seeking_spotify.insert(slug.to_string());
        self.spotify_used.set(std::time::Instant::now());
        let (name, mbid) = (card.name.clone(), card.mbid.clone());
        let (web, tx, slug) = (self.reader.clone(), self.jobs_tx.clone(), slug.to_string());
        tokio::task::spawn_local(async move {
            let result = web.lock().await.find_artist(mbid.as_deref(), &name).await;
            let _ = tx.send(Job::SpotifyFound { slug, result });
        });
        true
    }

    /// Write a card's Spotify id, commit it, and match its discography
    /// with it — a tail matched under another id is forgotten first.
    pub fn set_spotify_id(&mut self, slug: &str, id: &str, how: &str) -> bool {
        let name = self.name_of(slug);
        match crate::edit::set_spotify(&self.catalog_dir, slug, &name, id, how) {
            Ok(edit) => {
                self.report(Ok(edit));
                if let Some(card) = self.catalog.cards.get_mut(slug) {
                    card.spotify = Some(id.to_string());
                }
                self.forget_tail(slug);
                let _ = self.harvest(slug, false);
                true
            }
            Err(why) => {
                self.tell(Notice::NothingDone { why });
                false
            }
        }
    }

    /// The artist's ids, pasted by hand on its card (Joel, 2026-12-04): a
    /// Spotify link sets the card's id; a MusicBrainz link of another
    /// artist makes the card again from it — the whole card, as
    /// `:generate <name> <mbid>` does, the commit being the undo.
    pub fn set_ids(&mut self, slug: &str, musicbrainz: Option<&str>, spotify: Option<&str>) -> bool {
        let Some(card) = self.catalog.cards.get(slug) else { return false };
        let name = card.name.clone();
        let mbid = match musicbrainz.map(str::trim).filter(|t| !t.is_empty()) {
            None => None,
            Some(text) => match crate::generate::parse_mbid(text) {
                Some(mbid) => Some(mbid),
                None => {
                    self.tell(Notice::IdNotUnderstood { what: "MusicBrainz".to_string(), text: text.to_string() });
                    return false;
                }
            },
        };
        let spotify = match spotify.map(str::trim).filter(|t| !t.is_empty()) {
            None => None,
            Some(text) => match crate::generate::parse_spotify_artist(text) {
                Some(id) => Some(id),
                None => {
                    self.tell(Notice::IdNotUnderstood { what: "Spotify".to_string(), text: text.to_string() });
                    return false;
                }
            },
        };
        match mbid {
            Some(mbid) if card.mbid.as_deref() != Some(mbid.as_str()) => {
                let spotify = spotify.or_else(|| card.spotify.clone());
                self.forget_tail(slug);
                self.generate(slug, Some(&name), Some(&mbid), spotify.as_deref(), After::Card);
                true
            }
            _ => match spotify {
                Some(id) if card.spotify.as_deref() != Some(id.as_str()) => self.set_spotify_id(slug, &id, "set by hand"),
                _ => {
                    self.tell(Notice::NothingDone { why: format!("{name}'s card already says so") });
                    false
                }
            },
        }
    }

    /// A release's Spotify album, pasted by hand (0059; Joel, 2026-12-09:
    /// Miossec's *Baiser* is on Spotify only as its 25th anniversary
    /// edition, which the title rule misses): written into the release's
    /// `spotify` field, committed like a card's id, then the artist's
    /// match made again — a release with its own album plays that one.
    pub fn set_release_album(&mut self, slug: &str, release: &str, spotify: &str) -> bool {
        let Some(card) = self.catalog.cards.get(slug) else { return false };
        let name = card.name.clone();
        let text = spotify.trim();
        let Some(id) = crate::generate::parse_spotify_album(text) else {
            self.tell(Notice::AlbumIdNotUnderstood { text: text.to_string() });
            return false;
        };
        let known = crate::releases::read(&self.catalog_dir, slug).is_some_and(|all| all.iter().any(|r| r.mbid == release));
        if !known {
            self.tell(Notice::ReleaseUnknown { name });
            return false;
        }
        match crate::edit::set_release_spotify(&self.catalog_dir, slug, &name, release, &id) {
            Ok(edit) => {
                self.report(Ok(edit));
                // the hub store commits nothing: the file is sent as a
                // harvest's is, and held for review there (0044 §3)
                if crate::store::is_hub() {
                    let dir = self.catalog_dir.clone();
                    std::thread::spawn(move || crate::hub::send_discographies(&dir));
                }
                self.forget_tail(slug);
                let _ = self.harvest(slug, false);
                true
            }
            Err(why) => {
                self.tell(Notice::NothingDone { why });
                false
            }
        }
    }

    /// The album of a track named outright — a card's top whose album its
    /// discography does not hold —, as Spotify has it.
    pub fn track_album(&mut self, slug: &str, artist: &str, title: &str, uri: &str) -> bool {
        let Some(id) = uri.strip_prefix("spotify:track:").map(String::from) else { return false };
        let stop = crate::engine::Stop {
            slug: slug.to_string(),
            artist: artist.to_string(),
            title: title.to_string(),
            source: crate::engine::Source::Outside,
            head: None,
            encore: false,
            uri: Some(uri.to_string()),
        };
        self.fetch_album(stop, uri.to_string(), id);
        true
    }

    /// "Keep this card": the draft looked at, written as it is — by the
    /// same path as a card made at once, vector and commit included.
    /// `start`: a journey from it as soon as it is there.
    pub fn keep_preview(&mut self, slug: &str, start: bool) -> bool {
        if self.catalog.cards.contains_key(slug) || !matches!(self.previews.get(slug), Some(Ok(_))) {
            return false;
        }
        if !self.generating.insert(slug.to_string()) {
            return false;
        }
        let Some(Ok(draft)) = self.previews.remove(slug) else { return false };
        self.mark_pending();
        self.tell(Notice::GeneratingCard { name: draft.name.clone(), was: None });
        let after = if start { After::Play { title: None, uri: None } } else { After::Explore };
        let _ = self.jobs_tx.send(Job::Generated { slug: slug.to_string(), after, result: Ok(draft) });
        true
    }

    /// The Spotify address of a stop, if known without asking.
    pub fn cached_uri(&self, stop: &crate::engine::Stop) -> Option<String> {
        if let Some(uri) = &stop.uri {
            return Some(uri.clone());
        }
        let artist_id = self.artist_id_of(&stop.slug);
        match self.reader.try_lock().ok()?.cached(&stop.title, &stop.artist, artist_id.as_deref())? {
            Resolved::Track(uri) => Some(uri),
            _ => None,
        }
    }

    /// `tA` outside the discography, from the app: the album of the
    /// track on `row`, found by its Spotify address. False, said, when it
    /// has none yet.
    pub fn spotify_album(&mut self, row: Option<usize>) -> bool {
        let Some(stop) = self.under_needle(row) else { return false };
        let Some(uri) = self.cached_uri(&stop) else {
            self.tell(Notice::NothingDone { why: format!("{} is not found on Spotify yet: its album is unknown", stop.title) });
            return false;
        };
        let Some(id) = uri.strip_prefix("spotify:track:").map(String::from) else {
            self.tell(Notice::NothingDone { why: format!("{} is not a Spotify track: no album", stop.title) });
            return false;
        };
        self.fetch_album(stop, uri, id);
        true
    }

    /// `tA` outside the discography: the Spotify album of a recording,
    /// behind.
    pub fn fetch_album(&self, stop: crate::engine::Stop, uri: String, id: String) {
        self.spotify_used.set(std::time::Instant::now());
        let web = self.reader.clone();
        let tx = self.jobs_tx.clone();
        tokio::task::spawn_local(async move {
            let result = Reader::album_of_track(&web, &format!("spotify:track:{id}")).await;
            let _ = tx.send(Job::Album { stop, uri, result });
        });
    }

    /// Read the catalog again from disk — a merge resumed — the learned
    /// woven in, the branches following.
    pub fn reload_catalog(&mut self) -> Result<(), String> {
        let mut catalog = crate::catalog::Catalog::load(&self.catalog_dir).map_err(|e| e.to_string())?;
        self.weave(&mut catalog);
        self.catalog = catalog;
        self.recompute();
        Ok(())
    }

    /// Forget an artist's harvested tail, so the next harvest starts over.
    pub fn forget_tail(&mut self, slug: &str) {
        self.tail.forget(slug);
        self.stopped.remove(slug);
    }

    /// What is known of a track beyond its stop (the state's rows): from
    /// the harvested tail — album, cover, address — and the learned layer.
    pub fn track_info(&self, stop: &crate::engine::Stop) -> crate::frontier::TrackInfo {
        let tail = self.recording(stop);
        let plays = self
            .learned
            .track_stats(&stop.slug, &stop.title)
            .map_or(0, |(plays, _, _)| plays.round().max(0.0) as u32);
        let uri = stop
            .uri
            .clone()
            .or_else(|| tail.map(|t| t.uri.clone()))
            .or_else(|| self.known.get(&(stop.title.clone(), stop.artist.clone())).cloned());
        let art = uri.as_ref().and_then(|uri| self.art.get(uri));
        crate::frontier::TrackInfo {
            album: tail
                .map(|t| t.album.clone())
                .filter(|a| !a.is_empty())
                .or_else(|| art.map(|a| a.album.clone())),
            cover: tail.and_then(|t| t.cover.clone()).or_else(|| art.and_then(|a| a.cover.clone())),
            plays,
            // the heart of what plays follows its recording (0062)
            liked: self.learned.liked_on(&stop.slug, &stop.title, tail.map(|t| t.album.as_str()).filter(|a| !a.is_empty())),
            uri,
            title: tail.map(|t| t.title.clone()).filter(|t| *t != stop.title),
        }
    }

    /// The album and cover of a track when the tail has no cover for it:
    /// from what this machine knows by its address.
    pub fn art_of(&self, title: &str, artist: &str, uri: Option<&String>) -> Option<&crate::spotify::Art> {
        let uri = uri.or_else(|| self.known.get(&(title.to_string(), artist.to_string())))?;
        self.art.get(uri)
    }

    /// Ask Spotify for the covers the rows on show lack — the journey's
    /// and the branches' — so every row has one, whether the artist's
    /// discography is harvested or not (Joel, 2026-12-02).
    pub fn fetch_art(&mut self) {
        let tracks: Vec<Track> = self
            .timeline
            .axis()
            .chain(self.branches.iter().flat_map(|b| b.stops.iter()))
            .map(|s| (s.slug.clone(), s.title.clone(), s.artist.clone(), s.uri.clone()))
            .collect();
        self.want_art(tracks);
    }

    /// The covers of these tracks, fifty to a call, for those the tail
    /// does not cover. A track with no address yet is resolved first: the
    /// resolution cache keeps it, and it would be at play anyway.
    pub(crate) fn want_art(&mut self, tracks: Vec<Track>) {
        let mut wanted = Vec::new();
        for (slug, title, artist, uri) in tracks {
            let tail = (!slug.is_empty()).then(|| crate::discography::find(self.tail.of(&slug), &title)).flatten();
            if tail.is_some_and(|t| t.cover.is_some()) {
                continue;
            }
            let key = (title, artist);
            let uri = match uri.or_else(|| tail.map(|t| t.uri.clone())).or_else(|| self.known.get(&key).cloned()) {
                Some(uri) => uri,
                None => {
                    let artist_id = self.artist_id_of(&slug);
                    // a search in flight holds the lock: the next round
                    let Ok(web) = self.reader.try_lock() else { continue };
                    match web.cached(&key.0, &key.1, artist_id.as_deref()) {
                        Some(Resolved::Track(uri)) => {
                            drop(web);
                            self.known.insert(key, uri.clone());
                            uri
                        }
                        Some(_) => continue,
                        None => {
                            drop(web);
                            if self.resolving.insert(key.clone()) {
                                self.spawn_resolve(&key.0, &key.1, artist_id);
                            }
                            continue;
                        }
                    }
                }
            };
            if !self.art.contains_key(&uri) && self.art_asked.insert(uri.clone()) {
                wanted.push(uri);
            }
        }
        if wanted.is_empty() {
            return;
        }
        self.spotify_used.set(std::time::Instant::now());
        let web = self.reader.clone();
        let tx = self.jobs_tx.clone();
        tokio::task::spawn_local(async move {
            let result = Reader::art(&web, &wanted).await;
            let _ = tx.send(Job::Art(result));
        });
    }
}

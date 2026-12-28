//! The core's frontier (0032, 0033): what an interface may ask of a
//! session, and what it may read of it. Slice 1 — playback and the queue;
//! slice 2 — the branches and the encore; slice 3 — what is said of a
//! track or an artist; slice 4 — the catalog's edits.
//!
//! A command is an intention, never a key; its target is a row of the
//! axis, which the interface highlights and the core resolves. What the
//! session says comes back as notices; what it is, as the `State`.
use crate::engine::{Branch, Missing, Stop};
use crate::session::When;
use crate::session::Session;
use crate::timeline::Refused;

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Command {
    /// Pause if it plays, play if it is paused.
    TogglePause,
    /// Play — repeating it changes nothing.
    Play,
    /// To that point of what plays, in milliseconds (the app's needle).
    Seek { position_ms: u32 },
    /// Pause — repeating it changes nothing.
    Pause,
    /// Stop the sound; the timeline stays.
    Stop,
    /// Loop on what plays, or stop looping (0036) — repeating it changes
    /// nothing. The loop lapses by itself when another track plays.
    Repeat { on: bool },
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
    /// Take branch `branch` (1-based, the gaps numbered after the
    /// branches: a gap's card is made first, then it is taken).
    Fork { branch: usize, when: When },
    /// Make the card of gap `n` without taking it: it becomes a branch on
    /// show.
    GenerateGap { n: usize },
    /// Three other branches — and the wander put down, if one stands.
    Reroll,
    /// Far directions instead of the playlist's own, aimed at an artist
    /// or not; they hold until a branch is taken or `Reroll`.
    Wander { artist: Option<String> },
    /// Back to the branch before.
    ForkUndo,
    /// Let forkstify choose among the branches on show.
    Auto,
    /// `count` more tracks by the artist of `row` — what plays when `None`
    /// (0020); `Now` lands behind `row` when it is still to come.
    Encore { row: Option<usize>, count: usize, when: When },
    /// A gesture on a track: of a row of the axis, or named outright (a
    /// row of the discography).
    Track { aim: TrackAim, gesture: TrackGesture },
    /// A gesture on an artist: of a row of the axis, or a card named
    /// outright (the home's collection).
    Artist { aim: Aim, gesture: ArtistGesture },
    /// My link between `from` and `to` (0055), drawn or changed: its
    /// strength 1–5, then how they are linked (a type) and why (tokens),
    /// both optional. In the learned layer, never in a card.
    Link { from: String, to: String, strength: u8, how: Option<String>, why: Vec<String> },
    /// The link between the two taken away, for me.
    Unlink { from: String, to: String },
    /// Back to the shared catalog's link between the two.
    LinkReset { from: String, to: String },
    /// Back to the shared catalog's tops for this artist (0057).
    TopsReset { slug: String },
    /// A guessed link dismissed: remembered, it does not come back.
    Decline { from: String, to: String },
    /// Ask the agent what to tie this artist to — on demand only, in the
    /// background; its proposals join the card's "guessed for you".
    Suggest { slug: String },
    /// Draft the card of an artist without one, to look at before keeping
    /// it — nothing written; `name` when the caller knows it.
    /// `mbid`, `spotify`: links pasted by hand — drafted again from them.
    Preview { slug: String, name: Option<String>, mbid: Option<String>, spotify: Option<String> },
    /// A card's ids, pasted by hand as links or ids: Spotify's is written
    /// in; another MusicBrainz id makes the card again from it.
    SetIds { slug: String, musicbrainz: Option<String>, spotify: Option<String> },
    /// A card's discography asked of MusicBrainz again, over its file
    /// (0064) — a release added there since —, the Spotify albums pasted
    /// by hand kept (0059); then matched with Spotify again.
    Rediscover { slug: String },
    /// A release's Spotify album, pasted by hand as a link or an id
    /// (0059): `release` is the release group's MBID in the discography of
    /// the card `slug`. Written into the file, committed, then the
    /// discography matched again.
    SetReleaseAlbum { slug: String, release: String, spotify: String },
    /// A record the harvest leaves out — a compilation, a live —, added to
    /// the discography of the card `slug` by its MusicBrainz page (0101).
    AddRecord { slug: String, musicbrainz: String },
    /// The Spotify album of a track named outright (a card's top).
    TrackAlbum { slug: String, artist: String, title: String, uri: String },
    /// Write the draft looked at; `start`: a journey from it once it is.
    KeepPreview { slug: String, start: bool },
    /// The card's tops: these added, those removed — an edit, committed.
    SetTops { slug: String, add: Vec<String>, remove: Vec<String> },
    /// The card was edited by hand on disk: read it again and commit it.
    CardEdited { slug: String },
    /// The catalog changed on disk behind the session (cards made from
    /// the settings' setup page): read it again.
    ReloadCatalog,
    /// A catalog gesture, run in the background.
    Catalog(CatalogGesture),
    /// Propose these artists' changes to the reference as one pull
    /// request, with a word for whoever reviews it (0056) — opened at once
    /// when `gh` is there, otherwise the browser's comparison page.
    ProposeSelection { slugs: Vec<String>, word: Option<String> },
    /// Fetch the reference, nothing merged: "changed by me" compares
    /// with it, and a proposal merged since leaves the list. Answered by
    /// `Answer::ReferenceFetched`; offline, the last fetch serves.
    FetchReference,
    /// The album of the track on this row — what plays when `None` — as
    /// Spotify has it, fetched behind (`tA` outside the discography); the
    /// answer comes back as `Answer::Album`.
    SpotifyAlbum { row: Option<usize> },
    /// Make the card of an artist with none (0016) — then play this track
    /// of theirs (`play`: title and Spotify address), or open the card.
    /// `mbid`: the artist's, when the names index gave it (0088).
    MakeCard {
        name: String,
        #[serde(default)]
        mbid: Option<String>,
        spotify: Option<String>,
        play: Option<(String, String)>,
    },
    /// Make the card of an artist by name, MusicBrainz id and Spotify id
    /// optional — over an existing card only with an id.
    Generate { name: String, mbid: Option<String>, spotify: Option<String> },
    /// An artist of the library the hub's files did not identify, named
    /// by hand (0097, 2): its MusicBrainz page or bare MBID pasted, the
    /// library's Spotify id kept unless another is pasted.
    Identify { name: String, musicbrainz: String, spotify: Option<String> },
    /// An artist of the library set aside — no card wanted —, or taken
    /// back (0097, 3).
    SetAside { name: String, aside: bool },
    /// Put tracks in the queue.
    Queue { stops: Vec<Stop>, place: Place },
    /// A new journey from a seed.
    Start { seed: crate::journey::Seed },
    /// A new journey framed by a patch (0073): an applied one, an official
    /// one by its slug, or one looked at from its `address`.
    ListenToPatch { slug: String, address: Option<String> },
    /// The journey leaves its patch and goes on, unframed (0073).
    LeaveFrame,
    /// A new journey on a whole album, its tracks in order. With the
    /// album's title, a journey by album (0063): albums follow it.
    StartAlbum {
        slug: String,
        name: String,
        tracks: Vec<(String, Option<String>)>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        album: Option<String>,
    },
    /// An album's own like (0063), given or taken back.
    LikeAlbum { slug: String, title: String, like: bool },
    /// The saved journey, back.
    Resume,
    /// Another five doors on the app's home (0061).
    OtherDoors,
    /// The comfort dial, 0 to 5 (0001): remembered, the branches follow.
    Comfort { value: u8 },
    /// How many tracks a branch holds, 1 to 9 (`:size`).
    Size { n: usize },
    /// Write numbers of `[tuning]`, by name (0050), and put them in force
    /// at once (0051). Refused whole when one is unknown or out of its range.
    SetTuning { values: Vec<(String, f64)> },
    /// A patch at an address (0067), fetched behind to be looked inside:
    /// `Answer::PatchFetched`, then `Question::PatchAt`.
    LookAtPatch { address: String },
    /// Apply an official patch, by its slug in `patches/`: laid over the
    /// others, following its updates.
    ApplyPatch { slug: String },
    /// Apply the patch fetched from this address — refused while one of
    /// its artists has no card here (0070).
    ApplyPatchAt { address: String },
    /// Take an applied patch off.
    RemovePatch { slug: String },
    /// Move an applied patch `step` places: a later one wins.
    MovePatch { slug: String, step: isize },
    /// Follow an applied patch's updates, or pin it to its version.
    FollowPatch { slug: String, follow: bool },
    /// Move an applied patch to its latest version — from `patches/`, or
    /// fetched again from its address.
    UpdatePatch { slug: String },
    /// Make a patch from "my catalog" (0071): these artists, the links
    /// between them as I have them less `left_out` (pairs, either way),
    /// written in `patches/`. `slug`: a patch made here written again, its
    /// version raised when it changed.
    MakePatch { slug: Option<String>, made: crate::patch::Made, artists: Vec<String>, left_out: Vec<(String, String)> },
    /// Propose a patch made here to the reference, with the cards it
    /// needs, as one pull request (0071, 6).
    ProposePatch { slug: String, word: Option<String> },
    /// Ask Spotify for tracks; the answer comes back for this query. What
    /// the catalog knows is asked directly (`search::catalog`), at every
    /// keystroke.
    Search { query: String },
}

/// Which track a gesture is about.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum TrackAim {
    /// The track of this row — what plays when `None` (0020).
    Row(Option<usize>),
    /// A track of an artist's card, by title — and the album it is on,
    /// from an album card (0062): a like is then that album's.
    Named {
        slug: String,
        artist: String,
        title: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "ts", ts(optional))]
        album: Option<String>,
    },
}

/// Where tracks join the queue.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Place {
    /// At the end of the queue.
    End,
    /// Right after what plays.
    Next,
    /// At this position of the queue — `ti`'s anchor — or its end.
    At(usize),
}

/// The catalog's own gestures (`C`).
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum CatalogGesture {
    /// What this catalog holds beyond the reference.
    Diff,
    /// Propose it to the reference, as one pull request (0025).
    Propose,
    /// Bring the reference's changes in.
    Update,
}

/// Which artist a gesture is about.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Aim {
    /// The artist of this row — what plays when `None` (0020).
    Row(Option<usize>),
    /// A card, by slug and name.
    Card { slug: String, name: String },
}

/// What is said of a track (0013, 0018): a measurement, or an edit.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum TrackGesture {
    /// More often — or the like taken back, with no penalty.
    Like,
    /// Less often: it moves the music on when it plays, and leaves the
    /// queue when it is still to come.
    Skip,
    /// Never again: out of the queue, and the music moves on if it plays.
    Ban,
    /// Set aside, to come back to.
    Mark,
    /// A door (0011): the track as the way out towards where the journey
    /// heads — an edit of the card, committed.
    Door,
}

/// What is said of an artist: one scale, more often to excluded.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum ArtistGesture {
    Like,
    Skip,
    /// Out of my forkstify (0052): never played nor proposed, off the
    /// map, the catalog list and the search — wherever it came from. The
    /// card stays in the shared catalog.
    Exclude,
    /// Included again: an exclusion taken back.
    Include,
    /// Added to my forkstify (0053): out of "to discover".
    Add,
    /// Taken out of my forkstify (0089): back to "to discover" — the
    /// added button unticked on its card.
    Withdraw,
    /// Out of the liked, without the weight a skip also moves (`x` on the
    /// home's collection).
    Unlike,
}

/// What a command did, when the interface needs to follow it — a moved
/// row takes the highlight with it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Applied {
    Done,
    Moved { row: usize },
    /// Refused; a notice says why.
    Refused,
}

/// What is known of a track beyond its stop: its album and cover, how
/// often it played, whether it is liked, its Spotify address when known
/// (Mix 5 shows all of it).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TrackInfo {
    pub album: Option<String>,
    pub cover: Option<String>,
    /// Plays, decayed (0014), rounded.
    pub plays: u32,
    pub liked: bool,
    /// `spotify:track:…`, when known without asking.
    pub uri: Option<String>,
    /// The title of the recording that plays, when it is not the stop's:
    /// the card's top "Hand in My Pocket" plays "Hand in My Pocket - 2015
    /// Remaster" (Joel, 2026-12-12). The stop's title stays the track's
    /// name for the likes and the plays.
    pub title: Option<String>,
}

/// The journey as a whole: how far it went.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Journey {
    /// The seed's artist, by name.
    pub seed: Option<String>,
    /// Branches taken since the seed.
    pub forks: usize,
    /// Artists walked through.
    pub artists: usize,
    /// The comfort dial, 0 (exploration) to 5 (cocoon) — 0001.
    pub comfort: u8,
    /// A journey by album (0063): its branches are albums.
    pub by_album: bool,
    /// A journey framed by a patch (0073): which, and whether it is
    /// applied — "apply this patch" is offered when it is not.
    pub frame: Option<Framed>,
}

/// The patch a journey is framed by (0073), as an interface shows it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Framed {
    pub slug: String,
    pub name: String,
    /// Its artists with a card here: a stop outside them is "outside
    /// the patch".
    pub artists: Vec<String>,
    pub applied: bool,
    /// Where it was looked at from, when it is no official one: what
    /// "apply this patch" applies.
    pub address: Option<String>,
}

/// What an interface draws of the playback: the axis, and the needle.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct State {
    pub past: Vec<Stop>,
    pub current: Option<Stop>,
    pub queue: Vec<Stop>,
    pub paused: bool,
    /// The current track is on screen but still being looked up: nothing
    /// sounds yet.
    pub loading: bool,
    /// What plays starts again when it ends (0036).
    pub repeat: bool,
    /// Where the needle is, and the track's length, in milliseconds.
    pub needle: Option<(u32, u32)>,
    /// The branches on offer at the next fork.
    pub branches: Vec<Branch>,
    /// The links towards artists with no card yet, numbered after the
    /// branches.
    pub gaps: Vec<Missing>,
    /// A wander stands: the branches are far directions.
    pub wandering: bool,
    /// What is known of each row of the axis — past, current, queue — in
    /// the same order.
    pub rows: Vec<TrackInfo>,
    /// What is known of each track of each branch on offer.
    pub branch_rows: Vec<Vec<TrackInfo>>,
    pub journey: Journey,
    /// How many tracks a branch holds, 1 to 9 (`:size`).
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub size: usize,
}

impl State {
    /// What plays — `None` at rest, or while it is still looked up.
    pub fn playing(&self) -> bool {
        self.current.is_some() && !self.paused && !self.loading
    }
}

impl Session {
    /// A command, the horizon (0087) computed again around it: what an
    /// earlier command or job changed is in force for this one, and what
    /// this one changes for the next.
    pub async fn handle(&mut self, command: Command) -> Applied {
        self.refresh_horizon();
        let applied = self.handle_command(command).await;
        self.refresh_horizon();
        applied
    }

    async fn handle_command(&mut self, command: Command) -> Applied {
        match command {
            Command::TogglePause => self.play_pause().await,
            Command::Play => self.set_paused(false).await,
            Command::Seek { position_ms } => {
                if !self.seek(position_ms) {
                    return Applied::Refused;
                }
            }
            Command::Pause => self.set_paused(true).await,
            Command::Stop => {
                self.paused = true;
                self.sound.stop();
                // the Stopped event this causes must not be read as a track
                // ending, which would advance
                self.current_request_id = None;
                self.tell(crate::notice::Notice::Stopped);
            }
            Command::Repeat { on } => {
                if !on {
                    self.repeat = None;
                } else if self.timeline.current.is_some() {
                    self.repeat = self.timeline.current.clone();
                } else {
                    return Applied::Refused;
                }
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
            Command::Fork { branch, when } => self.choose(branch, when).await,
            Command::GenerateGap { n } => self.generate_gap(n),
            Command::Reroll => self.reroll(),
            Command::Wander { artist } => self.wander(artist.as_deref().unwrap_or("")),
            Command::ForkUndo => self.fork_undo().await,
            Command::Auto => self.auto_advance().await,
            Command::Encore { row, count, when } => self.encore(row, count, when).await,
            Command::Track { aim, gesture } => self.track_gesture(aim, gesture).await,
            Command::Artist { aim, gesture } => self.artist_gesture(aim, gesture),
            Command::Link { from, to, strength, how, why } => {
                if !self.link(&from, &to, strength, how, why) {
                    return Applied::Refused;
                }
            }
            Command::Unlink { from, to } => {
                if !self.unlink(&from, &to) {
                    return Applied::Refused;
                }
            }
            Command::LinkReset { from, to } => {
                if !self.reset_link(&from, &to) {
                    return Applied::Refused;
                }
            }
            Command::TopsReset { slug } => {
                if !self.reset_tops(&slug) {
                    return Applied::Refused;
                }
            }
            Command::Decline { from, to } => self.decline(&from, &to),
            Command::Suggest { slug } => self.suggest(&slug),
            Command::Preview { slug, name, mbid, spotify } => {
                let parsed = |text: &Option<String>, parse: fn(&str) -> Option<String>| match text.as_deref().map(str::trim) {
                    None | Some("") => Ok(None),
                    Some(t) => parse(t).map(Some).ok_or_else(|| t.to_string()),
                };
                let (mbid, spotify) = match (
                    parsed(&mbid, crate::generate::parse_mbid),
                    parsed(&spotify, crate::generate::parse_spotify_artist),
                ) {
                    (Ok(m), Ok(s)) => (m, s),
                    (Err(text), _) => {
                        self.tell(crate::notice::Notice::IdNotUnderstood { what: "MusicBrainz".to_string(), text });
                        return Applied::Refused;
                    }
                    (_, Err(text)) => {
                        self.tell(crate::notice::Notice::IdNotUnderstood { what: "Spotify".to_string(), text });
                        return Applied::Refused;
                    }
                };
                if !self.draft_preview(&slug, name.as_deref(), mbid.as_deref(), spotify.as_deref()) {
                    return Applied::Refused;
                }
            }
            Command::SetIds { slug, musicbrainz, spotify } => {
                if !self.set_ids(&slug, musicbrainz.as_deref(), spotify.as_deref()) {
                    return Applied::Refused;
                }
            }
            Command::Rediscover { slug } => {
                if !self.release_again(&slug) {
                    return Applied::Refused;
                }
            }
            Command::SetReleaseAlbum { slug, release, spotify } => {
                if !self.set_release_album(&slug, &release, &spotify) {
                    return Applied::Refused;
                }
            }
            Command::AddRecord { slug, musicbrainz } => {
                if !self.add_record(&slug, &musicbrainz) {
                    return Applied::Refused;
                }
            }
            Command::TrackAlbum { slug, artist, title, uri } => {
                if !self.track_album(&slug, &artist, &title, &uri) {
                    return Applied::Refused;
                }
            }
            Command::KeepPreview { slug, start } => {
                if !self.keep_preview(&slug, start) {
                    return Applied::Refused;
                }
            }
            Command::SetTops { slug, add, remove } => {
                if !self.set_tops(&slug, &add, &remove) {
                    return Applied::Refused;
                }
            }
            Command::CardEdited { slug } => {
                if !self.card_edited(&slug) {
                    return Applied::Refused;
                }
            }
            Command::ReloadCatalog => {
                if let Err(why) = self.reload_catalog() {
                    self.tell(crate::notice::Notice::CatalogNotReloaded { why });
                }
            }
            Command::Catalog(gesture) => self.catalog_gesture(gesture),
            Command::ProposeSelection { slugs, word } => self.propose_selection(slugs, word),
            Command::FetchReference => self.fetch_reference(),
            Command::Generate { name, mbid, spotify } => self.generate_named(&name, mbid, spotify),
            Command::Identify { name, musicbrainz, spotify } => self.identify(&name, &musicbrainz, spotify.as_deref()),
            Command::SetAside { name, aside } => self.set_aside(&name, aside),
            Command::SpotifyAlbum { row } => {
                if !self.spotify_album(row) {
                    return Applied::Refused;
                }
            }
            Command::MakeCard { name, mbid, spotify, play } => {
                let after = match play {
                    Some((title, uri)) => crate::session::After::Play { title: Some(title), uri: Some(uri) },
                    None => crate::session::After::Explore,
                };
                self.generate(&crate::generate::slugify(&name), Some(&name), mbid.as_deref(), spotify.as_deref(), after);
            }
            Command::Queue { stops, place } => {
                let next = matches!(place, Place::Next);
                let title = stops.first().map(|s| s.title.clone()).unwrap_or_default();
                let count = stops.len();
                self.queue(stops, place);
                self.tell(crate::notice::Notice::Queued { title, count, next });
            }
            Command::Start { seed } => self.start(seed).await,
            Command::ListenToPatch { slug, address } => {
                if !self.listen_to_patch(&slug, address.as_deref()).await {
                    return Applied::Refused;
                }
            }
            Command::LeaveFrame => self.leave_frame(),
            Command::StartAlbum { slug, name, tracks, album } => self.start_album(&slug, &name, tracks, album).await,
            Command::LikeAlbum { slug, title, like } => {
                if like {
                    self.learned.like_album(&slug, &title);
                } else {
                    self.learned.unlike_album(&slug, &title);
                }
                // a journey by album weighs its fork by it
                self.recompute();
            }
            Command::Search { query } => self.search_spotify(query),
            Command::Comfort { value } => {
                self.set_comfort(crate::engine::Comfort::new(value.min(5)));
                crate::config::remember_comfort(value.min(5));
                if !self.rounds.is_empty() {
                    self.recompute();
                }
            }
            Command::SetTuning { values } => {
                if let Err(why) = crate::config::set_tuning(&values) {
                    self.tell(crate::notice::Notice::Failed { why });
                    return Applied::Refused;
                }
            }
            Command::Size { n } => {
                // drawn again at once, so the column shows the new length
                self.set_size(n);
                self.recompute();
            }
            Command::LookAtPatch { address } => self.look_at_patch(address),
            Command::ApplyPatch { slug } => {
                if !self.apply_patch(&slug) {
                    return Applied::Refused;
                }
            }
            Command::ApplyPatchAt { address } => {
                if !self.apply_patch_at(&address) {
                    return Applied::Refused;
                }
            }
            Command::RemovePatch { slug } => {
                if !self.remove_patch(&slug) {
                    return Applied::Refused;
                }
            }
            Command::MovePatch { slug, step } => {
                if !self.move_patch(&slug, step) {
                    return Applied::Refused;
                }
            }
            Command::FollowPatch { slug, follow } => {
                if !self.follow_patch(&slug, follow) {
                    return Applied::Refused;
                }
            }
            Command::MakePatch { slug, made, artists, left_out } => {
                if !self.make_patch(slug, made, &artists, &left_out) {
                    return Applied::Refused;
                }
            }
            Command::ProposePatch { slug, word } => self.propose_patch(slug, word),
            Command::UpdatePatch { slug } => {
                if !self.update_patch(&slug) {
                    return Applied::Refused;
                }
            }
            Command::OtherDoors => self.doors_draw = self.doors_draw.wrapping_add(1),
            Command::Resume => match crate::journey::recall() {
                Some(saved) => self.resume(saved).await,
                None => return Applied::Refused,
            },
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
            repeat: self.repeat.is_some() && self.repeat == self.timeline.current,
            needle: self.progress.as_ref().map(crate::session::Progress::now),
            branches: self.branches.clone(),
            gaps: self.missing.clone(),
            wandering: self.wandering.is_some(),
            rows: self.timeline.axis().map(|stop| self.track_info(stop)).collect(),
            branch_rows: self.branches.iter().map(|b| b.stops.iter().map(|s| self.track_info(s)).collect()).collect(),
            journey: Journey {
                seed: self.rounds.first().and_then(|r| r.artists.first()).map(|slug| self.name_of(slug)),
                forks: self.rounds.len().saturating_sub(1),
                artists: crate::session::state_of(&self.rounds).2.len(),
                comfort: self.comfort.value(),
                by_album: self.by_album,
                frame: self.frame.as_ref().map(|f| Framed {
                    slug: f.slug.clone(),
                    name: f.name.clone(),
                    artists: f.artists.clone(),
                    applied: self.learned.patches().iter().any(|a| a.slug == f.slug),
                    address: f.address.clone(),
                }),
            },
            size: self.size,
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
        let fork = Command::Encore { row: None, count: 3, when: When::Now };
        assert_eq!(serde_json::from_str::<Command>(&serde_json::to_string(&fork).unwrap()).unwrap(), fork);
        let ban = Command::Track { aim: TrackAim::Row(Some(2)), gesture: TrackGesture::Ban };
        assert_eq!(serde_json::from_str::<Command>(&serde_json::to_string(&ban).unwrap()).unwrap(), ban);
        let repeat = Command::Repeat { on: true };
        assert_eq!(serde_json::from_str::<Command>(&serde_json::to_string(&repeat).unwrap()).unwrap(), repeat);
        let applied = serde_json::to_string(&Applied::Moved { row: 3 }).unwrap();
        assert_eq!(serde_json::from_str::<Applied>(&applied).unwrap(), Applied::Moved { row: 3 });
    }

    #[test]
    fn nothing_plays_while_it_is_looked_up() {
        let mut state = State {
            past: vec![],
            current: None,
            queue: vec![],
            paused: false,
            loading: false,
            repeat: false,
            needle: None,
            branches: vec![],
            gaps: vec![],
            wandering: false,
            rows: vec![],
            branch_rows: vec![],
            journey: Journey { seed: None, forks: 0, artists: 0, comfort: 3, by_album: false, frame: None },
            size: 3,
        };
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

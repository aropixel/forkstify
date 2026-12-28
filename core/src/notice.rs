//! What the session has to say (0033 §4): a code and its parameters, never
//! a sentence. Each interface words them — the terminal in English, the
//! desktop app in the profile's language. Variants arrive with the methods
//! that move into the session.
use crate::engine::Source;

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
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
    SoundRetry {
        why: String,
        #[cfg_attr(feature = "ts", ts(type = "number"))]
        wait_secs: u64,
    },
    /// The session is back; `paused` if the music waits for a gesture.
    SoundBack { paused: bool },
    /// The branches are on screen at all times: there is nothing to peek.
    BranchesAlwaysShown,
    /// An exact Spotify address asked for could not be read.
    UnreadableUri,
    /// A track starts that was asked for by name, outside the branches.
    Playing { source: Source, title: String, artist: String },
    /// What plays has no card: the branches start again from the last
    /// artist the catalog knows.
    OffCatalog,
    /// The sound was stopped; the timeline stays.
    Stopped,
    /// Only what is up next can be moved: the past is a story, the current
    /// track is nailed.
    OnlyQueuedMoves,
    /// Only what is up next can be removed.
    OnlyQueuedRemoves,
    /// A gesture that needs something playing, with nothing playing.
    NothingPlaying,
    /// The artist has no card yet: its own is on its way, or `:generate`.
    NoCardYet { artist: String },
    /// An encore served fewer tracks than asked — `served` of them — and why.
    EncoreShort { served: usize, name: String, why: Short },
    /// A branch number that names nothing on offer.
    ChoiceNotUnderstood,
    /// `fg<n>` on a branch that already has its card.
    GapHasCard { n: usize },
    /// A branch from an artist drew nothing playable.
    NothingToPlayFrom { name: String },
    /// `fw` with no journey to wander from.
    WanderNoJourney,
    /// `fw <artist>`: no such artist in the catalog.
    WanderUnknown { target: String },
    /// `fw <artist>`: nothing of theirs left to play.
    WanderNothingOf { name: String },
    /// `fw`: nowhere far enough — everything near is played.
    WanderNowhere,
    /// The far directions are on offer, aimed at an artist or not.
    Wandering { to: Option<String> },
    /// Other branches; `from_playlist` when a wander was put down.
    Rerolled { from_playlist: bool },
    /// `fu` at the first branch.
    AtSeed,
    /// The artist already has a card: nothing to generate.
    CardExists { name: String },
    /// The artist's card is already being made.
    CardUnderway { name: String },
    /// A card is being made — over an older one, `was`, when regenerated.
    GeneratingCard { name: String, was: Option<String> },
    /// A gesture with nothing under the needle.
    NothingUnderNeedle,
    /// The artist's card is being made: the gesture waits for it.
    CardUnderwayRetry { artist: String },
    /// Off-catalog: nothing to learn about it.
    NothingToLearn { artist: String },
    /// More often.
    TrackLiked { title: String },
    /// The like taken back.
    TrackUnliked { title: String },
    /// Less often — and what became of the track.
    TrackSkipped { title: String, then: Skipped },
    /// Never again.
    TrackBanned { title: String },
    /// Set aside.
    TrackMarked { title: String },
    /// The mark could not be written.
    MarkFailed { why: String },
    /// The artist, more often, at its new weight.
    ArtistMore { artist: String, weight: f32 },
    /// The artist, less often, at its new weight.
    ArtistLess { artist: String, weight: f32 },
    /// The artist, never again, and how many queued tracks went with it.
    ArtistExcluded { artist: String, removed: usize },
    ArtistIncluded { artist: String },
    /// Added to my forkstify (0053).
    ArtistAdded { artist: String },
    ArtistWithdrawn { artist: String },
    /// A card's Spotify id was looked for from its tops, and not found
    /// for sure: its discography cannot be matched until it is set. The
    /// slug, for the app to open its card from the notice.
    SpotifyIdNotFound { name: String, slug: String },
    /// What was pasted is no link nor id of that service.
    IdNotUnderstood { what: String, text: String },
    /// What was pasted for a release is no Spotify album link nor id (0059).
    AlbumIdNotUnderstood { text: String },
    /// What was pasted for a record is no MusicBrainz page of one (0101).
    RecordIdNotUnderstood { text: String },
    /// The record asked for by hand did not go in, and why (0101).
    RecordNotAdded { name: String, why: String },
    /// The release named is not in the artist's discography file.
    ReleaseUnknown { name: String },
    /// An edit of the catalog: written, and committed or not (`why`). The
    /// engine takes it into account at the next launch.
    Edited { summary: String, not_committed: Option<String> },
    /// An edit that did not happen.
    NothingDone { why: String },
    /// The agent was not asked: every liked artist is already tied to
    /// this one, or declined for it.
    NothingToSuggest { name: String },
    /// The agent answered about an artist: `count` new proposals kept.
    Suggested { name: String, count: usize },
    /// The agent could not be asked, or its answer does not read.
    SuggestFailed { name: String, why: String },
    /// Tracks put in the queue — `title` the first — right after what
    /// plays (`next`) or at its end.
    Queued { title: String, count: usize, next: bool },
    /// The learned synced (0017): pulled at start, pushed since — in words.
    Synced { word: String },
    /// A sync that did not go through; it is tried again later.
    SyncFailed { why: String },
    /// A link of mine drawn or changed (0055).
    Linked { from: String, to: String, strength: u8 },
    /// The link between two artists taken away, for me.
    Unlinked { from: String, to: String },
    /// Back to the shared catalog's link between two artists.
    LinkReset { from: String, to: String },
    /// An artist's tops changed, for me (0057): how many added and taken out.
    TopsSet { name: String, added: usize, removed: usize },
    /// Back to the shared catalog's tops for an artist (0057).
    TopsReset { name: String },
    /// A card edited by hand, committed — or not (`why`).
    CardEdited { name: String, not_committed: Option<String> },
    /// A card edited by hand that does not read; nothing committed.
    CardUnreadable { name: String, why: String },
    /// One catalog gesture at a time.
    CatalogBusy,
    /// A catalog gesture under way.
    CatalogWorking { gesture: crate::frontier::CatalogGesture },
    /// `:generate` without a name.
    GenerateUsage,
    /// `:generate` on an artist with a card, without an id to regenerate it.
    CardExistsRegenerate { name: String, asked: String },
    /// A journey starts on a whole album.
    WholeAlbum { name: String },
    /// The Spotify album of a track could not be read.
    AlbumFailed { title: String, why: String },
    /// The Spotify album of a track holds nothing playable.
    AlbumEmpty { title: String },
    /// An artist's discography matched on Spotify, this many tracks.
    DiscographyMatched { name: String, count: usize },
    /// Spotify answered with nothing: the card's Spotify id may be wrong.
    DiscographyNoMatch { name: String },
    /// An artist's albums are on Spotify, and Spotify plays none of their
    /// tracks here.
    NothingPlayable { name: String },
    /// An artist's discography could not be harvested.
    DiscographyFailed { name: String, why: String },
    /// A card could not be generated.
    GenerationFailed { name: String, why: String },
    /// The first vector: the model is downloading.
    ModelDownloading { name: String },
    /// A generated card could not be taken in.
    AdoptFailed { name: String, why: String },
    /// A card generated — over an older one when regenerated — with what it
    /// holds, what it could not do, and whether it had a vector.
    CardGenerated {
        name: String,
        was: Option<String>,
        tops: usize,
        links: usize,
        releases: usize,
        caveats: Vec<String>,
        no_vector: Option<String>,
        learned_dropped: bool,
    },
    /// A gap's card is ready: it is branch `n`.
    CardReadyBranch { name: String, n: usize },
    /// A gap's card is ready, but nothing of it plays yet.
    CardReadyNothing { name: String },
    /// A catalog gesture failed.
    CatalogFailed { gesture: crate::frontier::CatalogGesture, why: String },
    /// The open proposal was updated by the push.
    ProposalUpdated { url: String },
    /// Without `gh`, the comparison page opened in the browser.
    ProposalInBrowser { count: usize, head: String, upstream: String },
    PullRequestOpened { url: String },
    PullRequestFailed { why: String },
    /// The reference came in, in a word.
    CatalogUpdated { word: String },
    /// The catalog could not be read again after the update.
    CatalogNotReloaded { why: String },
    /// An artist's releases written from MusicBrainz, committed.
    ReleasesCommitted { name: String, n: usize },
    /// MusicBrainz keeps no release of the artist: tops only.
    NoReleases { name: String },
    /// MusicBrainz could not be read for the artist's releases.
    ReleasesFailed { name: String, why: String },
    /// Something failed, in its own words.
    Failed { why: String },
    /// The artist, out of the liked.
    ArtistUnliked { artist: String },
    /// A patch applied (0067): its links laid over my catalog — `aside`
    /// of them left out, an end of theirs having no card here.
    PatchApplied { name: String, aside: usize },
    /// A patch taken off: its links gone with it.
    PatchRemoved { name: String },
    /// A patch from an address names artists with no card here: not
    /// applied (0070) — their names.
    PatchMissingCards { name: String, missing: Vec<String> },
    /// A patch moved to a newer version.
    PatchUpdated { name: String, version: u32 },
    /// A patch asked to move on is already at its latest version.
    PatchLatest { name: String },
    /// A patch made here (0071), written in `patches/` at this version —
    /// `only_here` of its artists have a card the reference lacks.
    PatchMade { name: String, version: u32, only_here: usize },
    /// A patch made here, made again: nothing changed, its version stays.
    PatchUnchanged { name: String },
}

/// What a skipped track became.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Skipped {
    /// It was playing: the music moved on.
    MovedOn,
    /// It was still to come: out of the queue.
    Dequeued,
    /// Neither: only measured.
    Measured,
}

/// Why an encore fell short.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Short {
    /// The artist's tail is being harvested: asking again in a moment
    /// serves more.
    TailComing,
    /// The tail could not be harvested.
    TailFailed(String),
    /// The cocoon closes the tail (comfort 5).
    CocoonClosed,
    /// Everything of the artist has played.
    TailExhausted,
}

/// Why a track was passed over.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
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

impl Notice {
    /// A track passed over.
    pub fn skipped(stop: &crate::engine::Stop, why: Skip) -> Notice {
        Notice::Skipped { source: stop.source, title: stop.title.clone(), artist: stop.artist.clone(), why }
    }
}

//! What a screen asks the core (0033 §3, "replies for what is asked"): the
//! home, an artist's card, an album. A question is read-only and answered
//! at once from what the session holds; a discography still being
//! harvested says so, and its arrival is an answer the interface hears
//! (`Answer::Discography`), after which it asks again.

use crate::discography::{find, TailTrack};
use crate::doors::{self, Door};
use crate::engine::Stop;
use crate::session::Session;

/// How long a page read again asks nothing more for a discography that
/// just came to nothing.
const STOPPED_FOR: std::time::Duration = std::time::Duration::from_secs(60);

/// What a screen asks.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Question {
    Home,
    /// The collection, filtered by a folded text ("" for all of it).
    Collection { filter: String },
    /// Every card of the catalog, as "my catalog" lists them.
    Catalog,
    /// What ties the cards to each other, for "my connections"' map.
    Connections,
    /// An artist without a card, as drafted to be looked at.
    Preview { slug: String },
    Artist { slug: String },
    Album { slug: String, title: String },
    /// The engine's numbers, for the settings' page (0050).
    Tuning,
    /// What is proposed for an artist — guessed, or by the agent — as
    /// the map's side panel shows it: the card's part, without what
    /// opening the card sets going (its Spotify id, its tail, its covers).
    Proposals { slug: String },
    /// What "changed by me" can propose to the reference (0056).
    Changes,
    /// The profile listening, for the settings' profile page (0058).
    Profile,
    /// The liked albums, for the header's "albums" entry (0063).
    Albums,
    /// The official patches and those I applied (0067).
    Patches,
    /// A patch looked inside, against my catalog: an official one or one
    /// I applied, by slug.
    Patch { slug: String },
    /// A patch at an address, once `Command::LookAtPatch` fetched it.
    PatchAt { address: String },
    /// What these artists of "my catalog" would make as a patch (0071).
    PatchDraft { slugs: Vec<String> },
    /// What a new version of a patch made here would change.
    PatchRemade { slug: String },
}

/// What the core answers.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Reply {
    Home(Home),
    Collection(Vec<doors::Artist>),
    Catalog(Vec<CatalogRow>),
    Connections(Connections),
    Preview(Preview),
    Artist(ArtistCard),
    /// The card is there, the album is not — said why: matching, its
    /// Spotify id looked for or missing, or not in the discography.
    NoAlbum { why: String, loading: bool },
    Album(AlbumCard),
    /// No such card, or no such album.
    Unknown,
    Tuning(TuningView),
    Proposals(Proposals),
    Changes(crate::fork::Changes),
    Profile(ProfileView),
    Albums(Albums),
    Patches(crate::patch::Patches),
    Patch(crate::patch::Inside),
    PatchDraft(crate::patch::Draft),
    PatchRemade(Vec<crate::patch::InsideLink>),
    /// No patch to show: still being fetched, or why not.
    NoPatch { why: Option<String>, loading: bool },
}

/// The header's "albums" entry (0063): the liked albums; with none, the
/// records already heard whole, else the artists heard the most and
/// their records — the empty list's two ideas Joel kept (2026-12-12).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Albums {
    pub liked: Vec<AlbumRow>,
    /// No album liked: the records heard whole twice or more, the most
    /// heard first.
    pub heard: Vec<AlbumRow>,
    /// No album liked, none heard whole: the artists heard the most.
    pub artists: Vec<ArtistAlbums>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ArtistAlbums {
    pub slug: String,
    pub artist: String,
    pub albums: Vec<AlbumRow>,
}

/// An album as the "albums" entry lists it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AlbumRow {
    pub slug: String,
    pub artist: String,
    pub title: String,
    pub year: Option<u16>,
    pub cover: Option<String>,
    pub liked: bool,
    /// Heard whole: the album's own count, or what its tracks' plays say,
    /// whichever is more.
    pub whole: u32,
    /// Days since it was last heard, whole or in part.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub days: Option<i64>,
    /// Its tracks, to start it; empty when the discography does not hold
    /// it (yet): the album card opens instead.
    pub tracks: Vec<(String, Option<String>)>,
    /// Its weight in "let forkstify pick one", at this comfort: how
    /// familiar it is, by the dial, and stepped back when heard lately.
    pub weight: f32,
}

/// The profile page (0058): who listens, where the catalog lives, how
/// it syncs, what is mine — and the app's language.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ProfileView {
    pub name: String,
    /// Every profile of this machine (0034).
    pub profiles: Vec<String>,
    pub config_dir: String,
    pub data_dir: String,
    pub state_dir: String,
    pub catalog_dir: String,
    /// `git` or `hub` (0037).
    pub store: String,
    /// git: my fork (`origin`) and the reference (`upstream`).
    pub origin: Option<String>,
    pub upstream: Option<String>,
    /// The hub's address, with the hub store.
    pub hub: Option<String>,
    pub added: usize,
    pub to_discover: usize,
    pub excluded: usize,
    pub my_links: usize,
    pub my_tops: usize,
    /// The last word of the sync, and the last time it went through.
    pub sync: Option<crate::session::SyncSeen>,
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub synced_at: Option<u64>,
    /// The reference's changes not taken in yet, as last fetched — git
    /// store, a fork only.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub behind: Option<usize>,
    /// The last time they were taken in.
    pub updated: Option<String>,
    /// Cards changed on both sides: mine kept, the reference's aside.
    pub aside: Vec<String>,
    /// The Spotify device this profile is (0034).
    pub device: String,
    pub language: String,
    pub languages: Vec<String>,
}

/// What is proposed for an artist and waits, kept or dismissed.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Proposals {
    pub slug: String,
    pub guessed: Vec<Guess>,
    pub proposed: Vec<Proposed>,
    /// The agent is being asked about this artist right now.
    pub asking: bool,
    /// An agent can be asked: Claude Code is on the `PATH`.
    pub agent: bool,
}

/// The engine's numbers three ways (0050): as the file holds them, as
/// they are by default, as the engine runs with them since launch.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TuningView {
    pub file: crate::config::Tuning,
    pub defaults: crate::config::Tuning,
    pub in_force: crate::config::Tuning,
}

/// The home (0061): the journey to resume, five doors, the map's weights.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Home {
    pub resume: Option<Resume>,
    /// The app's five doors (0061), in the order the dial decides; the
    /// artist of the journey to resume is not among them.
    pub doors: Vec<Door>,
    /// The map's artists — the added ones (0053) — and the weight each has
    /// in a draw at this comfort (`Comfort::favours`): what the home's map
    /// fades by and "let forkstify pick" draws from (0061, 0054).
    pub pool: Vec<Weighed>,
    /// The last journeys started here, the most recent first: the empty
    /// listening screen's "start again from" (2026-12-19).
    pub recent: Vec<RecentStart>,
}

/// A journey started here, to start again from.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct RecentStart {
    pub slug: String,
    pub name: String,
    pub tags: Vec<String>,
    pub cover: Option<String>,
    /// Seconds since 1970.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub at: i64,
    /// Tracks it played through.
    pub tracks: u32,
}

/// An artist and its weight in a draw.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Weighed {
    pub slug: String,
    pub weight: f32,
}

/// The saved journey, as the home offers it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Resume {
    pub artist: String,
    pub title: String,
    /// Where it stopped: the number of the track, from 1.
    pub at: usize,
    pub total: usize,
    /// When it was paused, in seconds since 1970; `None` for a journey
    /// kept before 0061. The next fork is after the last of `total`.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub paused: Option<i64>,
    /// What it stopped on, and what came next.
    pub stops: Vec<Stop>,
}

/// An artist without a card, before it is kept (Joel, 2026-12-04): what
/// the card would say, its tracks to listen to, and who in the catalog
/// points at it. Drafted in the background; until then, only the names.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Preview {
    pub slug: String,
    pub name: String,
    /// The draft is being made.
    pub drafting: bool,
    /// Drafted: what the card would hold.
    pub ready: bool,
    pub failed: Option<String>,
    pub tags: Vec<String>,
    pub description: Option<String>,
    pub begin: Option<String>,
    pub origin: Option<String>,
    pub tops: Vec<Top>,
    /// What MusicBrainz says it released, newest first.
    pub releases: Vec<PreviewRelease>,
    /// Its own links, as the card would carry them.
    pub links: Vec<LinkRow>,
    /// The cards that point at it.
    pub pointed: Vec<Pointer>,
    /// What the sources could not give.
    pub caveats: Vec<String>,
    /// Excluded (0052): out of this listener's forkstify.
    pub excluded: bool,
    /// Who the draft says it is.
    pub mbid: Option<String>,
    pub spotify: Option<String>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PreviewRelease {
    pub title: String,
    pub year: Option<u16>,
    /// `album`, `ep` or `single`.
    pub kind: String,
}

/// A card of the catalog that links to the artist previewed.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Pointer {
    pub slug: String,
    pub name: String,
    pub kind: String,
    pub proximity: u8,
    pub note: Option<String>,
}

/// The map of "my connections" (mockup "My catalog · connections map"):
/// every link and connection between two cards of the catalog, as written
/// — in `from`'s card — and the types a new one can take.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Connections {
    pub edges: Vec<Edge>,
    pub kinds: Vec<Kind>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub kind: String,
    pub proximity: u8,
    pub note: Option<String>,
    /// Mine (0055): drawn or changed by me, never proposed.
    pub mine: bool,
    /// Mine, its why's tokens.
    pub why: Vec<String>,
    /// Mine over one the cards held: it can go back to the shared
    /// catalog's.
    pub replaced: bool,
    /// The applied patch that laid it, by name (0067): the map draws it
    /// in long dashes.
    pub patch: Option<String>,
}

/// The ties a row of "my catalog" shows; the rest is a count.
const SHOWN_TIES: usize = 3;

/// One card in "my catalog" (mockup "My catalog A · list"): who, how
/// well known, what ties it to the rest, and whether it is the reference's.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct CatalogRow {
    pub slug: String,
    pub name: String,
    pub tags: Vec<String>,
    /// A cover of theirs, from the discography already matched — none
    /// fetched for the list.
    pub cover: Option<String>,
    /// Familiarity, 0–5.
    pub familiarity: u8,
    /// Days since it last played, if it ever did.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub days: Option<i64>,
    pub liked: bool,
    /// Excluded (0052): the map and the catalog list leave it out unless
    /// asked.
    pub excluded: bool,
    /// In my forkstify (0053): the map and the list show only these by
    /// default; neither added nor excluded is "to discover".
    pub added: bool,
    /// Beyond the horizon (0087): neither added nor excluded, more than two
    /// links from my forkstify — not "to discover", never proposed, still
    /// found by the search.
    pub beyond: bool,
    /// The first artists it is tied to, either way: the connections
    /// (yours) first, then the links, closest first.
    pub ties: Vec<Tie>,
    /// How many it is tied to in all.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub tied: usize,
    /// `"added"` or `"edited"` here, beyond the reference; `None` when it
    /// is the reference's as is.
    pub changed: Option<String>,
    /// The date of the last update of the catalog, when that update
    /// brought this card: "new" while it is still to discover.
    pub arrived: Option<String>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Tie {
    pub slug: String,
    pub name: String,
    pub kind: String,
    /// A connection, yours only — not a link of the card.
    pub mine: bool,
    pub cover: Option<String>,
}

/// An artist's card, as the card "C" shows it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ArtistCard {
    pub slug: String,
    pub name: String,
    /// The name in its own script, when `name` is its Latin one (0090).
    pub original: Option<String>,
    pub tags: Vec<String>,
    pub description: Option<String>,
    pub begin: Option<String>,
    pub origin: Option<String>,
    pub liked: bool,
    /// Excluded (0052): out of this listener's forkstify.
    pub excluded: bool,
    /// Added to it (0053); neither added nor excluded is "to discover".
    pub added: bool,
    /// Familiarity, 0–5.
    pub familiarity: u8,
    pub tops: Vec<Top>,
    /// I changed its tops (0057): "back to the shared catalog's" is offered.
    pub tops_changed: bool,
    /// Every artist it is linked to, either way, one row each: the shared
    /// catalog's links, and mine over them (0055).
    pub links: Vec<LinkRow>,
    /// The releases, newest first.
    pub releases: Vec<Release>,
    /// The releases with no Spotify album, newest first: they do not
    /// play (0059).
    pub unmatched: Vec<Unmatched>,
    /// The discography is still being harvested.
    pub loading: bool,
    /// "Guessed for you": the nearest cards in the vectors that nothing
    /// links yet, nor was dismissed — closest first.
    pub guessed: Vec<Guess>,
    /// The link types a card is written with, and the closeness each
    /// has by default (`catalog.toml`), closest first.
    pub kinds: Vec<Kind>,
    /// What the agent proposed for this artist and still waits — asked
    /// for on demand, never when the card is shown.
    pub proposed: Vec<Proposed>,
    /// The agent is being asked about this artist right now.
    pub asking: bool,
    /// An agent can be asked: Claude Code is on the `PATH`.
    pub agent: bool,
    /// Who the card is: its MusicBrainz and Spotify ids.
    pub mbid: Option<String>,
    pub spotify: Option<String>,
    /// Its missing Spotify id is being looked for.
    pub seeking_spotify: bool,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Proposed {
    pub slug: String,
    pub name: String,
    /// `similar`, `scene` or `influence`: a reading, never a fact.
    pub kind: String,
    pub proximity: u8,
    /// Where the agent would put it: `"card"` or `"connection"`.
    pub lean: String,
    /// Its one sentence on what the two share.
    pub reason: String,
    /// A cover of theirs, for the card's map: see `artist_cover`.
    pub cover: Option<String>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Guess {
    pub slug: String,
    pub name: String,
    /// The cosine of the two vectors, 0 to 1.
    pub closeness: f32,
    /// The genre tags the two cards share — the readable half of why.
    pub shared: Vec<String>,
    /// A cover of theirs, for the card's map: see `artist_cover`.
    pub cover: Option<String>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Kind {
    pub kind: String,
    pub proximity: u8,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Top {
    pub title: String,
    pub album: Option<String>,
    pub cover: Option<String>,
    pub uri: Option<String>,
    pub liked: bool,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct LinkRow {
    pub kind: String,
    /// The other artist's slug, and their name when they have a card.
    pub to: String,
    pub name: String,
    pub carded: bool,
    /// A cover of theirs, for the card's map: see `artist_cover`.
    pub cover: Option<String>,
    /// Its strength, 1–5.
    pub proximity: u8,
    /// The card's note, for a link of the cards.
    pub note: Option<String>,
    /// Mine (0055): drawn or changed by me, never proposed.
    pub mine: bool,
    /// Mine, its why's tokens.
    pub why: Vec<String>,
    /// Mine over one the cards held: it can go back to the shared
    /// catalog's.
    pub replaced: bool,
}

/// One release, as a tile.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Release {
    pub title: String,
    pub year: Option<u16>,
    pub single: bool,
    pub cover: Option<String>,
    pub tracks: usize,
    pub tops: usize,
    pub liked: usize,
    pub plays: u32,
}

/// A release of the discography no Spotify album was matched to: it does
/// not play, and shows after the others with a way to paste its album
/// (0059).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Unmatched {
    /// The release group's MBID, the target of `SetReleaseAlbum`.
    pub mbid: String,
    pub title: String,
    pub year: Option<u16>,
    pub single: bool,
    /// The album the file names for it, when it holds one that did not
    /// play.
    pub spotify: Option<String>,
}

/// An album, as the album card shows it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AlbumCard {
    pub slug: String,
    pub artist: String,
    pub release: Release,
    pub tracks: Vec<AlbumTrack>,
    /// Its tracks Spotify does not play in this country: shown in their
    /// place, never played.
    pub blocked: Vec<BlockedTrack>,
    /// The artist's other releases, newest first.
    pub others: Vec<Release>,
    /// The releases with no Spotify album, newest first (0059).
    pub unmatched: Vec<Unmatched>,
    /// The album's own like (0063), apart from its tracks'.
    pub liked: bool,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AlbumTrack {
    pub title: String,
    /// The exact string of the card when this track is a top there — the
    /// one a removal targets.
    pub card_top: Option<String>,
    pub disc: u32,
    pub number: u32,
    pub duration_ms: u32,
    pub uri: Option<String>,
    pub liked: bool,
    pub banned: bool,
    pub plays: u32,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct BlockedTrack {
    pub title: String,
    pub disc: u32,
    pub number: u32,
    pub duration_ms: u32,
}

impl Session {
    /// What the names index adds to a filter's rows (0088), one row per
    /// MBID, an excluded artist left out (0052): a card its name missed —
    /// "molchat doma" for the card named Молчат Дома, found by an alias —,
    /// then the artists without a card.
    fn indexed(&self, index: &crate::names::Index, filter: &str, rows: &[doors::Artist]) -> Vec<doors::Artist> {
        let carded: std::collections::HashMap<&str, &str> =
            self.catalog.cards.iter().filter_map(|(slug, c)| c.mbid.as_deref().map(|m| (m, slug.as_str()))).collect();
        let matching = index.artists_matching(filter, 12);
        let mut found: Vec<doors::Artist> = matching
            .iter()
            .filter_map(|entry| carded.get(entry.mbid.as_str()))
            .filter(|slug| !rows.iter().any(|r| r.slug.as_deref() == Some(**slug)) && !self.learned.is_excluded(slug))
            .map(|slug| {
                let card = &self.catalog.cards[*slug];
                doors::Artist {
                    slug: Some(slug.to_string()),
                    key: slug.to_string(),
                    name: card.name.clone(),
                    familiarity: (self.learned.familiarity01(slug, &card.name) * 5.0).round() as u8,
                    days: self.learned.days_since(slug),
                    added: self.learned.is_added(slug, &card.name),
                    mbid: None,
                    about: None,
                }
            })
            .collect();
        let without: Vec<doors::Artist> = matching
            .into_iter()
            .filter(|entry| !carded.contains_key(entry.mbid.as_str()))
            .map(|entry| (entry, crate::generate::slugify(&entry.name)))
            .filter(|(_, key)| !self.catalog.cards.contains_key(key) && !self.learned.is_excluded(key) && !rows.iter().any(|r| r.slug.is_none() && &r.key == key))
            .take(6)
            .map(|(entry, key)| doors::Artist {
                slug: None,
                key,
                name: entry.name.clone(),
                familiarity: 0,
                days: None,
                added: false,
                mbid: Some(entry.mbid.clone()),
                about: Some(entry.about()).filter(|a| !a.is_empty()),
            })
            .collect();
        found.extend(without);
        found
    }

    /// Answer a screen's question (0033 §3).
    pub fn ask(&mut self, question: Question) -> Reply {
        match question {
            Question::Home => Reply::Home(self.home()),
            Question::Collection { filter } => {
                let mut rows = doors::collection(&self.catalog, &self.learned, doors::Order::Familiarity, false, &filter);
                if let Some(index) = crate::names::current() {
                    rows.truncate(10);
                    rows.extend(self.indexed(&index, &filter, &rows));
                }
                Reply::Collection(rows)
            }
            Question::Catalog => Reply::Catalog(self.my_catalog()),
            Question::Preview { slug } => {
                if self.catalog.cards.contains_key(&slug) {
                    Reply::Unknown
                } else {
                    Reply::Preview(self.preview_of(&slug))
                }
            }
            Question::Connections => Reply::Connections(Connections { edges: self.edges(), kinds: self.kinds() }),
            Question::Artist { slug } => self.artist_card(&slug).map_or(Reply::Unknown, Reply::Artist),
            Question::Album { slug, title } => match self.album_card(&slug, &title) {
                Some(album) => Reply::Album(album),
                None => self.no_album(&slug),
            },
            Question::Proposals { slug } => {
                if !self.catalog.cards.contains_key(&slug) {
                    return Reply::Unknown;
                }
                let proposed = self.proposed(&slug);
                let guessed = self.guesses(&slug).into_iter().filter(|g| !proposed.iter().any(|p| p.slug == g.slug)).collect();
                Reply::Proposals(Proposals {
                    asking: self.suggesting.contains(&slug),
                    agent: crate::suggest::agent_on_path(),
                    slug,
                    guessed,
                    proposed,
                })
            }
            Question::Changes => Reply::Changes(crate::fork::changes(&self.catalog_dir)),
            Question::Profile => Reply::Profile(self.profile_view()),
            Question::Albums => Reply::Albums(self.albums_page()),
            Question::Patches => Reply::Patches(self.patches_page()),
            Question::Patch { slug } => self.patch_inside(&slug).map_or(Reply::Unknown, Reply::Patch),
            Question::PatchAt { address } => self.patch_at(&address),
            Question::PatchDraft { slugs } => self.patch_draft(&slugs).map_or(Reply::Unknown, Reply::PatchDraft),
            Question::PatchRemade { slug } => self.patch_remade(&slug).map_or(Reply::Unknown, Reply::PatchRemade),
            Question::Tuning => Reply::Tuning(TuningView {
                file: crate::config::tuning_on_disk(),
                defaults: crate::config::Tuning::default(),
                in_force: (*crate::config::tuning()).clone(),
            }),
        }
    }

    /// "My catalog": every card, by name; the list sorts and filters it.
    fn profile_view(&self) -> ProfileView {
        let rows = self.my_catalog();
        let excluded = rows.iter().filter(|r| r.excluded).count();
        let added = rows.iter().filter(|r| !r.excluded && r.added).count();
        let (my_links, my_tops) = self.learned.mine_counted();
        let hub = crate::store::is_hub();
        let dir = &self.catalog_dir;
        let (sync, synced_at) = self.sync_seen();
        ProfileView {
            name: crate::profile::active(),
            profiles: crate::profile::list(),
            config_dir: crate::profile::config_dir().display().to_string(),
            data_dir: crate::profile::data_dir().display().to_string(),
            state_dir: crate::profile::state_dir().display().to_string(),
            catalog_dir: dir.display().to_string(),
            store: if hub { "hub" } else { "git" }.to_string(),
            origin: if hub { None } else { crate::git::remote_url(dir, "origin") },
            upstream: if hub { None } else { crate::git::remote_url(dir, "upstream") },
            hub: hub.then(|| crate::config::Config::load().catalog.hub).filter(|s| !s.is_empty()),
            added,
            to_discover: rows.iter().filter(|r| !r.excluded && !r.added && !r.beyond).count(),
            excluded,
            my_links,
            my_tops,
            sync,
            synced_at,
            behind: crate::fork::behind(dir),
            updated: crate::fork::last_updated(),
            aside: crate::fork::aside(),
            device: crate::sound::device_name(),
            language: crate::config::language(),
            languages: crate::config::LANGUAGES.iter().map(|l| l.to_string()).collect(),
        }
    }

    /// A cover to show an artist by, there being no portrait: a top's
    /// album first, the record they are known by, else any of theirs
    /// already read; none before their discography is.
    pub(crate) fn artist_cover(&self, slug: &str) -> Option<String> {
        let tail = self.tail.of(slug);
        let card = self.catalog.cards.get(slug)?;
        if tail.is_empty() {
            return None;
        }
        // `find` for each top, the tail's titles normalized once: a full
        // list asks this for thousands of artists
        let keys: Vec<String> = tail.iter().map(|t| crate::discography::normalize(&t.title)).collect();
        card.tops
            .iter()
            .find_map(|title| {
                let wanted = crate::discography::normalize(title);
                let matching: Vec<TailTrack> =
                    tail.iter().zip(&keys).filter(|(_, k)| **k == wanted).map(|(t, _)| t.clone()).collect();
                find(&matching, title).and_then(|t| t.cover.clone())
            })
            .or_else(|| tail.iter().find_map(|t| t.cover.clone()))
    }

    fn my_catalog(&self) -> Vec<CatalogRow> {
        // each artist's cover found once, though it shows on its row and
        // beside the artists tied to it
        let covers: std::collections::HashMap<&str, Option<String>> =
            self.catalog.cards.keys().map(|slug| (slug.as_str(), self.artist_cover(slug))).collect();
        let cover = |slug: &str| covers.get(slug).cloned().flatten();
        // the ties, either way, one per other artist: what this card says
        // of them wins over what theirs says of it
        let mut ties: std::collections::HashMap<&str, Vec<(&str, &crate::catalog::Link)>> = std::collections::HashMap::new();
        for (slug, card) in &self.catalog.cards {
            for link in &card.links {
                ties.entry(slug.as_str()).or_default().push((link.to.as_str(), link));
                if self.catalog.cards.contains_key(&link.to) {
                    ties.entry(link.to.as_str()).or_default().push((slug.as_str(), link));
                }
            }
        }
        let changed = crate::fork::changed_cards(&self.catalog_dir);
        let arrivals = crate::fork::arrivals();
        let mut rows: Vec<CatalogRow> = self
            .catalog
            .cards
            .iter()
            .map(|(slug, card)| {
                let mut seen = std::collections::HashSet::new();
                let mut tied: Vec<(u8, Tie)> = ties
                    .get(slug.as_str())
                    .map(|v| v.as_slice())
                    .unwrap_or_default()
                    .iter()
                    .filter(|(other, _)| *other != slug && !self.learned.is_excluded(other) && seen.insert(*other))
                    .map(|(other, link)| {
                        let mine = link.mine;
                        let tie = Tie {
                            slug: other.to_string(),
                            name: self.catalog.cards.get(*other).map_or(other.to_string(), |c| c.name.clone()),
                            kind: link.kind.clone(),
                            mine,
                            cover: None,
                        };
                        (self.catalog.proximity(link), tie)
                    })
                    .collect();
                tied.sort_by(|a, b| b.1.mine.cmp(&a.1.mine).then(b.0.cmp(&a.0)).then(a.1.name.cmp(&b.1.name)));
                let count = tied.len();
                CatalogRow {
                    slug: slug.clone(),
                    name: card.name.clone(),
                    tags: card.tags.clone(),
                    cover: cover(slug),
                    familiarity: (self.learned.familiarity01(slug, &card.name) * 5.0).round() as u8,
                    days: self.learned.days_since(slug),
                    liked: self.learned.liked(slug, &card.name),
                    excluded: self.learned.is_excluded(slug),
                    added: self.learned.is_added(slug, &card.name),
                    beyond: crate::horizon::beyond(&self.catalog, slug) && !self.learned.is_added(slug, &card.name) && !self.learned.is_excluded(slug),
                    ties: tied.into_iter().take(SHOWN_TIES).map(|(_, tie)| Tie { cover: cover(&tie.slug), ..tie }).collect(),
                    tied: count,
                    changed: changed.get(slug).map(|added| if *added { "added" } else { "edited" }.to_string()),
                    arrived: arrivals.slugs.contains(slug).then(|| arrivals.date.clone()),
                }
            })
            .collect();
        rows.sort_by_key(|row| crate::generate::fold_text(&row.name));
        rows
    }

    fn preview_of(&mut self, slug: &str) -> Preview {
        let pointed: Vec<Pointer> = self
            .catalog
            .cards
            .iter()
            .flat_map(|(from, card)| {
                card.links.iter().filter(|l| l.to == slug).map(|link| Pointer {
                    slug: from.clone(),
                    name: card.name.clone(),
                    kind: link.kind.clone(),
                    proximity: self.catalog.proximity(link),
                    note: link.note.clone(),
                })
            })
            .collect();
        let mut preview = Preview {
            slug: slug.to_string(),
            name: crate::generate::pretty(slug),
            drafting: self.previewing.contains(slug),
            ready: false,
            failed: None,
            tags: Vec::new(),
            description: None,
            begin: None,
            origin: None,
            tops: Vec::new(),
            releases: Vec::new(),
            links: Vec::new(),
            pointed,
            caveats: Vec::new(),
            excluded: self.learned.is_excluded(slug),
            mbid: None,
            spotify: None,
        };
        let draft = match self.previews.get(slug) {
            None => return preview,
            Some(Err(why)) => {
                preview.failed = Some(why.clone());
                return preview;
            }
            Some(Ok(draft)) => draft,
        };
        let Ok(card) = toml::from_str::<crate::catalog::Card>(&draft.toml) else {
            preview.failed = Some("the draft could not be read".to_string());
            return preview;
        };
        let mut releases: Vec<PreviewRelease> = draft
            .discography
            .as_ref()
            .map(|d| {
                d.releases
                    .iter()
                    .map(|r| PreviewRelease { title: r.title.clone(), year: r.date.get(..4).and_then(|y| y.parse().ok()), kind: r.kind.clone() })
                    .collect()
            })
            .unwrap_or_default();
        releases.sort_by(|a, b| b.year.cmp(&a.year));
        preview.caveats = draft.caveats.clone();
        let name = card.name.clone();
        // the tops, to listen to: their covers and addresses asked as a
        // card's are, and the page asks again when they come
        self.want_art(card.tops.iter().map(|t| (slug.to_string(), t.clone(), name.clone(), None)).collect());
        preview.tops = card
            .tops
            .iter()
            .map(|title| {
                let uri = self.known.get(&(title.clone(), name.clone())).cloned();
                let art = self.art_of(title, &name, uri.as_ref());
                Top {
                    title: title.clone(),
                    album: art.map(|a| a.album.clone()),
                    cover: art.and_then(|a| a.cover.clone()),
                    uri,
                    liked: false,
                }
            })
            .collect();
        preview.links = card
            .links
            .iter()
            .map(|link| LinkRow {
                kind: link.kind.clone(),
                to: link.to.clone(),
                name: self.catalog.cards.get(&link.to).map_or(link.to.clone(), |c| c.name.clone()),
                carded: self.catalog.cards.contains_key(&link.to),
                cover: self.artist_cover(&link.to),
                proximity: self.catalog.proximity(link),
                note: link.note.clone(),
                mine: false,
                why: Vec::new(),
                replaced: false,
            })
            .collect();
        preview.name = name;
        preview.tags = card.tags.clone();
        preview.description = card.description.clone();
        preview.begin = card.begin.clone();
        preview.origin = card.origin.clone();
        preview.releases = releases;
        preview.mbid = card.mbid.clone();
        preview.spotify = card.spotify.clone();
        preview.ready = true;
        preview
    }

    /// Every tie between two cards, as written: a link to an artist
    /// without a card has no place on the map.
    fn edges(&self) -> Vec<Edge> {
        let mut edges: Vec<Edge> = self
            .catalog
            .cards
            .iter()
            .flat_map(|(slug, card)| {
                card.links.iter().filter(|l| l.to != *slug && self.catalog.cards.contains_key(&l.to)).map(|link| Edge {
                    from: slug.clone(),
                    to: link.to.clone(),
                    kind: link.kind.clone(),
                    proximity: self.catalog.proximity(link),
                    note: (!link.mine).then(|| link.note.clone()).flatten(),
                    mine: link.mine,
                    why: self.why_of(slug, &link.to, link),
                    replaced: link.mine && self.catalog.replaced.contains(&crate::catalog::pair(slug, &link.to)),
                    patch: link.patch.clone(),
                })
            })
            .collect();
        edges.sort_by(|a, b| a.from.cmp(&b.from).then(a.to.cmp(&b.to)));
        edges
    }

    /// The why of a link of mine, as tokens.
    fn why_of(&self, from: &str, to: &str, link: &crate::catalog::Link) -> Vec<String> {
        if !link.mine {
            return Vec::new();
        }
        self.learned.link_between(from, to).map(|(_, _, l)| l.why.clone()).unwrap_or_default()
    }

    /// The map's artists and their weights at this comfort (0061).
    pub fn home_pool(&self) -> Vec<Weighed> {
        let mut pool: Vec<Weighed> = self
            .catalog
            .cards
            .iter()
            .filter(|(slug, card)| self.learned.is_added(slug, &card.name))
            .map(|(slug, card)| Weighed { slug: slug.clone(), weight: self.comfort.favours(self.learned.familiarity01(slug, &card.name)) })
            .collect();
        pool.sort_by(|a, b| a.slug.cmp(&b.slug));
        pool
    }

    fn home(&mut self) -> Home {
        let resume = crate::journey::recall().and_then(|saved| {
            let current = saved.current.clone()?;
            let mut stops = vec![current];
            stops.extend(saved.queue.iter().take(3).cloned());
            Some(Resume {
                artist: saved.name.clone(),
                title: saved.title.clone(),
                at: saved.past.len() + 1,
                total: saved.past.len() + 1 + saved.queue.len(),
                paused: saved.paused,
                stops,
            })
        });
        let leave_out = resume.as_ref().and_then(|r| r.stops.first()).map(|stop| stop.slug.clone());
        let doors = doors::five(&self.catalog, &self.learned, self.comfort, self.doors_draw, leave_out.as_deref());
        let pool = self.home_pool();
        let recent = crate::journey::starts()
            .into_iter()
            .filter(|s| !self.learned.is_excluded(&s.slug))
            .filter_map(|s| {
                let card = self.catalog.cards.get(&s.slug)?;
                Some(RecentStart {
                    name: card.name.clone(),
                    tags: card.tags.iter().take(2).cloned().collect(),
                    cover: self.artist_cover(&s.slug),
                    slug: s.slug,
                    at: s.at,
                    tracks: s.tracks,
                })
            })
            .take(3)
            .collect();
        Home { resume, doors, pool, recent }
    }

    /// The tail of a card, harvested if it is not there yet: the card
    /// opens on what is known, the discography comes behind.
    fn tail_for(&mut self, slug: &str) -> bool {
        if self.tail.has(slug) && !self.tail.dated(slug) {
            self.forget_tail(slug);
        }
        if self.tail.has(slug) && self.tail.fresh(slug) {
            return false;
        }
        // it just came to nothing: a page read again asks no more for a
        // minute, the listener's own "fetch it again" does
        if self.stopped.get(slug).is_some_and(|at| at.elapsed() < STOPPED_FOR) {
            return self.releasing.contains(slug) || (self.harvesting.contains_key(slug) && !self.tail.has(slug));
        }
        match self.harvest(slug, true) {
            Ok(known) => !known,
            Err(_) => self.releasing.contains(slug),
        }
    }

    /// The "albums" entry (0063). Read from the discographies already
    /// matched: a question harvests nothing.
    fn albums_page(&self) -> Albums {
        let liked: Vec<AlbumRow> = self
            .learned
            .liked_albums_all()
            .into_iter()
            .filter(|(slug, _)| self.catalog.cards.contains_key(slug) && !self.learned.is_excluded(slug))
            .map(|(slug, title)| self.album_row(&slug, &title))
            .collect();
        let mut page = Albums { liked, heard: Vec::new(), artists: Vec::new() };
        if !page.liked.is_empty() {
            return page;
        }
        let mut artists: Vec<(String, f64)> = self
            .learned
            .heard_artists()
            .into_iter()
            .filter(|(slug, _)| self.catalog.cards.contains_key(slug) && !crate::albums::of(&self.tail, slug).is_empty())
            .collect();
        artists.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        let mut heard: Vec<AlbumRow> = artists
            .iter()
            .flat_map(|(slug, _)| crate::albums::of(&self.tail, slug).into_iter().map(move |a| (slug.clone(), a.title)))
            .map(|(slug, title)| self.album_row(&slug, &title))
            .filter(|row| row.whole >= 2)
            .collect();
        heard.sort_by(|a, b| b.whole.cmp(&a.whole).then(a.days.cmp(&b.days)));
        heard.truncate(12);
        page.heard = heard;
        if page.heard.is_empty() {
            page.artists = artists
                .iter()
                .take(3)
                .map(|(slug, _)| {
                    let mut albums: Vec<AlbumRow> =
                        crate::albums::of(&self.tail, slug).iter().map(|a| self.album_row(slug, &a.title)).collect();
                    albums.sort_by(|a, b| b.whole.cmp(&a.whole).then(b.year.cmp(&a.year)));
                    albums.truncate(6);
                    ArtistAlbums { slug: slug.clone(), artist: self.catalog.cards[slug].name.clone(), albums }
                })
                .collect();
        }
        page
    }

    /// One album of the "albums" entry. Its tracks' plays count only on
    /// the record each track plays from (`tail_track`): the Broadway cast
    /// recording is not heard whole for *Jagged Little Pill*'s songs.
    fn album_row(&self, slug: &str, title: &str) -> AlbumRow {
        let name = self.catalog.cards.get(slug).map(|c| c.name.clone()).unwrap_or_default();
        let album = crate::albums::of(&self.tail, slug).into_iter().find(|a| a.title == title);
        let table = self.learned.track_table(slug);
        let (mut plays, mut days): (Vec<f64>, Option<i64>) = (Vec::new(), None);
        for track in album.iter().flat_map(|a| &a.tracks) {
            let key = crate::discography::normalize(&track.title);
            let here = self.tail_track(slug, &track.title).is_some_and(|t| t.album == title);
            let mut sum = 0.0;
            for (_, p, d, ..) in table.iter().filter(|(t, ..)| crate::discography::normalize(t) == key) {
                if here {
                    sum += p;
                    if *p > 0.0 {
                        days = match (days, d) {
                            (Some(a), Some(b)) => Some(a.min(*b)),
                            (a, b) => a.or(*b),
                        };
                    }
                }
            }
            plays.push(sum);
        }
        let (own, own_days) = self.learned.album_stats(slug, title);
        let whole = own.max(crate::albums::whole(plays, crate::config::tuning().album_heard_share)).round() as u32;
        let days = match (days, own_days) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        let first = album.as_ref().and_then(|a| a.tracks.first());
        AlbumRow {
            slug: slug.to_string(),
            artist: name.clone(),
            title: title.to_string(),
            year: first.and_then(|t| t.released.get(..4)).and_then(|y| y.parse().ok()),
            cover: album.as_ref().and_then(|a| a.tracks.iter().find_map(|t| t.cover.clone())),
            liked: self.learned.album_liked(slug, title),
            whole,
            days,
            tracks: album.iter().flat_map(|a| &a.tracks).map(|t| (t.title.clone(), Some(t.uri.clone()))).collect(),
            weight: self.comfort.favours(self.learned.album_familiarity01(slug, &name, title))
                * self.learned.album_freshness(slug, title),
        }
    }

    fn releases_of(&self, slug: &str) -> Vec<Release> {
        let card = &self.catalog.cards[slug];
        let screen = crate::explore::Explore::open(slug, card, self.tail.of(slug), &self.learned, None);
        let tail = self.tail.of(slug);
        let mut releases: Vec<Release> = screen
            .albums
            .iter()
            .filter(|album| !album.orphan)
            .map(|album| Release {
                title: album.title.clone(),
                year: album.year,
                single: album.single,
                cover: tail.iter().find(|t| t.album == album.title).and_then(|t| t.cover.clone()),
                tracks: album.tracks.len(),
                tops: album.tops(),
                liked: album.liked(),
                plays: album.plays().round() as u32,
            })
            .collect();
        // newest first, albums ahead of singles of the same year
        releases.sort_by(|a, b| b.year.cmp(&a.year).then(a.single.cmp(&b.single)));
        releases
    }

    /// The releases of the file the match left without an album — known
    /// only once a match is there and none runs: before, every release
    /// would look unmatched. A matched release's tracks carry its title
    /// and kind (`discography::tail_of`).
    fn unmatched_of(&self, slug: &str) -> Vec<Unmatched> {
        if !self.tail.has(slug) || self.harvesting.contains_key(slug) {
            return Vec::new();
        }
        unmatched(crate::releases::read(&self.catalog_dir, slug).unwrap_or_default(), self.tail.of(slug))
    }

    fn artist_card(&mut self, slug: &str) -> Option<ArtistCard> {
        self.catalog.cards.get(slug)?;
        // a card born without a Spotify id (MusicBrainz links none) gets
        // one looked for as soon as it is opened: its albums need it
        self.seek_spotify(slug);
        // MusicBrainz asked again counts as loading too: the old tail is
        // still fresh meanwhile
        let loading = self.tail_for(slug) || self.releasing.contains(slug);
        let card = &self.catalog.cards[slug];
        let wanted = card.tops.iter().map(|t| (slug.to_string(), t.clone(), card.name.clone(), None)).collect();
        self.want_art(wanted);
        let card = &self.catalog.cards[slug];
        let tops = card
            .tops
            .iter()
            .map(|title| {
                // the recording that plays: on a liked album first (0062)
                let found = self.tail_track(slug, title);
                let uri = found.map(|t| t.uri.clone());
                let art = self.art_of(title, &card.name, uri.as_ref());
                Top {
                    title: title.clone(),
                    album: found.map(|t| t.album.clone()).or_else(|| art.map(|a| a.album.clone())),
                    cover: found.and_then(|t| t.cover.clone()).or_else(|| art.and_then(|a| a.cover.clone())),
                    uri: uri.or_else(|| self.known.get(&(title.clone(), card.name.clone())).cloned()),
                    // the heart of the recording shown (0062)
                    liked: self.learned.liked_on(slug, title, found.map(|t| t.album.as_str()).filter(|a| !a.is_empty())),
                }
            })
            .collect();
        let row = |from: &str, link: &crate::catalog::Link| {
            let other = if from == slug { link.to.clone() } else { from.to_string() };
            LinkRow {
                kind: link.kind.clone(),
                name: self.catalog.cards.get(&other).map_or(other.clone(), |c| c.name.clone()),
                carded: self.catalog.cards.contains_key(&other),
                cover: self.artist_cover(&other),
                proximity: self.catalog.proximity(link),
                note: (!link.mine).then(|| link.note.clone()).flatten(),
                mine: link.mine,
                why: self.why_of(from, &link.to, link),
                replaced: link.mine && self.catalog.replaced.contains(&crate::catalog::pair(slug, &other)),
                to: other,
            }
        };
        // either way, one row per other artist: mine first, else the
        // closest; an excluded artist is not shown among the ties (0052)
        let mut rows: Vec<LinkRow> = card.links.iter().map(|l| row(slug, l)).collect();
        for (from, other) in &self.catalog.cards {
            if from != slug {
                rows.extend(other.links.iter().filter(|l| l.to == slug).map(|l| row(from, l)));
            }
        }
        rows.sort_by(|a, b| a.to.cmp(&b.to).then(b.mine.cmp(&a.mine)).then(b.proximity.cmp(&a.proximity)));
        rows.dedup_by(|b, a| a.to == b.to);
        rows.retain(|r| r.to != slug && !self.learned.is_excluded(&r.to));
        rows.sort_by(|a, b| b.mine.cmp(&a.mine).then(b.proximity.cmp(&a.proximity)).then(a.name.cmp(&b.name)));
        let proposed = self.proposed(slug);
        // what the agent proposed is not guessed a second time
        let guessed = self.guesses(slug).into_iter().filter(|g| !proposed.iter().any(|p| p.slug == g.slug)).collect();
        Some(ArtistCard {
            slug: slug.to_string(),
            name: card.name.clone(),
            original: card.original.clone(),
            tags: card.tags.clone(),
            description: card.description.clone(),
            begin: card.begin.clone(),
            origin: card.origin.clone(),
            liked: self.learned.liked(slug, &card.name),
            excluded: self.learned.is_excluded(slug),
            added: self.learned.is_added(slug, &card.name),
            familiarity: (self.learned.familiarity01(slug, &card.name) * 5.0).round() as u8,
            tops,
            tops_changed: self.learned.tops_changed(slug),
            // an excluded artist is not shown among the ties (0052): the
            // link stays in the card, for everyone else
            links: rows,
            releases: self.releases_of(slug),
            unmatched: self.unmatched_of(slug),
            loading,
            guessed,
            kinds: self.kinds(),
            proposed,
            asking: self.suggesting.contains(slug),
            agent: crate::suggest::agent_on_path(),
            mbid: card.mbid.clone(),
            spotify: card.spotify.clone(),
            seeking_spotify: self.seeking_spotify.contains(slug),
        })
    }

    /// What the agent proposed for `slug` and still holds: the anchor has
    /// a card, is not tied to it since (a link either way, `audience`
    /// aside), nor dismissed, nor excluded.
    fn proposed(&self, slug: &str) -> Vec<Proposed> {
        let tied = crate::suggest::tied(&self.catalog, slug);
        let declined = self.learned.declined(slug);
        self.suggestions
            .waiting(Some(slug))
            .into_iter()
            .filter(|p| !tied.contains(&p.anchor) && !declined.contains(&&p.anchor) && !self.learned.is_excluded(&p.anchor))
            .filter_map(|p| {
                let name = self.catalog.cards.get(&p.anchor)?.name.clone();
                let cover = self.artist_cover(&p.anchor);
                Some(Proposed { slug: p.anchor, name, kind: p.kind, proximity: p.proximity, lean: p.lean, reason: p.reason, cover })
            })
            .collect()
    }

    /// The vector neighbours not linked yet, either way, nor dismissed —
    /// what the engine already computes, offered to be written (design
    /// note, "guessed for you"). Five at most.
    fn guesses(&self, slug: &str) -> Vec<Guess> {
        let card = &self.catalog.cards[slug];
        let declined = self.learned.declined(slug);
        let linked = |other: &str| {
            card.links.iter().any(|l| l.to == other)
                || self.catalog.cards.get(other).is_some_and(|c| c.links.iter().any(|l| l.to == slug))
        };
        crate::engine::vector_neighbors(&self.catalog, slug, &Default::default())
            .into_iter()
            .filter(|(other, _)| !linked(other) && !declined.contains(&other))
            .filter(|(other, _)| !self.learned.is_excluded(other))
            .take(5)
            .map(|(other, closeness)| {
                let them = &self.catalog.cards[&other];
                let theirs: Vec<&str> = crate::catalog::genre_tags(&them.tags).collect();
                let shared = crate::catalog::genre_tags(&card.tags).filter(|t| theirs.contains(t)).map(String::from).collect();
                Guess { slug: other.clone(), name: them.name.clone(), closeness, shared, cover: self.artist_cover(&other) }
            })
            .collect()
    }

    fn kinds(&self) -> Vec<Kind> {
        let mut kinds: Vec<Kind> = self
            .catalog
            .proximities
            .iter()
            .filter(|(kind, _)| kind.as_str() != crate::catalog::MINE && kind.as_str() != crate::catalog::AUDIENCE)
            .map(|(kind, proximity)| Kind { kind: kind.clone(), proximity: *proximity })
            .collect();
        kinds.sort_by(|a, b| b.proximity.cmp(&a.proximity).then(a.kind.cmp(&b.kind)));
        kinds
    }

    /// Why an album of a card does not show — rather than a page that
    /// waits for nothing (Joel, 2026-12-04, Prago Union's card had no
    /// Spotify id).
    fn no_album(&self, slug: &str) -> Reply {
        let Some(card) = self.catalog.cards.get(slug) else { return Reply::Unknown };
        let name = &card.name;
        let (why, loading) = if card.spotify.is_none() {
            if self.seeking_spotify.contains(slug) {
                (format!("{name}'s card has no Spotify id: looking for it, its albums come once it is found"), true)
            } else {
                (format!("{name}'s card has no Spotify id, and none was found for sure: its albums cannot be matched — paste its Spotify link on its card"), false)
            }
        } else if self.harvesting.contains_key(slug) {
            (format!("matching {name}'s discography with Spotify…"), true)
        } else if crate::releases::read(&self.catalog_dir, slug).is_none() {
            (format!("{name}'s discography is not known yet — reading the hub's files"), self.releasing.contains(slug))
        } else {
            (format!("not in {name}'s discography as matched with Spotify"), false)
        };
        Reply::NoAlbum { why, loading }
    }

    fn album_card(&mut self, slug: &str, title: &str) -> Option<AlbumCard> {
        self.catalog.cards.get(slug)?;
        // matched before the tracks that do not play were kept: once again
        if self.tail.has(slug) && self.tail.blocked(slug).is_none() {
            self.tail.due(slug);
        }
        self.tail_for(slug);
        let card = &self.catalog.cards[slug];
        let screen = crate::explore::Explore::open(slug, card, self.tail.of(slug), &self.learned, None);
        let album = screen.albums.iter().find(|a| a.title == title && !a.orphan)?;
        let mut tracks: Vec<AlbumTrack> = album
            .tracks
            .iter()
            .map(|t| AlbumTrack {
                title: t.title.clone(),
                card_top: t.card_top.clone(),
                disc: t.disc,
                number: t.number,
                duration_ms: t.duration_ms,
                uri: t.uri.clone(),
                liked: t.liked,
                banned: t.banned,
                plays: t.plays.round() as u32,
            })
            .collect();
        tracks.sort_by_key(|t| (t.disc, t.number));
        let releases = self.releases_of(slug);
        let release = releases.iter().find(|r| r.title == title)?.clone();
        Some(AlbumCard {
            slug: slug.to_string(),
            artist: card.name.clone(),
            blocked: self
                .tail
                .blocked(slug)
                .unwrap_or_default()
                .iter()
                .filter(|t| t.album == title && t.single == release.single)
                .map(|t| BlockedTrack { title: t.title.clone(), disc: t.disc, number: t.number, duration_ms: t.duration_ms })
                .collect(),
            release,
            tracks,
            others: releases.into_iter().filter(|r| r.title != title).collect(),
            unmatched: self.unmatched_of(slug),
            liked: self.learned.album_liked(slug, title),
        })
    }
}

/// The releases none of the tail's tracks came from, newest first, albums
/// ahead of singles of the same year.
fn unmatched(releases: Vec<crate::releases::Release>, tail: &[TailTrack]) -> Vec<Unmatched> {
    let mut unmatched: Vec<Unmatched> = releases
        .into_iter()
        .filter(|r| !tail.iter().any(|t| t.album == r.title && t.single == (r.kind != "album")))
        .map(|r| Unmatched {
            year: r.date.get(..4).and_then(|y| y.parse().ok()),
            single: r.kind != "album",
            mbid: r.mbid,
            title: r.title,
            spotify: r.spotify,
        })
        .collect();
    unmatched.sort_by(|a, b| b.year.cmp(&a.year).then(a.single.cmp(&b.single)));
    unmatched
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(mbid: &str, title: &str, kind: &str, date: &str) -> crate::releases::Release {
        crate::releases::Release { mbid: mbid.into(), title: title.into(), kind: kind.into(), date: date.into(), spotify: None, by_hand: false, tracks: Vec::new() }
    }

    /// 0059: what the match left without an album shows, and only that —
    /// a single of an album's title is its own release.
    #[test]
    fn a_release_no_track_came_from_is_unmatched() {
        let track = |album: &str, single: bool| TailTrack { album: album.into(), single, ..Default::default() };
        let tail = [track("Boire", false), track("Brest", true)];
        let releases = vec![
            release("a", "Boire", "album", "1995"),
            release("b", "Baiser", "album", "1997-04-17"),
            release("c", "Brest", "single", "2004"),
            release("d", "Boire", "single", "1995"),
            release("e", "1964", "album", "2004"),
        ];
        let left = unmatched(releases, &tail);
        let left: Vec<(&str, Option<u16>, bool)> = left.iter().map(|u| (u.mbid.as_str(), u.year, u.single)).collect();
        assert_eq!(left, [("e", Some(2004), false), ("b", Some(1997), false), ("d", Some(1995), true)]);
    }
}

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
use crate::spotify::{Resolved, WebApi};
use crate::notice::Notice;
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

/// When a chosen branch or an encore should start.
#[derive(Debug, Clone, Copy, PartialEq)]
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

/// What a background task hands back to the session.
/// What a background job brings back.
pub enum Job {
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
}

/// The needle: a position sampled at an instant, a duration, and whether
/// time is running. librespot only speaks at starts, pauses and seeks; the
/// seconds in between are ours to count.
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
    /// Where background tasks hand their answers back; the loop that owns
    /// the session reads the other end.
    pub jobs_tx: tokio::sync::mpsc::UnboundedSender<Job>,
    /// What the session has said since the interface last listened
    /// (0033 §4): structured, worded by the interface.
    pub notices: std::cell::RefCell<Vec<Notice>>,
    /// How many branches a fork proposes.
    pub size: usize,
    /// Where the needle is in the current track, as librespot last said it
    /// — extrapolated by the clock while it plays (mockup 2b).
    pub progress: Option<Progress>,
    /// Branches auto-chosen in a row without a single track reaching the
    /// speakers. A track that is region-locked ends the instant it starts,
    /// so a run of unplayable tracks would cycle branches forever without a
    /// sound (Joel, 11/09/2026). Reset the moment anything actually plays.
    pub dry_advances: u32,
    /// Tracks ended in a row with nothing played. Independent of
    /// `sound.alive()`, which librespot leaves false-negative when the
    /// connections to the access point drop quietly: the count is what the
    /// ear would notice, so it does not need the session to own up.
    pub dry_tracks: u32,
    /// The background warm-up (Joel, 2026-10-21): which artist it is
    /// matching, when it may take the next one, and the last time the
    /// player itself asked Spotify — the warm-up stays out of its way.
    pub warming: Option<String>,
    pub warm_next: std::time::Instant,
    pub spotify_used: std::cell::Cell<std::time::Instant>,
}

impl Session {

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
        let card: crate::catalog::Card = toml::from_str(&draft.toml)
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
        match &draft.discography {
            Some(d) => edit.also.push(crate::releases::write_file(&self.catalog_dir, &draft.slug, d)?),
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
    pub fn state(&self) -> (Vec<String>, String, Vec<String>, HashSet<String>, HashSet<String>) {
        let (mut context, mut current, mut universe, mut visited, mut played) =
            state_of(&self.rounds);
        visited.extend(self.learned.banned_artists().cloned());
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
        if slug.is_empty() {
            return None;
        }
        crate::discography::find(self.tail.of(slug), title).map(|t| t.uri.clone())
    }

    /// The gaps, computed again around the context **and** a fresh card:
    /// its own links to the void show in turn — the catalog growing along
    /// its links, one step further. The next recompute reads the playlist
    /// as it stands, like `fr` (Joel, 20/09/2026).
    pub fn refresh_gaps(&mut self, fresh: &str) {
        let (mut context, _, _, visited, _) = self.state();
        if !context.iter().any(|slug| slug == fresh) {
            context.push(fresh.to_string());
        }
        self.missing = crate::engine::missing_neighbors(&self.catalog, &context, &visited);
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
    /// so the two never disagree: a gesture here, a liked track of theirs,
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
    /// on show —, then the artists listened to, the most familiar first.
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
            && !self.learned.artist_is_banned(slug)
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
        self.notices.borrow_mut().push(notice);
    }
}

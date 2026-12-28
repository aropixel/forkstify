//! The learned layer (0014): what listening teaches, kept beside the
//! catalogue in `learned/`, one TOML per artist, never pushed upstream.
//!
//! Counters carry their own decay instead of a history: on each play,
//! `plays = plays × ½^((today − last)/half-life) + 1`. A float and a date
//! per artist and per top are enough, and a play from three years ago
//! weighs almost nothing. Half-life: six months.
//!
//! Every gesture here is a **measure** (0013): it writes silently, without
//! confirmation, and never enters a commit of the catalogue proper.

use crate::config::tuning;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

// The numbers of this layer — the plays' half-life (0014: six months) and
// the reference at which familiarity reaches one half, the cooldowns of a
// track and of an artist (0012 §2), what "less often" and "more often"
// do to an artist's weight and where it stops — are the listener's:
// `[tuning]` in the configuration (0023). The defaults are in `config.rs`.

fn one() -> f32 {
    1.0
}

#[derive(Default, Serialize, Deserialize, Clone)]
pub struct Top {
    #[serde(default, skip_serializing_if = "is_zero")]
    pub plays: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub liked: bool,
    /// The albums the like was given on (0062), release titles of the
    /// discography, sorted; none: the song's, every version.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub albums: Vec<String>,
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub skipped: u32,
    #[serde(default, skip_serializing_if = "is_false")]
    pub blacklisted: bool,
    /// Mine (0057): `true` a top for me the card does not have, `false`
    /// one of the card's I took out; nothing when it is as the card says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top: Option<bool>,
}

/// An album of the artist (0063), by release title: its own like and
/// how often it was listened to whole — apart from its tracks'.
#[derive(Default, Serialize, Deserialize, Clone, PartialEq)]
pub struct Record {
    #[serde(default, skip_serializing_if = "is_zero")]
    pub plays: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub liked: bool,
    /// The day it was liked (0100); none for a like from before 2026-12-28
    /// whose day was not found.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub liked_on: Option<String>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Artist {
    #[serde(default)]
    pub plays: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last: Option<String>,
    #[serde(default = "one")]
    pub weight: f32,
    #[serde(default, skip_serializing_if = "is_false")]
    pub blacklisted: bool,
    /// "Not one of my liked" — set by `as`, cleared by `al`. Explicit,
    /// because the Spotify seed says otherwise and would come back with
    /// the next harvest (a son's likes, Joel, 09/09/2026); the weight alone
    /// would not do, it climbs back.
    #[serde(default, skip_serializing_if = "is_false")]
    pub unliked: bool,
    /// Added to my forkstify (0053): the gesture `aa`, a like, a card made
    /// here. The harvested library counts as added without it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub added: bool,
    /// Taken out of my forkstify, back to "to discover" (0089): explicit,
    /// like `unliked`, because the harvested library counts as added
    /// without a flag and would put it back. Adding clears it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub withdrawn: bool,
    /// The day it was added (0061), for the home's "new in my catalog".
    /// Written from 2026-12-12 on, when a gesture adds an artist that was
    /// not in my forkstify yet: the ones added before have none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub added_on: Option<String>,
    /// How many journeys started from this artist (0061). Counted from
    /// 2026-12-12 on, for a door to come: "liked, never a starting point".
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub starts: u32,
    /// Sorted on disk: a stable order keeps diffs honest between machines.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tops: BTreeMap<String, Top>,
    /// The albums (0063), by release title: liked, listened to whole.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub albums: BTreeMap<String, Record>,
    /// My links from this artist to others (0055), by the other's slug: a
    /// link drawn here, or one of the reference's changed or removed. The
    /// cards' links are the defaults, read and never rewritten for a link;
    /// this is taste, never proposed — `Cp` only carries `cards/`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub links: BTreeMap<String, MyLink>,
    /// Before 0055: `ac`'s connections, slug to proximity. Read, turned
    /// into links (`parse`), never written again.
    #[serde(default, skip_serializing)]
    connections: BTreeMap<String, u8>,
    /// `:suggest` — the anchors the agent proposed for this artist and the
    /// listener declined, slug to the day it was said (2026-10-07). Kept
    /// here, beside the connections, so a refusal follows the listener
    /// between machines and the same proposal never comes back.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub declined: BTreeMap<String, String>,
}

impl Default for Artist {
    fn default() -> Self {
        Artist {
            plays: 0.0,
            last: None,
            weight: 1.0,
            blacklisted: false,
            unliked: false,
            added: false,
            withdrawn: false,
            added_on: None,
            starts: 0,
            tops: BTreeMap::new(),
            albums: BTreeMap::new(),
            links: BTreeMap::new(),
            connections: BTreeMap::new(),
            declined: BTreeMap::new(),
        }
    }
}

/// One link of mine (0055): its strength first, then — optionally — how
/// the two are linked (a type of the catalog) and why (free tokens). A
/// link of the reference I took away is `removed`, nothing else.
#[derive(Default, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct MyLink {
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub strength: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub how: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub why: Vec<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub removed: bool,
    /// The day I tied it (0100), kept when I change it; none when it is
    /// not known. Written by `set_link`, whatever the caller gives.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub added_on: Option<String>,
}

impl MyLink {
    /// The same link, whatever its day: a day found later is not a change.
    fn says(&self, other: &MyLink) -> bool {
        self.strength == other.strength && self.how == other.how && self.why == other.why && self.removed == other.removed
    }
}

fn is_zero_u8(n: &u8) -> bool {
    *n == 0
}

/// An artist's file read: the connections of before 0055 become links —
/// their proximity the strength, no how, no why — unless a link to the
/// same artist is already there.
fn parse(text: &str) -> Result<Artist, toml::de::Error> {
    let mut artist: Artist = toml::from_str(text)?;
    for (to, proximity) in std::mem::take(&mut artist.connections) {
        artist.links.entry(to).or_insert(MyLink { strength: proximity.clamp(1, 5), ..Default::default() });
    }
    Ok(artist)
}

/// A token of *why*, as compared: trimmed, folded (case and accents).
pub fn fold_token(token: &str) -> String {
    crate::generate::fold_text(token.trim())
}

/// The why of a link cleaned: tokens trimmed, empty ones out, one of each
/// once folded, in the order given.
pub fn clean_why(why: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    why.iter()
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty() && seen.insert(fold_token(t)))
        .collect()
}

fn is_false(b: &bool) -> bool {
    !*b
}
fn is_zero(f: &f64) -> bool {
    *f == 0.0
}
fn is_zero_u32(n: &u32) -> bool {
    *n == 0
}

pub struct Learned {
    root: PathBuf,
    artists: HashMap<String, Artist>,
    /// The best seed score, to bring the ranking onto the same 0–1 scale as
    /// our own plays — they are counts, it is a composite score.
    seed_max: f64,
    /// The name as written in the ranking — the key is lowercased to
    /// compare, but the collection shows it as is.
    seed_names: HashMap<String, String>,
    /// The Spotify id the library holds for a seed artist, by the same
    /// key: what identifies them when their card gets generated from the
    /// collection (23/09/2026).
    seed_spotify: HashMap<String, String>,
    /// `classement.json`: the familiarity an artist starts with, before any
    /// listening of our own (0014). Keyed by slug of the name — the seed file
    /// predates slugs.
    seed: HashMap<String, f64>,
    /// Who the Spotify account already likes — a liked track or album, or
    /// a followed artist — by lowercase name, from the same seed file.
    seed_liked: HashSet<String>,
    /// The patches I applied (0067), in order: laid over the cards before
    /// my own layer (`weave_into`).
    patches: Vec<crate::patch::Applied>,
    today: i64,
}

impl Learned {
    /// Read what is on disk. A missing `learned/` is not an error: it is a
    /// catalogue nobody has listened to yet.
    pub fn load(catalog_dir: &Path) -> Learned {
        let root = catalog_dir.join("learned");
        let mut artists = HashMap::new();
        if let Ok(entries) = std::fs::read_dir(root.join("artists")) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) != Some("toml") {
                    continue;
                }
                let Some(slug) = path.file_stem().and_then(|s| s.to_str()) else {
                    continue;
                };
                match std::fs::read_to_string(&path).map(|t| parse(&t)) {
                    Ok(Ok(artist)) => {
                        artists.insert(slug.to_string(), artist);
                    }
                    Ok(Err(e)) => eprintln!("learned unreadable ({}): {e}", path.display()),
                    Err(_) => {}
                }
            }
        }

        let mut seed = HashMap::new();
        let mut seed_names: HashMap<String, String> = HashMap::new();
        let mut seed_spotify: HashMap<String, String> = HashMap::new();
        let mut seed_liked = HashSet::new();
        // the library the setup harvested (`library.toml`) comes first;
        // the seed file of the Python scripts stays read as long as it is
        // there and no library replaced it (workstream A, 20/09/2026)
        let library = crate::library::Library::load(catalog_dir);
        if let Some(library) = &library {
            for artist in &library.artists {
                let key = crate::generate::slugify(&artist.name);
                seed.insert(key.clone(), f64::from(artist.score));
                seed_names.insert(key.clone(), artist.name.clone());
                if !artist.spotify.is_empty() {
                    seed_spotify.insert(key.clone(), artist.spotify.clone());
                }
                if artist.liked() {
                    seed_liked.insert(key);
                }
            }
        }
        if library.is_none() {
        if let Ok(text) = std::fs::read_to_string(root.join("classement.json")) {
            if let Ok(rows) = serde_json::from_str::<Vec<serde_json::Value>>(&text) {
                for row in rows {
                    // the seed file still has its French keys (0014: to be
                    // translated along with the tooling scripts)
                    if let (Some(name), Some(score)) =
                        (row["nom"].as_str(), row["score"].as_f64())
                    {
                        // keyed by slug, so that a card whose name moved on
                        // ("Ye", at `kanye-west`) still meets the seed
                        // row Spotify keeps under the old name (Joel,
                        // 10/09/2026)
                        let key = crate::generate::slugify(name);
                        seed.insert(key.clone(), score);
                        seed_names.insert(key.clone(), name.to_string());
                        let liked = row["titres_aimes"].as_u64().unwrap_or(0) > 0
                            || row["albums_aimes"].as_u64().unwrap_or(0) > 0
                            || row["suivi"].as_bool().unwrap_or(false);
                        if liked {
                            seed_liked.insert(key);
                        }
                    }
                }
            }
        }
        }

        let seed_max = seed.values().copied().fold(1.0, f64::max);
        let patches = crate::patch::applied(catalog_dir);
        Learned { root, artists, seed, seed_max, seed_names, seed_spotify, seed_liked, patches, today: today() }
    }

    pub fn known(&self) -> usize {
        self.artists.len()
    }

    /// Liked: the artist itself here ("more often"), or by the Spotify
    /// library (a follow, a liked track or album there). A ♥ given here on
    /// one of its tracks says nothing of the artist (0102). What the home's
    /// collection shows by default (Joel, 09/09/2026).
    pub fn liked(&self, slug: &str, name: &str) -> bool {
        let artist = self.artists.get(slug);
        if artist.is_some_and(|a| a.unliked || a.blacklisted) {
            return false;
        }
        artist.is_some_and(|a| a.weight > 1.0)
            || self.seed_liked.contains(slug)
            || self.seed_liked.contains(&crate::generate::slugify(name))
    }

    /// The artist liked, or one of its tracks: who `:suggest` reads as the
    /// listener's taste (`agent.md`) — wider than the artist's own heart.
    pub fn liked_or_a_track(&self, slug: &str, name: &str) -> bool {
        self.liked(slug, name)
            || self
                .artists
                .get(slug)
                .is_some_and(|a| !a.unliked && !a.blacklisted && a.tops.values().any(|t| t.liked))
    }

    /// In my forkstify (0053): added by a gesture, a like or a card made
    /// here, or in the harvested library — and not excluded, which wins.
    /// Anything else in the catalog is "to discover".
    pub fn is_added(&self, slug: &str, name: &str) -> bool {
        let artist = self.artists.get(slug);
        if artist.is_some_and(|a| a.blacklisted || a.withdrawn) {
            return false;
        }
        artist.is_some_and(|a| a.added)
            || self.seed.contains_key(slug)
            || self.seed.contains_key(&crate::generate::slugify(name))
    }

    /// Days since the artist was added to my forkstify, when that day is
    /// known (0061) and it is still added.
    pub fn added_days(&self, slug: &str) -> Option<i64> {
        let artist = self.artists.get(slug).filter(|a| a.added && !a.blacklisted)?;
        Some((self.today - from_iso(artist.added_on.as_deref()?)?).max(0))
    }

    pub fn seeded(&self) -> usize {
        self.seed.len()
    }

    /// Familiarity on a 0–1 scale, which is what the comfort dial needs
    /// (0001: comfort *is* familiarity). Our own plays saturate — the tenth
    /// listen says much less than the first — and the seed ranking is
    /// brought onto the same scale by its own maximum, since one is a count
    /// and the other a composite score.
    pub fn familiarity01(&self, slug: &str, name: &str) -> f32 {
        // by the card's slug or by the name as shown: either may be the one
        // the seed knows
        let seeded = self
            .seed
            .get(slug)
            .or_else(|| self.seed.get(&crate::generate::slugify(name)))
            .map_or(0.0, |s| s / self.seed_max);
        let ours = self.artists.get(slug).map_or(0.0, |artist| {
            let plays = decay(artist.plays, artist.last.as_deref(), self.today);
            1.0 - 0.5f64.powf(plays / tuning().plays_reference)
        });
        // the stronger of the two, never the latest known: a first play
        // must not *replace* a whole library. Without this, playing one's
        // favourite artist once dropped it from 100 % to 13 % (seen on the
        // home, 06/09/2026).
        seeded.max(ours).clamp(0.0, 1.0) as f32
    }

    /// Artists we used to play and no longer do — the count stored at the
    /// last listen was high, and that listen is old. 0014's decay is what
    /// makes this readable: "you loved them, you no longer play them".
    /// Returns (slug, months since the last listen), oldest neglect first.
    pub fn neglected(&self, min_plays: f64, min_days: i64) -> Vec<(String, i64)> {
        let mut out: Vec<(String, i64)> = self
            .artists
            .iter()
            .filter(|(_, a)| a.plays >= min_plays && !a.blacklisted)
            .filter_map(|(slug, a)| {
                let days = self.today - from_iso(a.last.as_deref()?)?;
                (days >= min_days).then(|| (slug.clone(), days / 30))
            })
            .collect();
        out.sort_by_key(|(_, months)| std::cmp::Reverse(*months));
        out
    }

    /// The tracks this listener liked anywhere — a seed that is a track
    /// rather than an artist (ruling of 05/09: the seed can be either).
    pub fn liked_anywhere(&self) -> Vec<(String, String)> {
        self.artists
            .iter()
            .flat_map(|(slug, a)| {
                a.tops
                    .iter()
                    .filter(|(_, t)| t.liked && !t.blacklisted)
                    .map(move |(title, _)| (slug.clone(), title.clone()))
            })
            .collect()
    }

    pub fn is_excluded(&self, slug: &str) -> bool {
        self.artists.get(slug).is_some_and(|a| a.blacklisted)
    }

    /// Every name in the ranking, as written there.
    pub fn ranked_names(&self) -> impl Iterator<Item = &String> {
        self.seed_names.values()
    }

    /// The Spotify id the library holds for this slug, if the artist is in
    /// the collection.
    pub fn spotify_of(&self, slug: &str) -> Option<String> {
        self.seed_spotify.get(slug).cloned()
    }

    /// How many days since this artist last played? `None` if it never
    /// played at all.
    pub fn days_since(&self, slug: &str) -> Option<i64> {
        let artist = self.artists.get(slug)?;
        Some((self.today - from_iso(artist.last.as_deref()?)?).max(0))
    }

    /// What the listening knows of one track: plays (decayed to today),
    /// days since it last sounded, and how often it was skipped. `None`
    /// when it never sounded here.
    pub fn track_stats(&self, slug: &str, title: &str) -> Option<(f64, Option<i64>, u32)> {
        let top = self.artists.get(slug)?.tops.get(title)?;
        let plays = decay(top.plays, top.last.as_deref(), self.today);
        let days = top.last.as_deref().and_then(from_iso).map(|d| (self.today - d).max(0));
        Some((plays, days, top.skipped))
    }

    /// The cooldown of one track (0012 §2): 1.0 when it never sounded here,
    /// `track_cooldown_floor` the day it did, and back up with a half-life
    /// of `track_cooldown_half_life` days. The reservoir multiplies its
    /// weight by this.
    pub fn freshness(&self, slug: &str, title: &str) -> f32 {
        let Some(days) = self.track_stats(slug, title).and_then(|(_, days, _)| days) else {
            return 1.0;
        };
        let t = tuning();
        let recovered = 1.0 - 0.5f32.powf(days as f32 / t.track_cooldown_half_life);
        t.track_cooldown_floor + (1.0 - t.track_cooldown_floor) * recovered
    }

    /// How ready an artist is to head a branch again, by how long since we
    /// last heard them (Joel, 14/09/2026): the artist counterpart of track
    /// freshness (0012 §2). 1.0 for one not heard recently (or ever); down
    /// to a floor for one heard today, recovering over a few days. It
    /// discourages, never forbids — a branch is never shut.
    pub fn artist_freshness(&self, slug: &str) -> f32 {
        let Some(days) = self.days_since(slug) else { return 1.0 };
        let t = tuning();
        let recovered = 1.0 - 0.5f32.powf(days as f32 / t.artist_cooldown_half_life);
        t.artist_cooldown_floor + (1.0 - t.artist_cooldown_floor) * recovered
    }

    /// Like an album (0063): its own like, nothing said of its tracks. A
    /// like adds the artist (0053).
    pub fn like_album(&mut self, slug: &str, title: &str) {
        let record = self.adding(slug).albums.entry(title.to_string()).or_default();
        if !record.liked {
            record.liked = true;
            record.liked_on = Some(today_iso());
        }
        self.save(slug);
    }

    pub fn unlike_album(&mut self, slug: &str, title: &str) {
        let Some(record) = self.artists.get_mut(slug).and_then(|a| a.albums.get_mut(title)) else { return };
        record.liked = false;
        record.liked_on = None;
        self.save(slug);
    }

    pub fn album_liked(&self, slug: &str, title: &str) -> bool {
        self.artists.get(slug).and_then(|a| a.albums.get(title)).is_some_and(|r| r.liked)
    }

    /// The liked albums, by artist then title: the "albums" entry's list.
    pub fn liked_albums_all(&self) -> Vec<(String, String)> {
        self.artists
            .iter()
            .flat_map(|(slug, a)| a.albums.iter().filter(|(_, r)| r.liked).map(move |(title, _)| (slug.clone(), title.clone())))
            .collect()
    }

    /// Every artist with plays of its own, and their sum decayed to
    /// today: where the "albums" entry looks for records heard whole.
    pub fn heard_artists(&self) -> Vec<(String, f64)> {
        self.artists
            .iter()
            .filter(|(_, a)| !a.blacklisted)
            .map(|(slug, a)| (slug.clone(), a.tops.values().map(|t| decay(t.plays, t.last.as_deref(), self.today)).sum::<f64>()))
            .filter(|(_, plays)| *plays > 0.0)
            .collect()
    }

    /// An album listened to whole (0063): counted once most of it played.
    pub fn album_listened(&mut self, slug: &str, title: &str) {
        let today = self.today;
        let record = self.entry(slug).albums.entry(title.to_string()).or_default();
        record.plays = decay(record.plays, record.last.as_deref(), today) + 1.0;
        record.last = Some(iso(today));
        self.save(slug);
    }

    /// An album's listens, decayed to today, and the days since the last.
    pub fn album_stats(&self, slug: &str, title: &str) -> (f64, Option<i64>) {
        let Some(record) = self.artists.get(slug).and_then(|a| a.albums.get(title)) else { return (0.0, None) };
        let plays = decay(record.plays, record.last.as_deref(), self.today);
        (plays, record.last.as_deref().and_then(from_iso).map(|d| (self.today - d).max(0)))
    }

    /// How familiar an album is, 0 to 1 (0063): its like or its listens,
    /// half; its artist's familiarity, the other half — a record never
    /// heard whole of an artist known by heart is not a stranger.
    pub fn album_familiarity01(&self, slug: &str, name: &str, title: &str) -> f32 {
        let own = if self.album_liked(slug, title) {
            1.0
        } else {
            let (plays, _) = self.album_stats(slug, title);
            (1.0 - 0.5f64.powf(plays)) as f32
        };
        (own + self.familiarity01(slug, name)) / 2.0
    }

    /// An album listened to lately steps back for a while (0063), as a
    /// track does (0012 §2).
    pub fn album_freshness(&self, slug: &str, title: &str) -> f32 {
        let Some(days) = self.album_stats(slug, title).1 else { return 1.0 };
        let t = tuning();
        let recovered = 1.0 - 0.5f32.powf(days as f32 / t.album_cooldown_half_life);
        t.album_cooldown_floor + (1.0 - t.album_cooldown_floor) * recovered
    }

    /// What listening knows of **every** track of an artist: title as it
    /// was played, plays decayed to today, days since the last one, liked,
    /// banned. The discography screen then matches by normalized title —
    /// Spotify and the cards do not always spell them the same.
    pub fn track_table(&self, slug: &str) -> Vec<(String, f64, Option<i64>, bool, bool, Vec<String>)> {
        let Some(artist) = self.artists.get(slug) else { return Vec::new() };
        artist
            .tops
            .iter()
            .map(|(title, top)| {
                (
                    title.clone(),
                    decay(top.plays, top.last.as_deref(), self.today),
                    top.last.as_deref().and_then(from_iso).map(|d| (self.today - d).max(0)),
                    top.liked,
                    top.blacklisted,
                    top.albums.clone(),
                )
            })
            .collect()
    }

    pub fn track_banned(&self, slug: &str, title: &str) -> bool {
        self.artists
            .get(slug)
            .and_then(|a| a.tops.get(title))
            .is_some_and(|t| t.blacklisted)
    }

    /// The tracks this listener has liked at an artist — they join the
    /// reservoir beside the tops (0012 §1).
    pub fn liked_tracks(&self, slug: &str) -> Vec<&String> {
        self.artists
            .get(slug)
            .map(|a| a.tops.iter().filter(|(_, t)| t.liked).map(|(title, _)| title).collect())
            .unwrap_or_default()
    }

    /// How many times this track was skipped: it pushes it back in the draw.
    pub fn skipped(&self, slug: &str, title: &str) -> u32 {
        self.artists.get(slug).and_then(|a| a.tops.get(title)).map_or(0, |t| t.skipped)
    }

    /// Every banned track of every artist, as the engine excludes by title.
    pub fn banned_tracks(&self) -> impl Iterator<Item = &String> {
        self.artists
            .values()
            .flat_map(|a| a.tops.iter().filter(|(_, t)| t.blacklisted).map(|(title, _)| title))
    }

    pub fn excluded_artists(&self) -> impl Iterator<Item = &String> {
        self.artists.iter().filter(|(_, a)| a.blacklisted).map(|(slug, _)| slug)
    }

    pub fn weight(&self, slug: &str) -> f32 {
        self.artists.get(slug).map_or(1.0, |a| a.weight)
    }

    // --- measures ---------------------------------------------------------

    /// Into my forkstify (0053), dated when it was not in it yet (0061) —
    /// an artist of the harvested library already was, flag or not.
    fn adding(&mut self, slug: &str) -> &mut Artist {
        let new = !self.is_added(slug, "");
        let today = self.today;
        let artist = self.entry(slug);
        if new {
            artist.added_on = Some(iso(today));
        }
        artist.added = true;
        artist.withdrawn = false;
        artist
    }

    /// A journey started from this artist (0061).
    pub fn started(&mut self, slug: &str) {
        self.entry(slug).starts += 1;
        self.save(slug);
    }

    /// A track played through to the end: the only thing that counts as a
    /// listen (a skip is a skip, and says something else).
    pub fn played(&mut self, slug: &str, title: &str) {
        let today = self.today;
        let artist = self.entry(slug);
        artist.plays = decay(artist.plays, artist.last.as_deref(), today) + 1.0;
        artist.last = Some(iso(today));
        let top = artist.tops.entry(title.to_string()).or_default();
        top.plays = decay(top.plays, top.last.as_deref(), today) + 1.0;
        top.last = Some(iso(today));
        self.save(slug);
    }

    /// "More often" — the one gesture of taste (0018). It also forgives
    /// the skips: the opposite gesture cancels the previous one.
    pub fn like_track(&mut self, slug: &str, title: &str) {
        self.like_track_on(slug, title, None);
    }

    /// The like given on an album (0062), or the song's when `album` is
    /// `None`. A like already the song's stays so.
    pub fn like_track_on(&mut self, slug: &str, title: &str, album: Option<&str>) {
        // a like adds the artist (0053)
        let artist = self.adding(slug);
        let top = artist.tops.entry(title.to_string()).or_default();
        match album {
            None => top.albums.clear(),
            Some(album) if !top.liked => top.albums = vec![album.to_string()],
            Some(album) => {
                if !top.albums.is_empty() && !top.albums.iter().any(|a| a == album) {
                    top.albums.push(album.to_string());
                    top.albums.sort();
                }
            }
        }
        top.liked = true;
        top.skipped = 0;
        self.save(slug);
    }

    /// Is this track one of the listener's liked ones, on some album? For
    /// the `tl` toggle (Joel, 14/09/2026), the engine and the glyphs.
    /// The song's, whatever its spelling: a remaster of a liked track is
    /// liked (`discography::normalize`).
    pub fn track_liked(&self, slug: &str, title: &str) -> bool {
        self.liked_on(slug, title, None)
    }

    /// Liked on this album (0062): a like naming it, or naming none.
    /// `None` asks about any album.
    pub fn liked_on(&self, slug: &str, title: &str, album: Option<&str>) -> bool {
        let Some(artist) = self.artists.get(slug) else { return false };
        let key = crate::discography::normalize(title);
        artist.tops.iter().any(|(name, top)| {
            top.liked
                && (name == title || crate::discography::normalize(name) == key)
                && album.is_none_or(|album| top.albums.is_empty() || top.albums.iter().any(|a| a == album))
        })
    }

    /// The albums a like names, every spelling of the song: where its
    /// recording is taken from (0062). Empty when no like names one.
    pub fn liked_albums(&self, slug: &str, title: &str) -> Vec<String> {
        let Some(artist) = self.artists.get(slug) else { return Vec::new() };
        let key = crate::discography::normalize(title);
        let mut albums: Vec<String> = artist
            .tops
            .iter()
            .filter(|(name, top)| top.liked && (*name == title || crate::discography::normalize(name) == key))
            .flat_map(|(_, top)| top.albums.iter().cloned())
            .collect();
        albums.sort();
        albums.dedup();
        albums
    }

    /// Take the like back, and only that — no penalty, unlike `ts` which
    /// also pushes the track down (Joel, 14/09/2026).
    /// Every spelling of the song, as `track_liked` reads it.
    pub fn unlike_track(&mut self, slug: &str, title: &str) {
        self.unlike_track_on(slug, title, None);
    }

    /// From an album (0062): that album out of the like, the like gone
    /// with its last one; a like naming no album goes whole. `None`: the
    /// whole like.
    pub fn unlike_track_on(&mut self, slug: &str, title: &str, album: Option<&str>) {
        let key = crate::discography::normalize(title);
        let Some(artist) = self.artists.get_mut(slug) else { return };
        let mut changed = false;
        for (name, top) in artist.tops.iter_mut() {
            if !top.liked || (name != title && crate::discography::normalize(name) != key) {
                continue;
            }
            match album {
                Some(album) if !top.albums.is_empty() => {
                    let before = top.albums.len();
                    top.albums.retain(|a| a != album);
                    if top.albums.len() == before {
                        continue;
                    }
                    top.liked = !top.albums.is_empty();
                }
                _ => {
                    top.liked = false;
                    top.albums.clear();
                }
            }
            changed = true;
        }
        if changed {
            self.save(slug);
        }
    }

    /// "Less often" — this one does not interest me. Each skip pushes
    /// the track further back, and takes the like away.
    pub fn skip_track(&mut self, slug: &str, title: &str) {
        let top = self.entry(slug).tops.entry(title.to_string()).or_default();
        top.skipped += 1;
        top.liked = false;
        top.albums.clear();
        self.save(slug);
    }

    pub fn ban_track(&mut self, slug: &str, title: &str) {
        self.entry(slug).tops.entry(title.to_string()).or_default().blacklisted = true;
        self.save(slug);
    }

    pub fn like_artist(&mut self, slug: &str) -> f32 {
        // a like adds the artist (0053)
        let artist = self.adding(slug);
        artist.weight = (artist.weight * tuning().more_often()).min(tuning().weight_ceiling);
        artist.unliked = false;
        let weight = artist.weight;
        self.save(slug);
        weight
    }

    /// Out of the liked, and only that — no weight moved, unlike `as`
    /// which also pushes the artist down (Joel, 2026-09-23). The `x` of the
    /// home: a list one leaves, not a taste one states.
    pub fn unlike_artist(&mut self, slug: &str) {
        let artist = self.entry(slug);
        artist.unliked = true;
        self.save(slug);
    }

    /// Lay my links over the catalog the engine walks (0055): for each
    /// pair I touched, whatever the cards say between the two goes, and my
    /// link takes its place — unless I removed it. Nothing on disk moves:
    /// `cards/` is untouched, so `Cp` and `Cd` never see them, and the
    /// vectors do not read links. The pairs whose cards held a link are
    /// remembered, for "back to the shared catalog's".
    ///
    /// The patches I applied come first, in their order (0067, 6): mine
    /// is laid over them, and always wins.
    pub fn weave_into(&self, catalog: &mut crate::catalog::Catalog) {
        self.weave_except(catalog, None);
    }

    /// The same, one applied patch left out: my catalog as it is without
    /// it, to show what it changes.
    pub fn weave_except(&self, catalog: &mut crate::catalog::Catalog, patch: Option<&str>) {
        self.weave_all(catalog, patch, None);
    }

    /// The same, a patch not applied laid after the applied ones, under
    /// mine: a journey framed by it hears it before it is applied (0073).
    pub fn weave_with(&self, catalog: &mut crate::catalog::Catalog, extra: Option<&crate::patch::Patch>) {
        self.weave_all(catalog, None, extra);
    }

    fn weave_all(&self, catalog: &mut crate::catalog::Catalog, patch: Option<&str>, extra: Option<&crate::patch::Patch>) {
        for applied in self.patches.iter().filter(|a| Some(a.slug.as_str()) != patch) {
            crate::patch::weave(catalog, &applied.patch);
        }
        if let Some(extra) = extra {
            crate::patch::weave(catalog, extra);
        }
        for (from, to, link) in self.all_links() {
            weave_pair(catalog, from, to, Some(link));
        }
        for (slug, card) in catalog.cards.iter_mut() {
            card.tops = self.tops_over(slug, &card.tops);
        }
    }

    /// An artist's tops as I have them (0057): the card's, less those I
    /// took out, then those I added — the same whether asked once or twice.
    pub fn tops_over(&self, slug: &str, card: &[String]) -> Vec<String> {
        let Some(artist) = self.artists.get(slug) else { return card.to_vec() };
        let mut tops: Vec<String> = card.iter().filter(|t| artist.tops.get(*t).and_then(|x| x.top) != Some(false)).cloned().collect();
        for (title, top) in &artist.tops {
            if top.top == Some(true) && !tops.contains(title) {
                tops.push(title.clone());
            }
        }
        tops
    }

    /// Whether one of the card's tracks is a top for me: `None` puts it
    /// back as the card says.
    pub fn set_top(&mut self, slug: &str, title: &str, top: Option<bool>) {
        if top.is_none() && !self.artists.get(slug).is_some_and(|a| a.tops.contains_key(title)) {
            return;
        }
        self.entry(slug).tops.entry(title.to_string()).or_default().top = top;
    }

    /// Back to the card's tops: my changes to them forgotten. False when
    /// there were none.
    pub fn reset_tops(&mut self, slug: &str) -> bool {
        let Some(artist) = self.artists.get_mut(slug) else { return false };
        let mut any = false;
        for top in artist.tops.values_mut() {
            any |= top.top.take().is_some();
        }
        any
    }

    /// The patches I applied, in order.
    pub fn patches(&self) -> &[crate::patch::Applied] {
        &self.patches
    }

    /// Read the applied patches again, after one was applied, moved or
    /// taken off — the catalog is woven again after.
    pub fn reload_patches(&mut self) {
        if let Some(catalog_dir) = self.root.parent() {
            self.patches = crate::patch::applied(catalog_dir);
        }
    }

    /// What is mine over the catalog (0055, 0057): my links, and the
    /// artists whose top tracks I changed — the profile page counts them.
    pub fn mine_counted(&self) -> (usize, usize) {
        let links = self.artists.values().map(|a| a.links.len()).sum();
        let tops = self.artists.values().filter(|a| a.tops.values().any(|t| t.top.is_some())).count();
        (links, tops)
    }

    /// Whether I changed this artist's tops (0057).
    pub fn tops_changed(&self, slug: &str) -> bool {
        self.artists.get(slug).is_some_and(|a| a.tops.values().any(|t| t.top.is_some()))
    }

    /// My link between the two, whichever of them holds it, and which.
    pub fn link_between(&self, a: &str, b: &str) -> Option<(String, String, &MyLink)> {
        if let Some(link) = self.artists.get(a).and_then(|x| x.links.get(b)) {
            return Some((a.to_string(), b.to_string(), link));
        }
        self.artists.get(b).and_then(|x| x.links.get(a)).map(|link| (b.to_string(), a.to_string(), link))
    }

    /// Set my link between `from` and `to`: kept where one already is, so
    /// a pair has one link of mine. A new one takes today's day, one
    /// changed keeps its own (0100).
    pub fn set_link(&mut self, from: &str, to: &str, mut link: MyLink) {
        link.added_on = match self.link_between(from, to) {
            _ if link.removed => None,
            Some((_, _, held)) if !held.removed => held.added_on.clone(),
            _ => Some(today_iso()),
        };
        self.carry_link(from, to, link);
    }

    /// The same for a link that is not tied today — moved from a card
    /// (0055): its day stays as given.
    pub fn carry_link(&mut self, from: &str, to: &str, link: MyLink) {
        let (owner, other) = match self.link_between(from, to) {
            Some((owner, other, _)) => (owner, other),
            None => (from.to_string(), to.to_string()),
        };
        self.entry(&owner).links.insert(other, link);
        self.save(&owner);
    }

    /// Forget my link between the two: the cards' link, if any, is the one
    /// again.
    pub fn reset_link(&mut self, a: &str, b: &str) -> bool {
        let mut done = false;
        for (x, y) in [(a, b), (b, a)] {
            if self.artists.get_mut(x).is_some_and(|artist| artist.links.remove(y).is_some()) {
                self.save(x);
                done = true;
            }
        }
        done
    }

    /// Every link of mine, whoever holds it: the engine walks them both
    /// ways.
    pub fn all_links(&self) -> Vec<(&String, &String, &MyLink)> {
        self.artists.iter().flat_map(|(from, a)| a.links.iter().map(move |(to, l)| (from, to, l))).collect()
    }

    /// `:suggest` — never propose `anchor` for this artist again.
    pub fn decline(&mut self, slug: &str, anchor: &str) {
        let today = today_iso();
        self.entry(slug).declined.insert(anchor.to_string(), today);
        self.save(slug);
    }

    /// The anchors declined for this artist.
    pub fn declined(&self, slug: &str) -> Vec<&String> {
        self.artists.get(slug).map(|a| a.declined.keys().collect()).unwrap_or_default()
    }

    pub fn skip_artist(&mut self, slug: &str) -> f32 {
        let artist = self.entry(slug);
        artist.weight = (artist.weight * tuning().less_often).max(tuning().weight_floor);
        artist.unliked = true;
        let weight = artist.weight;
        self.save(slug);
        weight
    }

    pub fn exclude_artist(&mut self, slug: &str) {
        self.entry(slug).blacklisted = true;
        self.save(slug);
    }

    pub fn include_artist(&mut self, slug: &str) {
        self.entry(slug).blacklisted = false;
        // included again: back in my forkstify (0053)
        self.adding(slug);
        self.save(slug);
    }

    /// Add the artist to my forkstify (0053): `aa`, a card made here.
    pub fn add_artist(&mut self, slug: &str) {
        self.entry(slug).blacklisted = false;
        self.adding(slug);
        self.save(slug);
    }

    /// Out of my forkstify, back to "to discover" (0089) — within the
    /// horizon, proposed again as any artist to discover; its likes and
    /// counters stay, a like adds it back.
    pub fn withdraw_artist(&mut self, slug: &str) {
        let artist = self.entry(slug);
        artist.added = false;
        artist.added_on = None;
        artist.withdrawn = true;
        self.save(slug);
    }

    /// Once on each machine (0053 §7): what the map counted as known on
    /// 2026-12-07 — played here, liked, tied by a connection of mine — is
    /// written added; the library needs no flag. Returns how many.
    pub fn migrate_added(&mut self) -> usize {
        let mut slugs: Vec<String> = Vec::new();
        for (slug, artist) in &self.artists {
            if artist.blacklisted || artist.added {
                continue;
            }
            let liked = artist.weight > 1.0 || artist.tops.values().any(|t| t.liked);
            if artist.plays > 0.0 || liked || artist.links.values().any(|l| !l.removed) {
                slugs.push(slug.clone());
            }
        }
        let targets: Vec<String> = self.artists.values().flat_map(|a| a.links.iter().filter(|(_, l)| !l.removed).map(|(k, _)| k.clone())).collect();
        for slug in targets {
            if !slugs.contains(&slug) && !self.artists.get(&slug).is_some_and(|a| a.blacklisted || a.added) {
                slugs.push(slug);
            }
        }
        for slug in &slugs {
            self.entry(slug).added = true;
            self.save(slug);
        }
        slugs.len()
    }

    /// A harvest to sort later (0014): transverse to artists, so it lives
    /// on its own, appended to.
    pub fn mark(&self, artist: &str, title: &str) -> std::io::Result<()> {
        let dir = self.root.join("marks");
        std::fs::create_dir_all(&dir)?;
        let file = dir.join("inbox.toml");
        let mut text = std::fs::read_to_string(&file).unwrap_or_default();
        text.push_str(&format!(
            "[[mark]]\nartist = {}\ntitle = {}\nat = {}\n\n",
            quote(artist),
            quote(title),
            quote(&iso(self.today))
        ));
        std::fs::write(file, text)
    }

    fn entry(&mut self, slug: &str) -> &mut Artist {
        self.artists.entry(slug.to_string()).or_default()
    }

    /// Drop what was learned about this slug, in memory and on disk: the
    /// card was regenerated under another artist, and the counters belong
    /// to the old one (Joel, 23/09/2026). Returns the file's path when
    /// there was one, for the commit that replaces the card.
    pub fn forget(&mut self, slug: &str) -> Option<PathBuf> {
        self.artists.remove(slug);
        let file = self.root.join("artists").join(format!("{slug}.toml"));
        match std::fs::remove_file(&file) {
            Ok(()) => Some(file),
            Err(_) => None,
        }
    }

    /// One file per artist, written on every measure: they are tiny, and a
    /// crash must never cost what the ear just said.
    fn save(&self, slug: &str) {
        let Some(artist) = self.artists.get(slug) else {
            return;
        };
        let dir = self.root.join("artists");
        if let Err(e) = std::fs::create_dir_all(&dir) {
            eprintln!("learned not saved ({e})");
            return;
        }
        match toml::to_string_pretty(artist) {
            Ok(text) => {
                if let Err(e) = std::fs::write(dir.join(format!("{slug}.toml")), text) {
                    eprintln!("learned not saved ({e})");
                }
            }
            Err(e) => eprintln!("learned not serializable ({e})"),
        }
    }
}

/// One pair laid over the catalog: the cards' links between the two taken
/// out, mine put in — or nothing, when I removed it. `None`: nothing of
/// mine, the cards' links left as they are.
pub fn weave_pair(catalog: &mut crate::catalog::Catalog, from: &str, to: &str, link: Option<&MyLink>) {
    let Some(link) = link else { return };
    let mut held = false;
    for (x, y) in [(from, to), (to, from)] {
        if let Some(card) = catalog.cards.get_mut(x) {
            let before = card.links.len();
            card.links.retain(|l| l.to != y);
            held |= card.links.len() != before;
        }
    }
    if held {
        catalog.replaced.insert(crate::catalog::pair(from, to));
    }
    if link.removed {
        return;
    }
    let Some(card) = catalog.cards.get_mut(from) else { return };
    card.links.push(crate::catalog::Link {
        to: to.to_string(),
        kind: link.how.clone().unwrap_or_else(|| crate::catalog::MINE.to_string()),
        note: (!link.why.is_empty()).then(|| link.why.join(" · ")),
        proximity: Some(link.strength.clamp(1, 5)),
        mine: true,
        patch: None,
    });
}

// --- merging what two machines learned (0017) --------------------------

/// Three-way merge of one artist's file: what each side counted since the
/// common ancestor adds up (decayed to today), a ban on either side holds,
/// a weight follows the side that moved it, a top new on one side comes in
/// as it is. A textual merge would be meaningless on decayed floats; this
/// is what the sync's merge applies to each artist changed on both sides
/// (0046), and what `forkstify merge-learned` offers git used by hand.
pub fn merge_artist(base: Option<&str>, ours: &str, theirs: &str) -> Result<String, String> {
    merge_artist_at(base, ours, theirs, today())
}

fn merge_artist_at(base: Option<&str>, ours: &str, theirs: &str, today: i64) -> Result<String, String> {
    let parse = |text: &str| parse(text).map_err(|e| e.to_string());
    let base = match base {
        Some(text) => parse(text)?,
        None => Artist::default(),
    };
    let a = parse(ours)?;
    let b = parse(theirs)?;

    let (plays, last) = merge_count(
        (base.plays, base.last.as_deref()),
        (a.plays, a.last.as_deref()),
        (b.plays, b.last.as_deref()),
        today,
    );
    let weight = if (a.weight - base.weight).abs() > 1e-6 { a.weight } else { b.weight };
    let blacklisted = merge_flag(base.blacklisted, a.blacklisted, b.blacklisted);
    let unliked = merge_flag(base.unliked, a.unliked, b.unliked);
    let added = merge_flag(base.added, a.added, b.added);
    let withdrawn = merge_flag(base.withdrawn, a.withdrawn, b.withdrawn);
    // the earliest day either side knows: added once is added since then
    let added_on = match (a.added_on.clone(), b.added_on.clone()) {
        (Some(x), Some(y)) => Some(x.min(y)),
        (x, y) => x.or(y),
    };
    let starts = (a.starts + b.starts).saturating_sub(base.starts);

    let mut keys: Vec<&String> = base.tops.keys().chain(a.tops.keys()).chain(b.tops.keys()).collect();
    keys.sort();
    keys.dedup();
    let mut tops = BTreeMap::new();
    for key in keys {
        let bt = base.tops.get(key).cloned().unwrap_or_default();
        // a side that never saw this top left it as the base had it
        let at = a.tops.get(key).cloned().unwrap_or_else(|| bt.clone());
        let tt = b.tops.get(key).cloned().unwrap_or_else(|| bt.clone());
        let (plays, last) = merge_count(
            (bt.plays, bt.last.as_deref()),
            (at.plays, at.last.as_deref()),
            (tt.plays, tt.last.as_deref()),
            today,
        );
        let liked = merge_flag(bt.liked, at.liked, tt.liked);
        tops.insert(
            key.clone(),
            Top {
                plays,
                last,
                liked,
                albums: if liked { merge_set(&bt.albums, &at.albums, &tt.albums) } else { Vec::new() },
                skipped: (at.skipped + tt.skipped).saturating_sub(bt.skipped),
                blacklisted: merge_flag(bt.blacklisted, at.blacklisted, tt.blacklisted),
                top: moved(&bt.top, &at.top, &tt.top),
            },
        );
    }
    // the albums (0063): listens as counters, the like as a flag
    let mut keys: Vec<&String> = base.albums.keys().chain(a.albums.keys()).chain(b.albums.keys()).collect();
    keys.sort();
    keys.dedup();
    let mut albums = BTreeMap::new();
    for key in keys {
        let br = base.albums.get(key).cloned().unwrap_or_default();
        let ar = a.albums.get(key).cloned().unwrap_or_else(|| br.clone());
        let tr = b.albums.get(key).cloned().unwrap_or_else(|| br.clone());
        let (plays, last) = merge_count(
            (br.plays, br.last.as_deref()),
            (ar.plays, ar.last.as_deref()),
            (tr.plays, tr.last.as_deref()),
            today,
        );
        let liked = merge_flag(br.liked, ar.liked, tr.liked);
        let liked_on = if liked { merge_day(&br.liked_on, &ar.liked_on, &tr.liked_on) } else { None };
        let record = Record { plays, last, liked, liked_on };
        if record != Record::default() {
            albums.insert(key.clone(), record);
        }
    }
    // my links (0055), three ways, field by field: what one side added it
    // keeps, what one side removed goes, and a field both moved follows
    // the side that left the base
    let mut keys: Vec<&String> = base.links.keys().chain(a.links.keys()).chain(b.links.keys()).collect();
    keys.sort();
    keys.dedup();
    let mut links = BTreeMap::new();
    for key in keys {
        let was = base.links.get(key);
        let kept = match (a.links.get(key), b.links.get(key)) {
            (Some(x), Some(y)) => Some(match was {
                Some(w) => {
                    let removed = moved(&w.removed, &x.removed, &y.removed);
                    MyLink {
                        strength: moved(&w.strength, &x.strength, &y.strength),
                        how: moved(&w.how, &x.how, &y.how),
                        why: moved(&w.why, &x.why, &y.why),
                        removed,
                        added_on: if removed { None } else { merge_day(&w.added_on, &x.added_on, &y.added_on) },
                    }
                }
                // drawn on both sides since: ours, tied since the earliest
                None => MyLink { added_on: if x.removed { None } else { merge_day(&None, &x.added_on, &y.added_on) }, ..x.clone() },
            }),
            // one side alone: an addition if the base did not have it, a
            // return to the reference's by the other if it did — unless
            // the side that kept it changed it since
            (Some(x), None) => (!was.is_some_and(|w| w.says(x))).then(|| x.clone()),
            (None, Some(y)) => (!was.is_some_and(|w| w.says(y))).then(|| y.clone()),
            (None, None) => None,
        };
        if let Some(link) = kept {
            links.insert(key.clone(), link);
        }
    }

    // a refusal is a decision, and nothing takes one back: both sides'
    // add up, the earliest day kept
    let mut declined = a.declined.clone();
    for (anchor, day) in &b.declined {
        declined
            .entry(anchor.clone())
            .and_modify(|kept| {
                if day < kept {
                    *kept = day.clone();
                }
            })
            .or_insert_with(|| day.clone());
    }

    toml::to_string_pretty(&Artist { plays, last, weight, blacklisted, unliked, added, withdrawn, added_on, starts, tops, albums, links, connections: BTreeMap::new(), declined })
        .map_err(|e| e.to_string())
}

/// A counter and its date: the side that did not move yields to the other;
/// when both moved, what each added since the base adds up — all three
/// decayed to today first, so the half-life is applied once.
fn merge_count(
    base: (f64, Option<&str>),
    a: (f64, Option<&str>),
    b: (f64, Option<&str>),
    today: i64,
) -> (f64, Option<String>) {
    let same = |x: (f64, Option<&str>), y: (f64, Option<&str>)| (x.0 - y.0).abs() < 1e-9 && x.1 == y.1;
    if same(a, base) {
        return (b.0, b.1.map(str::to_string));
    }
    if same(b, base) {
        return (a.0, a.1.map(str::to_string));
    }
    let plays = (decay(a.0, a.1, today) + decay(b.0, b.1, today) - decay(base.0, base.1, today)).max(0.0);
    // ISO dates compare as strings; None sorts first
    let last = a.1.max(b.1).map(str::to_string);
    (plays, last)
}

/// A flag set on either side since the base holds: a ban or a like is a
/// decision, and two machines cannot un-decide each other silently.
/// A value both sides may have moved: the side that left the base wins,
/// ours when both did.
fn moved<T: PartialEq + Clone>(base: &T, a: &T, b: &T) -> T {
    if a != base { a.clone() } else { b.clone() }
}

/// The day of a like or a link (0100): a side that has none yields — an
/// older forkstify drops what it does not know —, the side that moved it
/// wins, the earliest when both did.
fn merge_day(base: &Option<String>, a: &Option<String>, b: &Option<String>) -> Option<String> {
    match (a, b) {
        (Some(_), Some(y)) if a == base => Some(y.clone()),
        (Some(x), Some(_)) if b == base => Some(x.clone()),
        (Some(x), Some(y)) => Some(x.min(y).clone()),
        (x, y) => x.clone().or_else(|| y.clone()),
    }
}

/// A set three ways (0062): what one side added is kept, what one side
/// took out goes. Sorted.
fn merge_set(base: &[String], a: &[String], b: &[String]) -> Vec<String> {
    let mut out: Vec<String> = a
        .iter()
        .chain(b)
        .filter(|x| !base.contains(x) || (a.contains(x) && b.contains(x)))
        .cloned()
        .collect();
    out.sort();
    out.dedup();
    out
}

fn merge_flag(base: bool, a: bool, b: bool) -> bool {
    if a != base {
        a
    } else if b != base {
        b
    } else {
        base
    }
}

/// `plays` as it stands today, the half-life applied to the gap.
fn decay(plays: f64, last: Option<&str>, today: i64) -> f64 {
    match last.and_then(from_iso) {
        Some(day) => plays * 0.5f64.powf((today - day).max(0) as f64 / tuning().plays_half_life),
        None => plays,
    }
}

fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

fn today() -> i64 {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    secs / 86_400
}

/// Today's date, in ISO. An edit carries it in its note: that is what
/// later tells where a line of a card came from.
pub fn today_iso() -> String {
    iso(today())
}

/// Days since the epoch → `YYYY-MM-DD`, and back. Hinnant's civil-date
/// algorithm: no dependency for what is two dozen lines of arithmetic.
fn iso(days: i64) -> String {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
}

fn from_iso(text: &str) -> Option<i64> {
    let mut parts = text.split('-');
    let y: i64 = parts.next()?.parse().ok()?;
    let m: i64 = parts.next()?.parse().ok()?;
    let d: i64 = parts.next()?.parse().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

#[cfg(test)]
mod taste_tests {
    use super::*;

    /// 14/09/2026: an artist heard today steps back as a branch head, one
    /// never heard is fully ready, and the step-back fades over days.
    #[test]
    fn artist_freshness_steps_back_the_recent_and_recovers() {
        let mut learned = Learned::blank();
        assert_eq!(learned.artist_freshness("the-cure"), 1.0, "never heard: ready");
        learned.played("the-cure", "A Forest");
        let today = learned.artist_freshness("the-cure");
        assert!((today - tuning().artist_cooldown_floor).abs() < 1e-6, "heard today: floor");
        // a few days on, more than half recovered
        learned.artists.get_mut("the-cure").unwrap().last = Some(iso(learned.today - 8));
        assert!(learned.artist_freshness("the-cure") > 0.7, "a week later: mostly back");
    }

    /// 0012 §2: played today, a track keeps only a tenth of its weight;
    /// never played, it keeps it whole; a week later, it has got more than
    /// half of it back.
    #[test]
    fn the_cooldown_penalizes_the_recent_and_fades_with_time() {
        let mut learned = Learned::blank();
        assert_eq!(learned.freshness("the-cure", "A Forest"), 1.0);
        learned.played("the-cure", "A Forest");
        assert!((learned.freshness("the-cure", "A Forest") - tuning().track_cooldown_floor).abs() < 1e-6);
        // a week later
        learned.today += 7;
        let week = learned.freshness("the-cure", "A Forest");
        assert!((week - 0.55).abs() < 0.01, "{week}");
        learned.today += 23;
        assert!(learned.freshness("the-cure", "A Forest") > 0.9);
    }

    /// 0018: liking and skipping are the two gestures of taste, and one
    /// undoes the other.
    #[test]
    fn the_opposite_gesture_cancels_the_previous_one() {
        let mut learned = Learned::blank();
        learned.skip_track("the-cure", "A Forest");
        learned.skip_track("the-cure", "A Forest");
        assert_eq!(learned.skipped("the-cure", "A Forest"), 2);
        learned.like_track("the-cure", "A Forest");
        assert_eq!(learned.skipped("the-cure", "A Forest"), 0);
        assert_eq!(learned.liked_tracks("the-cure"), vec!["A Forest"]);
        learned.skip_track("the-cure", "A Forest");
        assert!(learned.liked_tracks("the-cure").is_empty());
    }
}

#[cfg(test)]
mod merge_tests {
    use super::*;

    const BASE: &str = "plays = 3.0\nlast = \"2026-09-06\"\nweight = 1.0\n\n[tops.\"A Forest\"]\nplays = 1.0\nlast = \"2026-09-06\"\n";

    /// 0055: my links cross two machines field by field — added on one
    /// side they stay, a field moved on one side wins, a link taken back
    /// to the reference's on one side is gone, not resurrected.
    #[test]
    fn my_links_survive_a_merge_between_machines() {
        let card = |lines: &str| format!("plays = 1.0\nweight = 1.0\n{lines}");
        let base = card("\n[links.beirut]\nstrength = 4\n");
        let ours = card("\n[links.beirut]\nstrength = 4\nwhy = [\"late-night\"]\n\n[links.peter-kernel]\nstrength = 5\n");
        let theirs = card("\n[links.beirut]\nstrength = 2\n");
        let merged = merge_artist(Some(&base), &ours, &theirs).expect("merged");
        let artist = parse(&merged).expect("reads back");
        assert_eq!(artist.links["peter-kernel"].strength, 5, "the new one stays: {merged}");
        assert_eq!(artist.links["beirut"].strength, 2, "the side that moved the strength: {merged}");
        assert_eq!(artist.links["beirut"].why, vec!["late-night".to_string()], "and the one that gave a why: {merged}");

        let dropped = merge_artist(Some(&base), &card(""), &base).expect("merged");
        assert!(parse(&dropped).unwrap().links.is_empty(), "back to the reference's stays so: {dropped}");
    }

    /// Before 0055, `ac` wrote `[connections]`: read, they are links.
    #[test]
    fn the_connections_of_before_are_links() {
        let artist = parse("plays = 1.0\n\n[connections]\nbeirut = 4\n").unwrap();
        assert_eq!(artist.links["beirut"], MyLink { strength: 4, ..Default::default() });
        let written = toml::to_string_pretty(&artist).unwrap();
        assert!(!written.contains("connections") && written.contains("[links.beirut]"), "{written}");
    }

    /// `:suggest` (2026-10-07): a refusal made on either machine holds
    /// on both — nothing takes one back.
    #[test]
    fn refusals_add_up_across_machines() {
        let card = |lines: &str| format!("plays = 1.0\nweight = 1.0\n\n[declined]\n{lines}");
        let base = card("");
        let ours = card("zebda = \"2026-10-07\"\n");
        let theirs = card("mano-negra = \"2026-10-06\"\nzebda = \"2026-10-05\"\n");
        let merged = merge_artist(Some(&base), &ours, &theirs).expect("merged");
        let artist: Artist = toml::from_str(&merged).expect("reads back");
        assert_eq!(artist.declined.len(), 2, "{merged}");
        assert_eq!(artist.declined["zebda"], "2026-10-05", "the earliest day: {merged}");
    }

    #[test]
    fn plays_from_two_machines_add_up() {
        let ours = "plays = 5.0\nlast = \"2026-09-07\"\nweight = 1.0\n\n[tops.\"A Forest\"]\nplays = 2.0\nlast = \"2026-09-07\"\n\n[tops.Push]\nplays = 1.0\nlast = \"2026-09-07\"\n";
        let theirs = "plays = 4.0\nlast = \"2026-09-07\"\nweight = 1.0\n\n[tops.\"A Forest\"]\nplays = 1.0\nlast = \"2026-09-06\"\n\n[tops.Lullaby]\nplays = 1.0\nlast = \"2026-09-07\"\nliked = true\n";
        let today = from_iso("2026-09-07").unwrap();
        let merged = merge_artist_at(Some(BASE), ours, theirs, today).unwrap();
        let artist: Artist = toml::from_str(&merged).unwrap();
        // 5 + 4 − 3 (decayed one day): each side counted two plays
        assert!((artist.plays - 6.0).abs() < 0.02, "{}", artist.plays);
        assert_eq!(artist.last.as_deref(), Some("2026-09-07"));
        // one side did not touch A Forest: the other wins as is
        assert_eq!(artist.tops["A Forest"].plays, 2.0);
        // a top new on each side comes in as is
        assert_eq!(artist.tops["Push"].plays, 1.0);
        assert_eq!(artist.tops["Lullaby"].plays, 1.0);
        assert!(artist.tops["Lullaby"].liked);
        // and the file comes out sorted, like every other
        let a = merged.find("A Forest").unwrap();
        let l = merged.find("Lullaby").unwrap();
        let p = merged.find("Push").unwrap();
        assert!(a < l && l < p, "{merged}");
    }

    #[test]
    fn a_ban_on_one_side_wins_and_the_weight_follows_who_moved() {
        let ours = "plays = 3.0\nlast = \"2026-09-06\"\nweight = 0.7\n\n[tops.\"A Forest\"]\nplays = 1.0\nlast = \"2026-09-06\"\n";
        let theirs = "plays = 3.0\nlast = \"2026-09-06\"\nweight = 1.0\nblacklisted = true\n\n[tops.\"A Forest\"]\nplays = 1.0\nlast = \"2026-09-06\"\nblacklisted = true\n";
        let today = from_iso("2026-09-07").unwrap();
        let artist: Artist =
            toml::from_str(&merge_artist_at(Some(BASE), ours, theirs, today).unwrap()).unwrap();
        assert!(artist.blacklisted);
        assert!(artist.tops["A Forest"].blacklisted);
        assert!((artist.weight - 0.7).abs() < 1e-6);
        // nothing more was played: the count does not move
        assert_eq!(artist.plays, 3.0);
    }

    /// 0061: the day an artist is added is kept from the first gesture
    /// only, never for one already in the library; two machines keep the
    /// earliest day, and their journey starts add up.
    #[test]
    fn the_added_day_and_the_starts() {
        let mut learned = Learned::blank().with_library(&[("calexico", 10.0)]);
        learned.add_artist("lamb");
        assert_eq!(learned.added_days("lamb"), Some(0));
        learned.age(4);
        learned.like_artist("lamb");
        assert_eq!(learned.added_days("lamb"), Some(4), "added once, dated once");
        learned.like_track("calexico", "Alone Again Or");
        assert_eq!(learned.added_days("calexico"), None, "in the library already: not new");
        learned.exclude_artist("lamb");
        assert_eq!(learned.added_days("lamb"), None, "excluded: not new any more");

        let base = "plays = 0.0\nweight = 1.0\nstarts = 1\n";
        let ours = "plays = 0.0\nweight = 1.0\nstarts = 3\nadded = true\nadded_on = \"2026-12-10\"\n";
        let theirs = "plays = 0.0\nweight = 1.0\nstarts = 2\nadded = true\nadded_on = \"2026-12-08\"\n";
        let artist: Artist = toml::from_str(&merge_artist_at(Some(base), ours, theirs, from_iso("2026-12-12").unwrap()).unwrap()).unwrap();
        assert_eq!(artist.starts, 4);
        assert_eq!(artist.added_on.as_deref(), Some("2026-12-08"));
    }

    #[test]
    fn without_an_ancestor_both_sides_add_up() {
        let ours = "plays = 1.0\nlast = \"2026-09-07\"\nweight = 1.0\n";
        let theirs = "plays = 2.0\nlast = \"2026-09-07\"\nweight = 1.0\n";
        let today = from_iso("2026-09-07").unwrap();
        let artist: Artist = toml::from_str(&merge_artist_at(None, ours, theirs, today).unwrap()).unwrap();
        assert_eq!(artist.plays, 3.0);
    }
}

#[cfg(any(test, feature = "test-support"))]
impl Learned {
    /// A blank layer for tests — the terminal's too, through the
    /// `test-support` feature. Its root is a temp dir: measures may write,
    /// nobody reads it back.
    pub fn blank() -> Learned {
        Learned {
            root: std::env::temp_dir().join("forkstify-tests"),
            artists: HashMap::new(),
            seed: HashMap::new(),
            seed_max: 1.0,
            seed_names: HashMap::new(), seed_spotify: HashMap::new(),
            seed_liked: HashSet::new(),
            patches: Vec::new(),
            today: 20_000,
        }
    }

    /// A harvested library, by slug and score: added without a flag, its
    /// familiarity the score over the best one.
    pub fn with_library(mut self, rows: &[(&str, f64)]) -> Learned {
        for (slug, score) in rows {
            self.seed.insert(slug.to_string(), *score);
        }
        self.seed_max = self.seed.values().copied().fold(1.0, f64::max);
        self
    }

    /// Time passes.
    pub fn age(&mut self, days: i64) {
        self.today += days;
    }
}

#[cfg(test)]
mod tests {
    /// An album's like and listens (0063): apart from its tracks, merged
    /// as counters and a flag, a cooldown once heard.
    #[test]
    fn an_album_is_liked_and_listened_apart() {
        let mut learned = Learned::blank();
        assert!(!learned.album_liked("odezenne", "Au baccara"));
        learned.like_album("odezenne", "Au baccara");
        assert!(learned.album_liked("odezenne", "Au baccara"));
        assert!(learned.liked_tracks("odezenne").is_empty(), "nothing said of its tracks");
        assert_eq!(learned.liked_albums_all(), vec![("odezenne".to_string(), "Au baccara".to_string())]);
        assert_eq!(learned.album_freshness("odezenne", "Au baccara"), 1.0);
        learned.album_listened("odezenne", "Au baccara");
        assert_eq!(learned.album_stats("odezenne", "Au baccara"), (1.0, Some(0)));
        assert!((learned.album_freshness("odezenne", "Au baccara") - tuning().album_cooldown_floor).abs() < 1e-6);
        learned.unlike_album("odezenne", "Au baccara");
        assert!(!learned.album_liked("odezenne", "Au baccara"));

        // merged: a like on one side, a listen on both
        let base = "plays = 0.0\nweight = 1.0\n";
        let mine = "plays = 0.0\nweight = 1.0\n\n[albums.Dolziger]\nliked = true\n";
        let theirs = "plays = 0.0\nweight = 1.0\n\n[albums.Dolziger]\nplays = 1.0\nlast = \"2026-12-01\"\n";
        let merged: Artist = toml::from_str(&merge_artist_at(Some(base), mine, theirs, 20_000).unwrap()).unwrap();
        let record = &merged.albums["Dolziger"];
        assert!(record.liked);
        assert_eq!(record.last.as_deref(), Some("2026-12-01"));
    }

    /// The albums of a like, three ways (0062): an album added on one
    /// machine is kept, one taken back on the other goes.
    #[test]
    fn the_albums_of_a_like_merge_as_a_set() {
        let v = |xs: &[&str]| xs.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let base = v(&["Jagged Little Pill"]);
        let mine = v(&["Jagged Little Pill", "MTV Unplugged"]);
        let theirs = v(&[]);
        assert_eq!(merge_set(&base, &mine, &theirs), v(&["MTV Unplugged"]));
        assert_eq!(merge_set(&base, &base, &base), base);
    }

    /// 0102: a ♥ on a track adds the artist and does not like it; only
    /// "more often" on the artist does. `:suggest` still reads the track's.
    #[test]
    fn a_liked_track_does_not_like_its_artist() {
        let mut learned = Learned::blank();
        assert!(!learned.liked("the-cure", "The Cure"));
        learned.like_track("the-cure", "A Forest");
        assert!(!learned.liked("the-cure", "The Cure"));
        assert!(learned.is_added("the-cure", "The Cure"));
        assert!(learned.liked_or_a_track("the-cure", "The Cure"));
        learned.skip_track("the-cure", "A Forest");
        assert!(!learned.liked_or_a_track("the-cure", "The Cure"));
        learned.like_artist("the-cure");
        assert!(learned.liked("the-cure", "The Cure"));
        // "less often" takes the artist out of the liked, even with
        // a ♥ on a track; "more often" brings it back
        learned.like_track("the-cure", "A Forest");
        learned.skip_artist("the-cure");
        assert!(!learned.liked("the-cure", "The Cure"));
        assert!(!learned.liked_or_a_track("the-cure", "The Cure"));
        learned.like_artist("the-cure");
        assert!(learned.liked("the-cure", "The Cure"));
    }

    use super::*;

    #[test]
    fn dates_round_trip() {
        for day in [0, 1, 19_000, 20_700, 25_000, -1, -700] {
            assert_eq!(from_iso(&iso(day)), Some(day), "jour {day}");
        }
        assert_eq!(iso(0), "1970-01-01");
        assert_eq!(from_iso("2026-09-05").map(iso).as_deref(), Some("2026-09-05"));
    }

    #[test]
    fn the_half_life_is_six_months() {
        let day = from_iso("2026-01-01").unwrap();
        // same day: nothing has decayed
        assert!((decay(8.0, Some("2026-01-01"), day) - 8.0).abs() < 1e-9);
        // one half-life later: half of it is left
        let later = day + tuning().plays_half_life as i64;
        assert!((decay(8.0, Some("2026-01-01"), later) - 4.0).abs() < 0.02);
        // two half-lives: a quarter
        let much_later = day + 2 * tuning().plays_half_life as i64;
        assert!((decay(8.0, Some("2026-01-01"), much_later) - 2.0).abs() < 0.02);
        // no date is no decay
        assert_eq!(decay(3.0, None, later), 3.0);
    }

    /// The on-disk shape is a public interface (0014): it must survive a
    /// round trip, and stay readable by hand.
    #[test]
    fn the_on_disk_format_round_trips() {
        let mut artist = Artist { plays: 12.4, last: Some("2026-09-04".into()), weight: 0.8, ..Default::default() };
        artist.tops.insert(
            "A Forest".into(),
            Top { plays: 5.0, last: Some("2026-09-04".into()), liked: true, albums: Vec::new(), skipped: 2, blacklisted: false, top: None },
        );
        let text = toml::to_string_pretty(&artist).expect("serializable");
        assert!(text.contains("plays = 12.4"), "{text}");
        assert!(text.contains("[tops.\"A Forest\"]"), "{text}");
        // default values do not clutter the file
        assert!(!text.contains("blacklisted"), "{text}");

        let back: Artist = toml::from_str(&text).expect("relisible");
        assert_eq!(back.plays, 12.4);
        assert_eq!(back.weight, 0.8);
        assert_eq!(back.tops["A Forest"].skipped, 2);
        assert!(back.tops["A Forest"].liked);

        // an empty file is still a neutral artist, not an error
        let neuf: Artist = toml::from_str("").expect("empty reads back");
        assert_eq!(neuf.weight, 1.0);
        assert!(!neuf.blacklisted);
    }

    #[test]
    fn the_seed_is_found_by_slug_when_the_name_changed() {
        // "Kanye West" in the Spotify library, "Ye" on the `kanye-west`
        // card: same artist, same familiarity (Joel, 10/09/2026)
        let mut seed = HashMap::new();
        seed.insert("kanye-west".to_string(), 10.0);
        let mut seed_liked = HashSet::new();
        seed_liked.insert("kanye-west".to_string());
        let learned = Learned {
            root: PathBuf::from("/nonexistent"),
            artists: HashMap::new(),
            seed,
            seed_max: 10.0,
            seed_names: HashMap::new(), seed_spotify: HashMap::new(),
            seed_liked,
            patches: Vec::new(),
            today: 20_000,
        };
        assert_eq!(learned.familiarity01("kanye-west", "Ye"), 1.0);
        assert_eq!(learned.familiarity01("", "Kanye West"), 1.0);
        assert!(learned.liked("kanye-west", "Ye"));
        assert!(learned.liked("", "Kanye West"));
        assert_eq!(learned.familiarity01("drake", "Drake"), 0.0);
    }

    #[test]
    fn added_is_the_library_a_like_or_the_gesture_and_excluded_wins() {
        // a score of 1 against a top of 81: familiarity 0, added all the
        // same — the import is the gesture (0053)
        let mut seed = HashMap::new();
        seed.insert("calexico".to_string(), 81.0);
        seed.insert("low".to_string(), 1.0);
        let mut learned = Learned {
            root: PathBuf::from("/nonexistent"),
            artists: HashMap::new(),
            seed,
            seed_max: 81.0,
            seed_names: HashMap::new(), seed_spotify: HashMap::new(),
            seed_liked: HashSet::new(),
            patches: Vec::new(),
            today: 20_000,
        };
        assert_eq!((learned.familiarity01("low", "Low") * 5.0).round(), 0.0);
        assert!(learned.is_added("low", "Low"));
        assert!(learned.is_added("", "Calexico"));
        assert!(!learned.is_added("drake", "Drake"), "the reference's: to discover");
        learned.played("drake", "Hotline Bling");
        assert!(!learned.is_added("drake", "Drake"), "a listen alone does not add");
        learned.like_track("drake", "Hotline Bling");
        assert!(learned.is_added("drake", "Drake"), "a like adds");
        learned.add_artist("sade");
        assert!(learned.is_added("sade", "Sade"));
        learned.exclude_artist("low");
        assert!(!learned.is_added("low", "Low"), "excluded wins over the library");
        learned.include_artist("low");
        assert!(learned.is_added("low", "Low"));
        // 0089: taken out, back to discover — over the library too, until
        // a gesture adds it again, dated anew
        learned.withdraw_artist("calexico");
        assert!(!learned.is_added("calexico", "Calexico"), "withdrawn wins over the library");
        learned.withdraw_artist("sade");
        assert!(!learned.is_added("sade", "Sade"));
        learned.like_track("sade", "Smooth Operator");
        assert!(learned.is_added("sade", "Sade"), "a like adds it back");
        learned.add_artist("calexico");
        assert!(learned.is_added("calexico", "Calexico"));
        assert!(learned.artists["calexico"].added_on.is_some());
    }

    /// 0057: my tops over the card's — one taken out, one added — the
    /// same twice over, and a change on one machine kept by the merge.
    #[test]
    fn my_tops_are_laid_over_the_card() {
        let card = vec!["A".to_string(), "B".to_string()];
        let mut learned = Learned::blank();
        learned.set_top("x", "B", Some(false));
        learned.set_top("x", "C", Some(true));
        let tops = learned.tops_over("x", &card);
        assert_eq!(tops, vec!["A".to_string(), "C".to_string()]);
        assert_eq!(learned.tops_over("x", &tops), tops, "idempotent");
        assert!(learned.tops_changed("x"));
        let base = "plays = 1.0\n";
        let ours = toml::to_string(&learned.artists["x"]).unwrap();
        let merged = parse(&merge_artist(Some(base), &ours, base).unwrap()).unwrap();
        assert_eq!(merged.tops["B"].top, Some(false));
        assert_eq!(merged.tops["C"].top, Some(true));
        assert!(learned.reset_tops("x"));
        assert_eq!(learned.tops_over("x", &card), card);
        assert!(!learned.tops_changed("x"));
    }

    /// 0055: my links are laid over the cards' — one replaced, one
    /// removed, one drawn the other way round — and the cards' pairs I
    /// touched are remembered.
    #[test]
    fn my_links_are_laid_over_the_cards() {
        let card = |links: &str| toml::from_str::<crate::catalog::Card>(&format!("format = 1\nname = \"x\"\nmbid = \"m\"\nlinks = [{links}]\n")).unwrap();
        let mut catalog = crate::catalog::Catalog {
            cards: HashMap::from([
                ("a".to_string(), card("{ to = \"b\", type = \"similar\" }, { to = \"c\", type = \"scene\" }")),
                ("b".to_string(), card("")),
                ("c".to_string(), card("")),
                ("d".to_string(), card("")),
            ]),
            proximities: HashMap::new(),
            vectors: HashMap::new(),
            replaced: Default::default(),
            horizon: None,
        };
        let mut learned = Learned::blank();
        learned.set_link("b", "a", MyLink { strength: 5, why: vec!["late-night".into()], ..Default::default() });
        learned.set_link("a", "c", MyLink { removed: true, ..Default::default() });
        learned.set_link("d", "a", MyLink { strength: 2, how: Some("scene".into()), ..Default::default() });
        learned.weave_into(&mut catalog);
        assert!(catalog.cards["a"].links.is_empty(), "the cards' links between the pairs went");
        let ba = &catalog.cards["b"].links[0];
        assert!(ba.mine && ba.to == "a" && ba.proximity == Some(5) && ba.kind == crate::catalog::MINE && ba.note.as_deref() == Some("late-night"));
        let da = &catalog.cards["d"].links[0];
        assert!(da.mine && da.kind == "scene" && da.proximity == Some(2));
        assert!(catalog.replaced.contains(&crate::catalog::pair("a", "b")) && catalog.replaced.contains(&crate::catalog::pair("a", "c")));
        assert!(!catalog.replaced.contains(&crate::catalog::pair("a", "d")));
    }

    /// 0067, 6: the cards, then the patches in their order — a later one
    /// winning —, then mine, which always wins.
    #[test]
    fn patches_lie_between_the_cards_and_mine() {
        let card = |links: &str| toml::from_str::<crate::catalog::Card>(&format!("format = 1\nname = \"x\"\nmbid = \"m\"\nlinks = [{links}]\n")).unwrap();
        let catalog = || crate::catalog::Catalog {
            cards: HashMap::from([
                ("a".to_string(), card("{ to = \"b\", type = \"similar\" }")),
                ("b".to_string(), card("")),
                ("c".to_string(), card("")),
            ]),
            proximities: HashMap::new(),
            vectors: HashMap::new(),
            replaced: Default::default(),
            horizon: None,
        };
        let patch = |name: &str, links: &str| {
            let text = format!("format = 1\nname = \"{name}\"\nkind = \"style\"\nby = \"me\"\nversion = 1\n\n[artists]\na = \"1\"\nb = \"2\"\nc = \"3\"\n\n{links}");
            crate::patch::Applied { slug: name.to_lowercase(), patch: crate::patch::parse(&text).unwrap(), order: 0, follow: true, source: "reference".into(), text }
        };
        let mut learned = Learned::blank();
        learned.patches = vec![
            patch("First", "[[links]]\nfrom = \"a\"\nto = \"b\"\nstrength = 2\nhow = \"scene\"\n\n[[links]]\nfrom = \"b\"\nto = \"c\"\nstrength = 3\n"),
            patch("Second", "[[links]]\nfrom = \"b\"\nto = \"a\"\nstrength = 5\n\n[[links]]\nfrom = \"c\"\nto = \"b\"\nremoved = true\n"),
        ];
        let mut woven = catalog();
        learned.weave_into(&mut woven);
        assert!(woven.cards["a"].links.is_empty(), "the card's link replaced");
        let ba = &woven.cards["b"].links;
        assert_eq!(ba.len(), 1, "the second patch removed b–c");
        assert!(ba[0].to == "a" && ba[0].proximity == Some(5) && ba[0].kind == crate::patch::KIND && ba[0].patch.as_deref() == Some("Second"));

        // my catalog without the second one, to show what it changes
        let mut without = catalog();
        learned.weave_except(&mut without, Some("second"));
        assert_eq!(without.cards["a"].links[0].patch.as_deref(), Some("First"));
        assert_eq!(without.cards["b"].links[0].to, "c");

        // mine over both
        learned.set_link("a", "b", MyLink { strength: 1, ..Default::default() });
        let mut mine = catalog();
        learned.weave_into(&mut mine);
        assert!(mine.cards["b"].links.is_empty());
        let ab = &mine.cards["a"].links[0];
        assert!(ab.mine && ab.patch.is_none() && ab.proximity == Some(1));
    }

    #[test]
    fn the_migration_adds_what_was_played_liked_or_connected() {
        let mut learned = Learned::blank();
        learned.played("a", "x");
        learned.set_link("b", "c", MyLink { strength: 3, ..Default::default() });
        learned.exclude_artist("d");
        learned.played("d", "y");
        learned.artists.insert("e".to_string(), Artist::default());
        assert_eq!(learned.migrate_added(), 3);
        for slug in ["a", "b", "c"] {
            assert!(learned.is_added(slug, slug), "{slug}");
        }
        assert!(!learned.is_added("d", "d") && !learned.is_added("e", "e"));
        assert_eq!(learned.migrate_added(), 0, "once");
    }

    #[test]
    fn weights_stay_within_bounds() {
        let mut learned =
            Learned { root: PathBuf::from("/nonexistent"), artists: HashMap::new(),
                      seed: HashMap::new(), seed_max: 1.0,
                      seed_names: HashMap::new(), seed_spotify: HashMap::new(), seed_liked: HashSet::new(), patches: Vec::new(), today: 20_000 };
        for _ in 0..40 {
            learned.skip_artist("x");
        }
        assert!(learned.weight("x") >= tuning().weight_floor);
        for _ in 0..80 {
            learned.like_artist("x");
        }
        assert!(learned.weight("x") <= tuning().weight_ceiling);
    }

    /// 0079 §1: the hub computes familiarity in PHP; both read the same
    /// cases, written once beside the hub's tests.
    #[test]
    fn familiarity_is_the_hubs() {
        let cases: serde_json::Value =
            serde_json::from_str(include_str!("../../hub/application/tests/fixtures/familiarity.json")).expect("cases");
        for case in cases["cases"].as_array().expect("a list") {
            let mut learned = Learned::blank();
            learned.today = from_iso(case["today"].as_str().unwrap()).unwrap();
            learned.artists.insert("x".to_string(), parse(case["learned"].as_str().unwrap()).expect("learned"));
            let got = learned.familiarity01("x", "X");
            let want = case["familiarity"].as_f64().unwrap() as f32;
            assert!((got - want).abs() < 1e-4, "{}: {got} ≠ {want}", case["case"]);
            assert_eq!((got * 5.0).round() as u64, case["of_5"].as_u64().unwrap(), "{}", case["case"]);
        }
    }

    #[test]
    fn a_like_and_a_link_keep_their_day() {
        let dir = std::env::temp_dir().join(format!("forkstify-days-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut learned = Learned::load(&dir);
        learned.like_album("a", "One");
        assert_eq!(learned.artists["a"].albums["One"].liked_on, Some(today_iso()));
        // liked again, or a link changed: the first day stays
        learned.artists.get_mut("a").unwrap().albums.get_mut("One").unwrap().liked_on = Some("2026-10-01".into());
        learned.like_album("a", "One");
        assert_eq!(learned.artists["a"].albums["One"].liked_on.as_deref(), Some("2026-10-01"));
        learned.unlike_album("a", "One");
        assert_eq!(learned.artists["a"].albums["One"].liked_on, None);

        learned.set_link("a", "b", MyLink { strength: 3, ..Default::default() });
        assert_eq!(learned.artists["a"].links["b"].added_on, Some(today_iso()));
        learned.artists.get_mut("a").unwrap().links.get_mut("b").unwrap().added_on = Some("2026-10-01".into());
        learned.set_link("b", "a", MyLink { strength: 5, ..Default::default() });
        assert_eq!(learned.artists["a"].links["b"].added_on.as_deref(), Some("2026-10-01"));
        learned.set_link("a", "b", MyLink { removed: true, ..Default::default() });
        assert_eq!(learned.artists["a"].links["b"].added_on, None);
        // a link whose day is not known does not take the day of its change
        learned.carry_link("a", "c", MyLink { strength: 2, ..Default::default() });
        learned.set_link("a", "c", MyLink { strength: 4, ..Default::default() });
        assert_eq!(learned.artists["a"].links["c"].added_on, None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_days_merge() {
        let file = |album: &str, link: &str| format!("plays = 0.0\nweight = 1.0\n\n[albums.One]\nliked = true\n{album}\n[links.b]\nstrength = 3\n{link}");
        let on = |key: &str, day: &str| format!("{key} = \"{day}\"\n");
        let bare = file("", "");
        let early = file(&on("liked_on", "2026-10-01"), &on("added_on", "2026-10-02"));
        let late = file(&on("liked_on", "2026-11-01"), &on("added_on", "2026-11-02"));
        let days = |base: Option<&str>, a: &str, b: &str| {
            let m = parse(&merge_artist(base, a, b).unwrap()).unwrap();
            (m.albums["One"].liked_on.clone().unwrap_or_default(), m.links["b"].added_on.clone().unwrap_or_default())
        };
        let (first, second) = (("2026-10-01".to_string(), "2026-10-02".to_string()), ("2026-11-01".to_string(), "2026-11-02".to_string()));
        assert_eq!(days(None, &late, &early), first);
        // an older forkstify dropped them on one side
        assert_eq!(days(Some(&early), &bare, &early), first);
        // liked and tied again on one side since the base
        assert_eq!(days(Some(&early), &late, &early), second);
        // a day found on one side does not bring back a link the other forgot
        let gone = "plays = 0.0\nweight = 1.0\n";
        assert!(parse(&merge_artist(Some(&bare), &early, gone).unwrap()).unwrap().links.is_empty());
    }
}

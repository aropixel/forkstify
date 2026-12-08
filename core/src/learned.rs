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
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub skipped: u32,
    #[serde(default, skip_serializing_if = "is_false")]
    pub blacklisted: bool,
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
    /// Sorted on disk: a stable order keeps diffs honest between machines.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tops: BTreeMap<String, Top>,
    /// `ac` — the connections this listener draws between artists, slug to
    /// proximity (Joel, 2026-09-23). They live here and not in the card
    /// because they depend on one ear: "certain artists I like to hear
    /// follow one another, though nothing naturally links them". A card is
    /// knowledge, shared and proposable; this is taste. `Cp` only ever
    /// carries `cards/`, so a connection cannot leave by accident.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub connections: BTreeMap<String, u8>,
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
            tops: BTreeMap::new(),
            connections: BTreeMap::new(),
            declined: BTreeMap::new(),
        }
    }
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
                match std::fs::read_to_string(&path).map(|t| toml::from_str::<Artist>(&t)) {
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
        Learned { root, artists, seed, seed_max, seed_names, seed_spotify, seed_liked, today: today() }
    }

    pub fn known(&self) -> usize {
        self.artists.len()
    }

    /// Liked, here or on Spotify: the artist itself ("more often",
    /// a follow), or one of its tracks (♥ here, a liked track or album
    /// there). What the home's collection shows by default (Joel,
    /// 09/09/2026).
    pub fn liked(&self, slug: &str, name: &str) -> bool {
        let artist = self.artists.get(slug);
        if artist.is_some_and(|a| a.unliked || a.blacklisted) {
            return false;
        }
        let here = artist.is_some_and(|a| a.weight > 1.0 || a.tops.values().any(|t| t.liked));
        here || self.seed_liked.contains(slug) || self.seed_liked.contains(&crate::generate::slugify(name))
    }

    /// In my forkstify (0053): added by a gesture, a like or a card made
    /// here, or in the harvested library — and not excluded, which wins.
    /// Anything else in the catalog is "to discover".
    pub fn is_added(&self, slug: &str, name: &str) -> bool {
        let artist = self.artists.get(slug);
        if artist.is_some_and(|a| a.blacklisted) {
            return false;
        }
        artist.is_some_and(|a| a.added)
            || self.seed.contains_key(slug)
            || self.seed.contains_key(&crate::generate::slugify(name))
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

    /// What listening knows of **every** track of an artist: title as it
    /// was played, plays decayed to today, days since the last one, liked,
    /// banned. The discography screen then matches by normalized title —
    /// Spotify and the cards do not always spell them the same.
    pub fn track_table(&self, slug: &str) -> Vec<(String, f64, Option<i64>, bool, bool)> {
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
        let artist = self.entry(slug);
        // a like adds the artist (0053)
        artist.added = true;
        let top = artist.tops.entry(title.to_string()).or_default();
        top.liked = true;
        top.skipped = 0;
        self.save(slug);
    }

    /// Is this track one of the listener's liked ones? For the `tl` toggle
    /// (Joel, 14/09/2026).
    pub fn track_liked(&self, slug: &str, title: &str) -> bool {
        self.liked_tracks(slug).iter().any(|t| *t == title)
    }

    /// Take the like back, and only that — no penalty, unlike `ts` which
    /// also pushes the track down (Joel, 14/09/2026).
    pub fn unlike_track(&mut self, slug: &str, title: &str) {
        if let Some(artist) = self.artists.get_mut(slug) {
            if let Some(top) = artist.tops.get_mut(title) {
                top.liked = false;
                self.save(slug);
            }
        }
    }

    /// "Less often" — this one does not interest me. Each skip pushes
    /// the track further back, and takes the like away.
    pub fn skip_track(&mut self, slug: &str, title: &str) {
        let top = self.entry(slug).tops.entry(title.to_string()).or_default();
        top.skipped += 1;
        top.liked = false;
        self.save(slug);
    }

    pub fn ban_track(&mut self, slug: &str, title: &str) {
        self.entry(slug).tops.entry(title.to_string()).or_default().blacklisted = true;
        self.save(slug);
    }

    pub fn like_artist(&mut self, slug: &str) -> f32 {
        let artist = self.entry(slug);
        artist.weight = (artist.weight * tuning().more_often()).min(tuning().weight_ceiling);
        artist.unliked = false;
        // a like adds the artist (0053)
        artist.added = true;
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

    /// Put the listener's own connections into the catalog the engine
    /// walks, as links of a kind no card carries (2026-09-23). The engine
    /// then follows them like any other — both ways, with their closeness —
    /// and nothing on disk moves: `cards/` is untouched, so `Cp` and `Cd`
    /// never see them, and `text_of` ignores the kind, so the vectors do
    /// not move either.
    pub fn weave_into(&self, catalog: &mut crate::catalog::Catalog) {
        for (from, to, proximity) in self.all_connections() {
            let (from, to) = (from.clone(), to.clone());
            let Some(card) = catalog.cards.get_mut(&from) else { continue };
            if card.links.iter().any(|l| l.to == to && l.kind == crate::catalog::MINE) {
                continue;
            }
            card.links.push(crate::catalog::Link {
                to,
                kind: crate::catalog::MINE.to_string(),
                note: None,
                proximity: Some(proximity),
            });
        }
    }

    /// `ac` — draw a connection from this artist to another, at that
    /// closeness. Drawing it again moves the closeness.
    pub fn connect(&mut self, slug: &str, to: &str, proximity: u8) {
        self.entry(slug).connections.insert(to.to_string(), proximity);
        self.save(slug);
    }

    /// Undraw it.
    pub fn disconnect(&mut self, slug: &str, to: &str) {
        if let Some(artist) = self.artists.get_mut(slug) {
            if artist.connections.remove(to).is_some() {
                self.save(slug);
            }
        }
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

    /// Every connection drawn, whoever it starts from: the engine needs
    /// them all, since it walks links in both directions.
    pub fn all_connections(&self) -> Vec<(&String, &String, u8)> {
        self.artists
            .iter()
            .flat_map(|(from, a)| a.connections.iter().map(move |(to, n)| (from, to, *n)))
            .collect()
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
        let artist = self.entry(slug);
        artist.blacklisted = false;
        // included again: back in my forkstify (0053)
        artist.added = true;
        self.save(slug);
    }

    /// Add the artist to my forkstify (0053): `aa`, a card made here.
    pub fn add_artist(&mut self, slug: &str) {
        let artist = self.entry(slug);
        artist.added = true;
        artist.blacklisted = false;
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
            if artist.plays > 0.0 || liked || !artist.connections.is_empty() {
                slugs.push(slug.clone());
            }
        }
        let targets: Vec<String> = self.artists.values().flat_map(|a| a.connections.keys().cloned()).collect();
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
    let parse = |text: &str| toml::from_str::<Artist>(text).map_err(|e| e.to_string());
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
        tops.insert(
            key.clone(),
            Top {
                plays,
                last,
                liked: merge_flag(bt.liked, at.liked, tt.liked),
                skipped: (at.skipped + tt.skipped).saturating_sub(bt.skipped),
                blacklisted: merge_flag(bt.blacklisted, at.blacklisted, tt.blacklisted),
            },
        );
    }
    // the connections, three ways: what one side added it keeps, what one
    // side removed goes, and when both moved the one that left the base wins
    let mut links: Vec<&String> = base
        .connections
        .keys()
        .chain(a.connections.keys())
        .chain(b.connections.keys())
        .collect();
    links.sort();
    links.dedup();
    let mut connections = BTreeMap::new();
    for key in links {
        let was = base.connections.get(key);
        let kept = match (a.connections.get(key), b.connections.get(key)) {
            (Some(x), Some(y)) if x == y => Some(*x),
            // both still have it, at different closeness: the side that
            // moved away from the base is the one that said something
            (Some(x), Some(y)) => Some(if Some(x) != was { *x } else { *y }),
            // one side alone: an addition if the base did not have it, a
            // removal by the other if it did
            (Some(x), None) => was.is_none().then_some(*x),
            (None, Some(y)) => was.is_none().then_some(*y),
            (None, None) => None,
        };
        if let Some(value) = kept {
            connections.insert(key.clone(), value);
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

    toml::to_string_pretty(&Artist { plays, last, weight, blacklisted, unliked, added, tops, connections, declined })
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

    /// 2026-09-23: the connections of `ac` cross two machines like the
    /// rest — added on one side they stay, removed on one side they go.
    #[test]
    fn connections_survive_a_merge_between_machines() {
        let card = |lines: &str| format!("plays = 1.0\nweight = 1.0\n\n[connections]\n{lines}");
        let base = card("beirut = 4\n");
        // one machine draws a new one, the other moves the closeness
        let ours = card("beirut = 4\npeter-kernel = 5\n");
        let theirs = card("beirut = 2\n");
        let merged = merge_artist(Some(&base), &ours, &theirs).expect("merged");
        let artist: Artist = toml::from_str(&merged).expect("reads back");
        assert_eq!(artist.connections.get("peter-kernel"), Some(&5), "the new one stays: {merged}");
        assert_eq!(artist.connections.get("beirut"), Some(&2), "the side that moved wins: {merged}");

        // and one undrawn on a side is gone, not resurrected by the other
        let dropped = merge_artist(Some(&base), &card(""), &card("beirut = 4\n")).expect("merged");
        let artist: Artist = toml::from_str(&dropped).expect("reads back");
        assert!(artist.connections.is_empty(), "undrawn stays undrawn: {dropped}");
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
            today: 20_000,
        }
    }
}

#[cfg(test)]
mod tests {
    /// The home's default view: an artist is "liked" here by a ♥ on one
    /// of its tracks or a "more often" on itself; a skip undoes it.
    #[test]
    fn liked_here_by_a_track_or_by_the_artist() {
        let mut learned = Learned::blank();
        assert!(!learned.liked("the-cure", "The Cure"));
        learned.like_track("the-cure", "A Forest");
        assert!(learned.liked("the-cure", "The Cure"));
        learned.skip_track("the-cure", "A Forest");
        assert!(!learned.liked("the-cure", "The Cure"));
        learned.like_artist("the-cure");
        assert!(learned.liked("the-cure", "The Cure"));
        // "less often" takes the artist out of the liked, even with
        // a ♥ on a track; "more often" brings it back
        learned.like_track("the-cure", "A Forest");
        learned.skip_artist("the-cure");
        assert!(!learned.liked("the-cure", "The Cure"));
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
            Top { plays: 5.0, last: Some("2026-09-04".into()), liked: true, skipped: 2, blacklisted: false },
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
    }

    #[test]
    fn the_migration_adds_what_was_played_liked_or_connected() {
        let mut learned = Learned::blank();
        learned.played("a", "x");
        learned.connect("b", "c", 3);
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
                      seed_names: HashMap::new(), seed_spotify: HashMap::new(), seed_liked: HashSet::new(), today: 20_000 };
        for _ in 0..40 {
            learned.skip_artist("x");
        }
        assert!(learned.weight("x") >= tuning().weight_floor);
        for _ in 0..80 {
            learned.like_artist("x");
        }
        assert!(learned.weight("x") <= tuning().weight_ceiling);
    }
}

//! The listener's Spotify library, harvested by the setup (workstream A of
//! `docs/design/before-release.md`): liked tracks, liked albums, followed
//! artists, and the playlists one ticks. Written to `library.toml` in the
//! state directory — a cache of this machine, never in the catalog (0030):
//! it is Spotify Content, and a fork is public. One file, English
//! vocabulary (0014, 0022), which replaces
//! `classement.json` and the five `artistes-*.json` the Python scripts of
//! `tools/` produced. The ranking keeps the formula of `classement.py`:
//! liked tracks ×1, liked albums ×3, followed +8, playlist tracks ×1.
//!
//! Only the **main artist** of a track counts: a guest on a liked track is
//! not a liked artist (Joel, 09/09/2026). The ticked playlists are
//! remembered, so harvesting again is one gesture, nothing to tick again.
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub const FORMAT: u32 = 1;
/// The ranking's weights — the harvest's own, not the engine's (0023).
const LIKED_TRACK: u32 = 1;
const LIKED_ALBUM: u32 = 3;
const FOLLOWED: u32 = 8;
const PLAYLIST_TRACK: u32 = 1;

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Library {
    pub format: u32,
    /// ISO date of the last harvest.
    #[serde(default)]
    pub harvested: String,
    /// The ticked playlists, remembered.
    #[serde(default)]
    pub playlists: Vec<Playlist>,
    #[serde(default)]
    pub artists: Vec<Artist>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct Playlist {
    pub id: String,
    pub name: String,
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Artist {
    pub name: String,
    pub spotify: String,
    #[serde(default)]
    pub liked_tracks: u32,
    #[serde(default)]
    pub liked_albums: u32,
    #[serde(default)]
    pub followed: bool,
    #[serde(default)]
    pub playlist_tracks: u32,
    #[serde(default)]
    pub score: u32,
    #[serde(default)]
    pub sources: u32,
}

impl Artist {
    fn rescore(&mut self) {
        self.score = self.liked_tracks * LIKED_TRACK
            + self.liked_albums * LIKED_ALBUM
            + self.playlist_tracks * PLAYLIST_TRACK
            + if self.followed { FOLLOWED } else { 0 };
        self.sources = u32::from(self.liked_tracks > 0)
            + u32::from(self.liked_albums > 0)
            + u32::from(self.followed)
            + u32::from(self.playlist_tracks > 0);
    }

    /// Liked on Spotify, in the sense of the home's collection: a track,
    /// an album, or a follow.
    pub fn liked(&self) -> bool {
        self.liked_tracks > 0 || self.liked_albums > 0 || self.followed
    }
}

/// Spotify's "Various Artists", credited on compilations: nobody to play,
/// so never an artist of the library.
const VARIOUS_ARTISTS: &str = "0LyfQWJT6nXafLPZqxe9Of";

/// Where the harvest lives: this machine's state directory (0030).
pub fn path() -> PathBuf {
    crate::config::state_dir().join("library.toml")
}

/// Where it used to live, inside the catalog — moved out on first read.
fn legacy_path(catalog_dir: &Path) -> PathBuf {
    catalog_dir.join("learned").join("library.toml")
}

/// Move a `learned/library.toml` left in the catalog to `file`, unless
/// `file` already exists — then the catalog's copy is only removed. The
/// learned layer's next commit records the removal (0030).
fn migrate(catalog_dir: &Path, file: &Path) {
    let legacy = legacy_path(catalog_dir);
    if !legacy.exists() {
        return;
    }
    if !file.exists() {
        if let Some(parent) = file.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if std::fs::copy(&legacy, file).is_err() {
            return;
        }
    }
    let _ = std::fs::remove_file(&legacy);
}

impl Library {
    /// The harvest of this machine, after moving one the catalog still
    /// holds. `catalog_dir` only serves that move.
    pub fn load(catalog_dir: &Path) -> Option<Library> {
        let file = path();
        migrate(catalog_dir, &file);
        Library::load_at(&file)
    }

    fn load_at(file: &Path) -> Option<Library> {
        let text = std::fs::read_to_string(file).ok()?;
        let mut library: Library = toml::from_str(&text).ok()?;
        // a harvest from before it was left out
        library.drop_various();
        Some(library)
    }

    fn drop_various(&mut self) {
        self.artists.retain(|a| a.spotify != VARIOUS_ARTISTS);
    }

    pub fn save(&self) -> Result<(), String> {
        self.save_at(&path())
    }

    fn save_at(&self, file: &Path) -> Result<(), String> {
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("no state folder ({e})"))?;
        }
        let text = toml::to_string(self).map_err(|e| format!("library not serialized ({e})"))?;
        std::fs::write(file, text).map_err(|e| format!("library.toml not written ({e})"))
    }

    /// Recompute every score and sort, best first — "Various Artists" left
    /// out.
    pub fn rescore(&mut self) {
        self.drop_various();
        for artist in &mut self.artists {
            artist.rescore();
        }
        self.artists.sort_by(|a, b| b.score.cmp(&a.score).then(a.name.cmp(&b.name)));
    }

    pub fn liked_tracks(&self) -> u32 {
        self.artists.iter().map(|a| a.liked_tracks).sum()
    }
    pub fn liked_albums(&self) -> u32 {
        self.artists.iter().map(|a| a.liked_albums).sum()
    }
    pub fn followed(&self) -> usize {
        self.artists.iter().filter(|a| a.followed).count()
    }

    fn entry(&mut self, id: &str, name: &str) -> &mut Artist {
        let index = match self.artists.iter().position(|a| a.spotify == id) {
            Some(index) => index,
            None => {
                self.artists.push(Artist { name: name.to_string(), spotify: id.to_string(), ..Artist::default() });
                self.artists.len() - 1
            }
        };
        &mut self.artists[index]
    }
}

/// What the harvest says as it goes — one bar per source on the screen.
#[derive(Clone, Debug)]
pub enum Progress {
    Tracks { done: usize, total: usize },
    Albums { done: usize, total: usize },
    Followed { done: usize },
    Playlist { name: String, done: usize, total: usize },
}

type Report = tokio::sync::mpsc::UnboundedSender<Progress>;

pub use crate::spotify::PlaylistInfo;

/// Liked tracks, liked albums, followed artists — the three sources that
/// need no choice, read through the session (0048): the collection by
/// pages, then the main artist of each item in batches. The playlists'
/// counts are kept as they were: they are harvested apart
/// (`harvest_playlists`), once ticked.
pub async fn harvest(reader: &mut crate::spotify::Reader, previous: Option<&Library>, report: &Report) -> Result<Library, String> {
    let mut library = Library { format: FORMAT, ..Library::default() };
    if let Some(previous) = previous {
        library.playlists = previous.playlists.clone();
        // the playlist counts survive: they are re-harvested in their step
        for artist in &previous.artists {
            if artist.playlist_tracks > 0 {
                library.entry(&artist.spotify, &artist.name).playlist_tracks = artist.playlist_tracks;
            }
        }
    }

    let (tracks, albums) = reader.liked(|_| {}).await?;
    let (track_total, album_total) = (tracks.len(), albums.len());
    let _ = report.send(Progress::Tracks { done: 0, total: track_total });
    for (_, id, name) in reader
        .credits(&tracks, |done| {
            let _ = report.send(Progress::Tracks { done, total: track_total });
        })
        .await?
    {
        library.entry(&id, &name).liked_tracks += 1;
    }
    let _ = report.send(Progress::Tracks { done: track_total, total: track_total });
    for (_, id, name) in reader
        .credits(&albums, |done| {
            let _ = report.send(Progress::Albums { done, total: album_total });
        })
        .await?
    {
        library.entry(&id, &name).liked_albums += 1;
    }
    let _ = report.send(Progress::Albums { done: album_total, total: album_total });

    let followed = reader.followed().await?;
    for (id, name) in &followed {
        library.entry(id, name).followed = true;
    }
    let _ = report.send(Progress::Followed { done: followed.len() });

    library.harvested = crate::learned::today_iso();
    library.rescore();
    Ok(library)
}

/// The listener's playlists, theirs first.
pub async fn list_playlists(reader: &mut crate::spotify::Reader) -> Result<Vec<PlaylistInfo>, String> {
    reader.playlists().await
}

/// The tracks of the ticked playlists, counted to their main artist. The
/// previous counts are dropped first: a playlist unticked no longer counts.
/// A playlist Spotify no longer gives (deleted since) is passed over.
pub async fn harvest_playlists(
    reader: &mut crate::spotify::Reader,
    library: &mut Library,
    ticked: &[PlaylistInfo],
    report: &Report,
) -> Result<(), String> {
    for artist in &mut library.artists {
        artist.playlist_tracks = 0;
    }
    library.playlists = ticked.iter().map(|p| Playlist { id: p.id.clone(), name: p.name.clone() }).collect();
    for playlist in ticked {
        let Ok(tracks) = reader.playlist_tracks(&playlist.id).await else { continue };
        let total = tracks.len();
        let name = playlist.name.clone();
        for (_, id, artist) in reader
            .credits(&tracks, |done| {
                let _ = report.send(Progress::Playlist { name: name.clone(), done, total });
            })
            .await?
        {
            library.entry(&id, &artist).playlist_tracks += 1;
        }
        let _ = report.send(Progress::Playlist { name, done: total, total });
    }
    library.harvested = crate::learned::today_iso();
    library.rescore();
    Ok(())
}

/// The ranking crossed with the catalog: how much of the top has a card,
/// and who is worth generating (step 7).
pub struct Coverage {
    /// (label, with a card, total) — score ≥ 20, 10–19, 5–9.
    pub tiers: Vec<(String, usize, usize)>,
    /// The fifty most present: how many have a card.
    pub top: (usize, usize),
    /// Every artist of the library without a card, best first — no floor,
    /// no ceiling since the hub's files (0094, 1): the name, the score,
    /// and the Spotify id the card is identified by.
    pub missing: Vec<(String, u32, String)>,
}

pub fn coverage(library: &Library, has_card: impl Fn(&str, &str) -> bool) -> Coverage {
    let mut tiers: Vec<(String, usize, usize)> = vec![
        ("score ≥ 20".to_string(), 0, 0),
        ("score 10–19".to_string(), 0, 0),
        ("score 5–9".to_string(), 0, 0),
    ];
    let mut missing = Vec::new();
    let mut top = (0, 0);
    for (rank, artist) in library.artists.iter().enumerate() {
        let known = has_card(&artist.name, &artist.spotify);
        if rank < 50 {
            top.1 += 1;
            top.0 += usize::from(known);
        }
        let tier = match artist.score {
            s if s >= 20 => Some(0),
            s if s >= 10 => Some(1),
            s if s >= 5 => Some(2),
            _ => None,
        };
        if let Some(tier) = tier {
            tiers[tier].2 += 1;
            tiers[tier].1 += usize::from(known);
        }
        if !known {
            missing.push((artist.name.clone(), artist.score, artist.spotify.clone()));
        }
    }
    Coverage { tiers, top, missing }
}

/// The name → slug rule the catalog and the seed share, plus the names the
/// cards carry: a card whose name moved on ("Ye" at `kanye-west`) still
/// counts as known under either. The Spotify id settles what spelling
/// hides — "Les VRP" is the card of Les V.R.P.
pub fn card_finder(catalog: &crate::catalog::Catalog) -> impl Fn(&str, &str) -> bool + '_ {
    let names: HashMap<String, ()> =
        catalog.cards.values().map(|card| (crate::generate::slugify(&card.name), ())).collect();
    let ids: std::collections::HashSet<&str> = catalog.cards.values().filter_map(|card| card.spotify.as_deref()).collect();
    move |name: &str, spotify: &str| {
        let slug = crate::generate::slugify(name);
        (!spotify.is_empty() && ids.contains(spotify)) || catalog.cards.contains_key(&slug) || names.contains_key(&slug)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn library() -> Library {
        let mut library = Library { format: FORMAT, ..Library::default() };
        library.entry("1", "Calexico").liked_tracks = 66;
        library.entry("1", "Calexico").liked_albums = 4;
        library.entry("1", "Calexico").playlist_tracks = 6;
        library.entry("2", "Guilhem Valayé").followed = true;
        library.entry("3", "Odezenne").liked_tracks = 41;
        library.entry("3", "Odezenne").liked_albums = 10;
        library.rescore();
        library
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("forkstify-library-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// 0030: a harvest left in the catalog moves to the state directory,
    /// and the catalog keeps no copy.
    #[test]
    fn a_library_in_the_catalog_moves_out() {
        let dir = scratch("moves");
        let catalog = dir.join("catalog");
        let file = dir.join("state").join("library.toml");
        library().save_at(&legacy_path(&catalog)).unwrap();
        migrate(&catalog, &file);
        assert!(!legacy_path(&catalog).exists(), "the catalog no longer holds it");
        let back = Library::load_at(&file).expect("it reads from the state directory");
        assert_eq!(back.artists[0].name, "Calexico");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The machine's own harvest wins over a stale copy in the catalog —
    /// which goes all the same.
    #[test]
    fn the_machine_harvest_is_kept() {
        let dir = scratch("kept");
        let catalog = dir.join("catalog");
        let file = dir.join("state").join("library.toml");
        library().save_at(&file).unwrap();
        Library { format: FORMAT, ..Library::default() }.save_at(&legacy_path(&catalog)).unwrap();
        migrate(&catalog, &file);
        assert!(!legacy_path(&catalog).exists());
        assert_eq!(Library::load_at(&file).unwrap().artists.len(), 3);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The formula of classement.py, unchanged: tracks ×1, albums ×3,
    /// followed +8, playlist tracks ×1.
    #[test]
    fn the_ranking_keeps_the_formula() {
        let library = library();
        assert_eq!(library.artists[0].name, "Calexico");
        assert_eq!(library.artists[0].score, 66 + 12 + 6);
        assert_eq!(library.artists[0].sources, 3);
        assert_eq!(library.artists[1].name, "Odezenne");
        assert_eq!(library.artists[1].score, 41 + 30);
        assert_eq!(library.artists[2].score, 8);
        assert!(library.artists[2].liked());
    }

    /// A liked compilation is credited to "Various Artists": not an artist,
    /// neither harvested nor read back from an older file.
    #[test]
    fn various_artists_is_nobody() {
        let mut library = library();
        library.entry(VARIOUS_ARTISTS, "Various Artists").liked_albums = 1;
        let dir = scratch("various");
        let file = dir.join("library.toml");
        library.save_at(&file).unwrap();
        assert_eq!(Library::load_at(&file).unwrap().artists.len(), 3);
        library.rescore();
        assert_eq!(library.artists.len(), 3);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_file_round_trips() {
        let mut library = library();
        library.harvested = "2026-09-20".into();
        library.playlists.push(Playlist { id: "abc".into(), name: "#fipway".into() });
        let text = toml::to_string(&library).expect("serializable");
        assert!(text.contains("[[artists]]"), "{text}");
        assert!(text.contains("liked_tracks = 66"), "{text}");
        let back: Library = toml::from_str(&text).expect("readable");
        assert_eq!(back.artists.len(), 3);
        assert_eq!(back.playlists[0].name, "#fipway");
        assert_eq!(back.harvested, "2026-09-20");
    }

    /// Coverage: the tiers, the top fifty, and who is to generate —
    /// every artist without a card, best first (0094).
    #[test]
    fn coverage_names_who_to_generate() {
        let mut library = library();
        // one liked track: below the old floor of 5, covered all the same
        library.entry("4", "Moondai").liked_tracks = 1;
        library.rescore();
        let coverage = coverage(&library, |name, _| name == "Calexico");
        assert_eq!(coverage.top, (1, 4));
        assert_eq!(coverage.tiers[0], ("score ≥ 20".to_string(), 1, 2));
        assert_eq!(coverage.tiers[2], ("score 5–9".to_string(), 0, 1));
        let missing: Vec<(&str, u32)> = coverage.missing.iter().map(|(n, s, _)| (n.as_str(), *s)).collect();
        assert_eq!(missing, [("Odezenne", 71), ("Guilhem Valayé", 8), ("Moondai", 1)]);
        assert_eq!(coverage.missing[0].2, library.artists.iter().find(|a| a.name == "Odezenne").unwrap().spotify);
    }

    #[test]
    fn a_card_is_known_by_its_spotify_id_too() {
        let card = crate::catalog::Card::read("format = 1\nname = \"Les V.R.P.\"\nmbid = \"m\"\nspotify = \"s\"\n").unwrap();
        let catalog = crate::catalog::Catalog {
            cards: HashMap::from([("les-v-r-p".to_string(), card)]),
            proximities: HashMap::new(),
            vectors: HashMap::new(),
            replaced: Default::default(),
            horizon: None,
        };
        let known = card_finder(&catalog);
        assert!(known("Les VRP", "s"));
        assert!(!known("Les VRP", "") && !known("Les VRP", "other"));
        assert!(known("Les V.R.P.", ""));
        assert_eq!(catalog.slug_of_mbid("m"), Some("les-v-r-p"));
    }
}

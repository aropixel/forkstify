//! The desktop app's getting-started assistant (0045, slice 2): what its
//! steps ask of the core — the sound (step 3: the phone, or the browser),
//! reading the library (step 4: the Web API's authorization), where the
//! profile's catalog lives (step 5: this computer, a git repository, the
//! forkstify service), the library imported (6), the playlists that count
//! (7), the comfort zone (8), the cards of the artists played most (9) —
//! and the operations behind each, blocking, off the page's thread. One
//! attempt at a time: a new one stops the one that waits or works (a
//! phone, a browser, a harvest, a card after the other). The terminal's
//! setup (`src/setup.rs`) keeps its own screens over the same operations
//! (`install`, `service`, `library`).
use crate::install::{self, Cloner, REFERENCE_URL};
use std::path::Path;

/// Where the assistant stands when the page opens.
#[derive(Debug, Clone, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct SetupState {
    /// The profile has no readable catalog: the assistant opens instead
    /// of the session.
    pub needed: bool,
    pub profile: String,
    /// `gh` is there and signed in: "help me create it" forks for you.
    pub gh: bool,
    /// The identity git signs with, when this computer has one.
    pub name: Option<String>,
    pub mail: Option<String>,
    /// The service's address by default — none until ours is online.
    pub service: Option<String>,
    /// The sound has credentials on this computer.
    pub sound: bool,
    /// The library may be read: the Web API authorized with every scope.
    pub library: bool,
    /// What this computer is called among the Spotify devices.
    pub device: String,
    /// The profile has a catalog already.
    pub catalog: bool,
    /// Where the catalog lives and how many cards it holds, in a few
    /// words (the settings' page, B).
    pub catalog_where: Option<String>,
    /// When this computer's library was last imported, if ever.
    pub harvested: Option<String>,
    /// How many artists the import knows.
    pub artists: usize,
    /// How many playlists count as known.
    pub playlists: usize,
    /// The comfort zone forkstify opens with.
    pub comfort: u8,
}

/// What reading the library was authorized as.
#[derive(Debug, Clone, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct LibraryAccess {
    pub name: String,
    /// A Free account cannot play through forkstify.
    pub premium: bool,
}

/// The answer of a step stopped because another attempt began.
pub const STOPPED: &str = "stopped";

static ATTEMPT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// A new attempt: the one waiting, if any, stops.
fn begin() -> u64 {
    ATTEMPT.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1
}

fn current(attempt: u64) -> bool {
    ATTEMPT.load(std::sync::atomic::Ordering::SeqCst) == attempt
}

/// Stop whatever waits — the phone, the browser.
pub fn cancel() {
    begin();
}

fn runtime() -> Result<tokio::runtime::Runtime, String> {
    tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|e| e.to_string())
}

/// Step 3, the phone way: this computer announced on the network until the
/// phone picks it, or until another attempt begins. Who signed in.
pub fn sound_phone() -> Result<String, String> {
    let mine = begin();
    runtime()?.block_on(async {
        let discovery = crate::sound::discover();
        tokio::pin!(discovery);
        loop {
            tokio::select! {
                found = &mut discovery => return found.map_err(|e| e.to_string()),
                _ = tokio::time::sleep(std::time::Duration::from_millis(250)) => {
                    if !current(mine) {
                        return Err(STOPPED.to_string());
                    }
                }
            }
        }
    })
}

/// Step 3, the browser way: Spotify's page, then the sound signed in with
/// its token. Who signed in.
pub fn sound_browser(progress: impl Fn(SetupProgress)) -> Result<String, String> {
    let mine = begin();
    let token = crate::spotify::sound_token(&|url| progress(SetupProgress::Browser { url: url.to_string() }), &|| current(mine))?;
    runtime()?.block_on(crate::sound::connect_with_token(&token)).map_err(|e| e.to_string())
}

/// Step 4: reading the library authorized. `declined` when the answer on
/// Spotify's page was no.
pub fn library(progress: impl Fn(SetupProgress)) -> Result<LibraryAccess, String> {
    let mine = begin();
    let account = crate::spotify::authorize_library(&|url| progress(SetupProgress::Browser { url: url.to_string() }), &|| current(mine))?;
    Ok(LibraryAccess { name: account.name, premium: account.premium })
}

/// The refusal on Spotify's page, as the page reads it.
pub fn declined(why: &str) -> bool {
    why == crate::service::auth::DECLINED
}

/// The Web API, opened with the refresh token step 4 kept.
async fn web() -> Result<crate::spotify::WebApi, String> {
    if !crate::spotify::has_refresh() || crate::spotify::needs_reauthorization() {
        return Err("reading your library is not authorized — step 4".to_string());
    }
    let prefer_studio = crate::config::Config::load().playback.prefer_studio;
    crate::spotify::WebApi::new(prefer_studio).await.map_err(|e| e.to_string())
}

fn harvest_told(progress: crate::library::Progress) -> SetupProgress {
    use crate::library::Progress;
    let (source, done, total) = match progress {
        Progress::Tracks { done, total } => ("liked tracks".to_string(), done, total),
        Progress::Albums { done, total } => ("liked albums".to_string(), done, total),
        Progress::Followed { done } => ("followed artists".to_string(), done, 0),
        Progress::Playlist { name, done, total } => (name, done, total),
    };
    SetupProgress::Harvest { source, done, total }
}

/// A harvest run to its end, its progress told, or stopped when another
/// attempt begins.
async fn told<T>(
    mine: u64,
    work: impl std::future::Future<Output = Result<T, String>>,
    mut said: tokio::sync::mpsc::UnboundedReceiver<crate::library::Progress>,
    progress: &impl Fn(SetupProgress),
) -> Result<T, String> {
    tokio::pin!(work);
    loop {
        if !current(mine) {
            return Err(STOPPED.to_string());
        }
        tokio::select! {
            done = &mut work => {
                while let Ok(p) = said.try_recv() {
                    progress(harvest_told(p));
                }
                return done;
            }
            Some(p) = said.recv() => progress(harvest_told(p)),
            _ = tokio::time::sleep(std::time::Duration::from_millis(250)) => {}
        }
    }
}

fn library_here() -> Result<crate::library::Library, String> {
    crate::library::Library::load(&catalog_dir()).ok_or_else(|| "your library is not imported yet — step 6".to_string())
}

/// What the import found.
#[derive(Debug, Clone, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Imported {
    pub artists: usize,
    pub liked_tracks: u32,
    pub liked_albums: u32,
    pub followed: usize,
}

/// Step 6: liked tracks, liked albums, followed artists, harvested and
/// kept on this computer (0030). Stopped, nothing is written: the
/// previous import, if any, stays.
pub fn import_library(progress: impl Fn(SetupProgress)) -> Result<Imported, String> {
    let mine = begin();
    let previous = crate::library::Library::load(&catalog_dir());
    let library = runtime()?.block_on(async {
        let mut web = web().await?;
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        told(mine, crate::library::harvest(&mut web, previous.as_ref(), &tx), rx, &progress).await
    })?;
    library.save()?;
    Ok(Imported {
        artists: library.artists.len(),
        liked_tracks: library.liked_tracks(),
        liked_albums: library.liked_albums(),
        followed: library.followed(),
    })
}

/// One of the listener's playlists, and whether it counts.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PlaylistChoice {
    pub id: String,
    pub name: String,
    pub tracks: usize,
    /// "you", "spotify" or "someone else".
    pub owner: String,
    pub ticked: bool,
}

/// Step 7: the listener's playlists, theirs first. Ticked: the ones
/// remembered from last time, or, the first time, the listener's own.
pub fn playlists() -> Result<Vec<PlaylistChoice>, String> {
    let library = library_here()?;
    let remembered: std::collections::HashSet<String> = library.playlists.iter().map(|p| p.id.clone()).collect();
    let all = runtime()?.block_on(async {
        let mut web = web().await?;
        let me = web.me().await?;
        crate::library::list_playlists(&mut web, &me).await
    })?;
    Ok(all
        .into_iter()
        .map(|p| {
            let ticked = if remembered.is_empty() { p.owner == "you" } else { remembered.contains(&p.id) };
            PlaylistChoice { id: p.id, name: p.name, tracks: p.tracks, owner: p.owner, ticked }
        })
        .collect())
}

/// Step 7, done: the ticked playlists' tracks counted to their artists,
/// the choice remembered. How many count.
pub fn count_playlists(chosen: Vec<PlaylistChoice>, progress: impl Fn(SetupProgress)) -> Result<usize, String> {
    let mine = begin();
    let mut library = library_here()?;
    let ticked: Vec<crate::library::PlaylistInfo> = chosen
        .into_iter()
        .filter(|p| p.ticked)
        .map(|p| crate::library::PlaylistInfo { id: p.id, name: p.name, tracks: p.tracks, owner: p.owner })
        .collect();
    runtime()?.block_on(async {
        let mut web = web().await?;
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        told(mine, crate::library::harvest_playlists(&mut web, &mut library, &ticked, &tx), rx, &progress).await
    })?;
    library.save()?;
    Ok(ticked.len())
}

/// Step 8: the comfort zone forkstify opens with (0001).
pub fn set_comfort(value: u8) {
    crate::config::remember_comfort(value.min(5));
}

/// Step 9, what it proposes: how much of the top has a card, and who
/// would get one.
#[derive(Debug, Clone, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct CoverageView {
    /// Of the fifty most present artists, how many have a card.
    pub top_with: usize,
    pub top: usize,
    /// The artists above the floor with no card, best first, capped.
    pub missing: Vec<String>,
    /// How many more above the floor, past the cap.
    pub more: usize,
    /// The vectorizing model is on this computer already (241 MB if not).
    pub model_cached: bool,
}

fn missing_cards() -> Result<(crate::catalog::Catalog, crate::library::Coverage), String> {
    let library = library_here()?;
    let catalog = crate::catalog::Catalog::load(&catalog_dir()).map_err(|e| format!("the catalog does not read ({e})"))?;
    let coverage = crate::library::coverage(&library, crate::library::card_finder(&catalog));
    Ok((catalog, coverage))
}

pub fn coverage() -> Result<CoverageView, String> {
    let (_, coverage) = missing_cards()?;
    Ok(CoverageView {
        top_with: coverage.top.0,
        top: coverage.top.1,
        more: coverage.missing_total - coverage.missing.len(),
        missing: coverage.missing.into_iter().map(|(name, _, _)| name).collect(),
        model_cached: crate::embed::model_cached(),
    })
}

/// What step 9 made.
#[derive(Debug, Clone, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Covered {
    /// The cards made.
    pub made: usize,
    /// Stopped before the end: the cards made are kept.
    pub stopped: bool,
    /// What went wrong after: the vectors, the commit.
    pub note: Option<String>,
}

/// Step 9: a card for each artist proposed, one after the other
/// (MusicBrainz's pace, about three seconds each), born with its vector,
/// one commit for the batch (0019). Another attempt stops it after the
/// card being made; what is made is kept.
pub fn cover(progress: impl Fn(SetupProgress)) -> Result<Covered, String> {
    let mine = begin();
    let dir = catalog_dir();
    let (mut catalog, coverage) = missing_cards()?;
    let known = crate::generate::Known::of(&catalog);
    let total = coverage.missing.len();
    let mut written = Vec::new();
    let mut stopped = false;
    progress(SetupProgress::Card { done: 0, total, failed: None });
    for (i, (name, _, spotify)) in coverage.missing.iter().enumerate() {
        if !current(mine) {
            stopped = true;
            break;
        }
        let spotify = (!spotify.is_empty()).then_some(spotify.as_str());
        let made = crate::generate::draft(&crate::generate::slugify(name), Some(name), None, spotify, &known)
            .and_then(|draft| install::adopt_draft(&dir, &mut catalog, draft));
        let failed = match made {
            Ok(slug) => {
                written.push(slug);
                None
            }
            Err(why) => Some(format!("{name} — {why}")),
        };
        progress(SetupProgress::Card { done: i + 1, total, failed });
    }
    let mut note = None;
    if !written.is_empty() {
        progress(SetupProgress::Vectorizing);
        let texts = install::texts_of(&catalog, &written);
        let (_, vectors, commit) = install::vectorize_and_commit(&dir, &written, &texts);
        note = match (vectors, commit) {
            (_, Err(why)) => Some(format!("the cards are written but not committed ({why})")),
            (Some(why), _) => Some(format!("the vectors were not made ({why}) — forkstify vectors will catch up")),
            _ => None,
        };
    }
    Ok(Covered { made: written.len(), stopped, note })
}

/// The catalog step's three ways (and the git one's two).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum CatalogChoice {
    /// A clone of the shared catalog, kept here, pushed nowhere.
    Local { signature: Option<Signature> },
    /// A repository of one's own, on any host: a fork of the shared
    /// catalog, or an empty repository the shared catalog is pushed into.
    Git { url: String, token: Option<String>, signature: Option<Signature> },
    /// A fork made on GitHub by `gh`.
    Fork { signature: Option<Signature> },
    /// An account on a forkstify service.
    Service { address: String },
}

/// Who the catalog's commits are signed by, when this computer has no
/// git identity: written in the clone only.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Signature {
    pub name: String,
    pub mail: String,
}

/// What the step says while it works.
#[derive(Debug, Clone, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum SetupProgress {
    /// The service's sign-in page is open in the browser.
    Browser { url: String },
    /// The shared catalog is coming down.
    Fetching,
    /// The library's import: a source ("liked tracks", "liked albums",
    /// "followed artists") or a playlist's name, how far; `total` is 0
    /// when Spotify does not say (the followed artists).
    Harvest { source: String, done: usize, total: usize },
    /// The cards: `done` made so far, of `total`; `failed`, the one just
    /// tried when it could not be made.
    Card { done: usize, total: usize, failed: Option<String> },
    /// The new cards' vectors are being made.
    Vectorizing,
}

/// What "check access" found of a repository.
#[derive(Debug, Clone, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Access {
    /// It holds a catalog already: cloned as it is.
    Catalog,
    /// It is empty: the shared catalog is pushed into it.
    Empty,
}

fn catalog_dir() -> std::path::PathBuf {
    crate::service::catalog_dir()
}

fn has_catalog() -> bool {
    crate::catalog::Catalog::load(&catalog_dir()).is_ok()
}

/// "on this computer", "synced with you/forkstify-catalog", "on a
/// forkstify service", with its cards.
fn catalog_where(dir: &Path, cards: usize) -> String {
    let word = if crate::store::is_service() {
        "on a forkstify service".to_string()
    } else if crate::sync::is_local(dir) {
        "on this computer".to_string()
    } else {
        match install::remote_url(dir, "origin") {
            Some(url) => format!("synced with {}", install::short_repo(&url)),
            None => "on this computer".to_string(),
        }
    };
    format!("{word} · {cards} artist cards")
}

/// The session cannot open without a catalog nor without sound: the
/// assistant comes first.
pub fn needed() -> bool {
    !has_catalog() || !crate::sound::has_credentials()
}

pub fn state() -> SetupState {
    let (name, mail) = install::identity(None);
    let dir = catalog_dir();
    let catalog = crate::catalog::Catalog::load(&dir).ok();
    let library = crate::library::Library::load(&dir);
    SetupState {
        needed: catalog.is_none() || !crate::sound::has_credentials(),
        profile: crate::profile::active(),
        gh: install::gh_state() == install::Gh::Ready,
        name,
        mail,
        service: None,
        sound: crate::sound::has_credentials(),
        library: crate::spotify::has_refresh() && !crate::spotify::needs_reauthorization(),
        device: crate::sound::device_name(),
        catalog: catalog.is_some(),
        catalog_where: catalog.as_ref().map(|c| catalog_where(&dir, c.cards.len())),
        harvested: library.as_ref().map(|l| l.harvested.clone()).filter(|h| !h.is_empty()),
        artists: library.as_ref().map_or(0, |l| l.artists.len()),
        playlists: library.as_ref().map_or(0, |l| l.playlists.len()),
        comfort: crate::config::comfort_at_start(),
    }
}

/// The repository's branches, read without cloning, with no prompt and a
/// short wait: one the account cannot read, an empty one, or one with a
/// branch. A token, when given, is kept for HTTPS (0046, 5).
pub fn check(url: &str, token: Option<&str>) -> Result<Access, String> {
    let url = url.trim();
    if url.is_empty() {
        return Err("no address".to_string());
    }
    if let Some(token) = token.map(str::trim).filter(|t| !t.is_empty()) {
        crate::git::save_token(token)?;
    }
    match crate::git::branches_at(url) {
        Ok(0) => Ok(Access::Empty),
        Ok(_) => Ok(Access::Catalog),
        Err(why) => Err(format!("no access to {url} — {why}")),
    }
}

fn sign(dir: &Path, signature: &Option<Signature>) -> Result<(), String> {
    match signature {
        Some(s) if !s.name.trim().is_empty() && !s.mail.trim().is_empty() => install::set_identity(dir, s.name.trim(), s.mail.trim()),
        _ => Ok(()),
    }
}

/// An empty repository of one's own: the shared catalog cloned, pushed
/// into it, the reference kept as `upstream`.
fn seed_empty(url: &str) -> Result<std::path::PathBuf, String> {
    let dir = crate::config::default_catalog_dir();
    if dir.exists() {
        return Err(format!("{} exists already", dir.display()));
    }
    if let Some(parent) = dir.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    crate::git::clone(REFERENCE_URL, &dir)?;
    crate::git::rename_remote(&dir, "origin", "upstream")?;
    crate::git::set_remote(&dir, "origin", url)?;
    let branch = crate::git::branch(&crate::git::open(&dir)?)?;
    crate::git::push(&dir, "origin", &[format!("refs/heads/{branch}:refs/heads/{branch}")])?;
    crate::git::set_upstream(&dir, "origin")?;
    crate::sync::set_local(&dir, false);
    crate::config::set_catalog_path(&dir)?;
    Ok(dir)
}

/// The catalog step: the choice made, the catalog ready to read. Blocking
/// — a clone, or a sign-in that waits for the browser. What it did, in a
/// few words.
pub fn catalog(choice: &CatalogChoice, progress: impl Fn(SetupProgress)) -> Result<String, String> {
    let word = match choice {
        CatalogChoice::Service { address } => {
            let word = crate::service::sign_in(address, |url| progress(SetupProgress::Browser { url: url.to_string() }))?;
            progress(SetupProgress::Fetching);
            word
        }
        CatalogChoice::Local { signature } => {
            progress(SetupProgress::Fetching);
            let dir = install::clone_catalog(&Cloner::Git(REFERENCE_URL.to_string()), true)?;
            sign(&dir, signature)?;
            "the shared catalog, kept on this computer".to_string()
        }
        CatalogChoice::Git { url, token, signature } => {
            let access = check(url, token.as_deref())?;
            progress(SetupProgress::Fetching);
            let dir = match access {
                Access::Catalog => install::clone_catalog(&Cloner::Git(url.trim().to_string()), false)?,
                Access::Empty => seed_empty(url.trim())?,
            };
            sign(&dir, signature)?;
            format!("synced with {}", install::short_repo(url.trim()))
        }
        CatalogChoice::Fork { signature } => {
            progress(SetupProgress::Fetching);
            let dir = install::clone_catalog(&Cloner::Gh, false)?;
            sign(&dir, signature)?;
            let origin = install::remote_url(&dir, "origin").map(|u| install::short_repo(&u)).unwrap_or_default();
            format!("your fork {origin}")
        }
    };
    let catalog = crate::catalog::Catalog::load(&catalog_dir()).map_err(|e| format!("the catalog does not read ({e})"))?;
    Ok(format!("{} cards — {word}", catalog.cards.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// "check access" tells an empty repository from one with a catalog,
    /// and says why when there is none — with no git on the machine.
    #[test]
    fn check_access_reads_the_repository() {
        let root = crate::git::tests::scratch("setup-check");
        let empty = root.join("empty.git");
        crate::git::init_repo(&empty, true).unwrap();
        assert!(matches!(check(&empty.display().to_string(), None), Ok(Access::Empty)));
        let work = root.join("work");
        crate::git::tests::seeded(&work, &[("catalog.toml", "format = 1\n")]);
        assert!(matches!(check(&work.display().to_string(), None), Ok(Access::Catalog)));
        assert!(check(&root.join("nowhere").display().to_string(), None).unwrap_err().starts_with("no access"));
        let _ = std::fs::remove_dir_all(&root);
    }
}

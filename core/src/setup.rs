//! The desktop app's getting-started assistant (0045, slice 2): what its
//! steps ask of the core — the sound (step 3: the phone, or the browser),
//! reading the library (step 4: the Web API's authorization), where the
//! profile's catalog lives (step 5: this computer, a git repository, the
//! forkstify service) — and the operations behind each, blocking, off the
//! page's thread. One attempt at a time: a new one stops the one that
//! waits (a phone, a browser). The terminal's setup (`src/setup.rs`) keeps its own
//! screens over the same operations (`install`, `service`).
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

/// The session cannot open without a catalog nor without sound: the
/// assistant comes first.
pub fn needed() -> bool {
    !has_catalog() || !crate::sound::has_credentials()
}

pub fn state() -> SetupState {
    let (name, mail) = install::identity(None);
    SetupState {
        needed: needed(),
        profile: crate::profile::active(),
        gh: install::gh_state() == install::Gh::Ready,
        name,
        mail,
        service: None,
        sound: crate::sound::has_credentials(),
        library: crate::spotify::has_refresh() && !crate::spotify::needs_reauthorization(),
        device: crate::sound::device_name(),
        catalog: has_catalog(),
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

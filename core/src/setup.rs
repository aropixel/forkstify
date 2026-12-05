//! The desktop app's getting-started assistant (0045, slice 2): what its
//! catalog step asks of the core — where the profile's catalog lives
//! (the mockup's step 5: this computer, a git repository, the forkstify
//! service) and the operations behind each choice, blocking, off the
//! page's thread. The terminal's setup (`src/setup.rs`) keeps its own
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
    /// `git` is on this computer: the first two choices need it until the
    /// core embeds git (0037).
    pub git: bool,
    /// `gh` is there and signed in: "help me create it" forks for you.
    pub gh: bool,
    /// The identity git signs with, when this computer has one.
    pub name: Option<String>,
    pub mail: Option<String>,
    /// The service's address by default — none until ours is online.
    pub service: Option<String>,
}

/// The catalog step's three ways (and the git one's two).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum CatalogChoice {
    /// A clone of the shared catalog, kept here, pushed nowhere.
    Local { signature: Option<Signature> },
    /// A repository of one's own, on any host: a fork of the shared
    /// catalog, or an empty repository the shared catalog is pushed into.
    Git { url: String, signature: Option<Signature> },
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

pub fn needed() -> bool {
    crate::catalog::Catalog::load(&catalog_dir()).is_err()
}

pub fn state() -> SetupState {
    let (name, mail) = install::identity(None, "--global");
    SetupState {
        needed: needed(),
        profile: crate::profile::active(),
        git: install::git(None, &["--version"]).is_ok(),
        gh: install::gh_state() == install::Gh::Ready,
        name,
        mail,
        service: None,
    }
}

/// `git ls-remote`, with no prompt and a short wait: a repository the
/// account cannot read, an empty one, or one with a branch.
pub fn check(url: &str) -> Result<Access, String> {
    let url = url.trim();
    if url.is_empty() {
        return Err("no address".to_string());
    }
    let out = std::process::Command::new("git")
        .args(["ls-remote", "--heads", url])
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_SSH_COMMAND", "ssh -o ConnectTimeout=5 -o BatchMode=yes")
        .output()
        .map_err(|e| format!("git is not on this computer ({e})"))?;
    if !out.status.success() {
        let why = String::from_utf8_lossy(&out.stderr);
        let line = why.lines().rfind(|l| !l.trim().is_empty()).unwrap_or("no access").trim();
        return Err(format!("no access to {url} — {line}"));
    }
    Ok(if String::from_utf8_lossy(&out.stdout).trim().is_empty() { Access::Empty } else { Access::Catalog })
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
    let target = dir.display().to_string();
    install::git(None, &["clone", "--quiet", REFERENCE_URL, &target])?;
    install::git(Some(&dir), &["remote", "rename", "origin", "upstream"])?;
    install::git(Some(&dir), &["remote", "add", "origin", url])?;
    install::git(Some(&dir), &["push", "--quiet", "-u", "origin", "HEAD"])?;
    crate::sync::set_local(&dir, false);
    crate::sync::ensure_merge_driver(&dir);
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
        CatalogChoice::Git { url, signature } => {
            let access = check(url)?;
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
    /// and says why when there is none.
    #[test]
    fn check_access_reads_the_repository() {
        if install::git(None, &["--version"]).is_err() {
            eprintln!("git absent — test skipped");
            return;
        }
        let root = std::env::temp_dir().join(format!("forkstify-setup-check-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let empty = root.join("empty.git");
        install::git(None, &["init", "-q", "--bare", &empty.display().to_string()]).unwrap();
        assert!(matches!(check(&empty.display().to_string()), Ok(Access::Empty)));
        let work = root.join("work");
        install::git(None, &["init", "-q", "-b", "main", &work.display().to_string()]).unwrap();
        std::fs::write(work.join("catalog.toml"), "format = 1\n").unwrap();
        install::git(Some(&work), &["add", "-A"]).unwrap();
        install::git(Some(&work), &["-c", "user.name=T", "-c", "user.email=t@example.net", "commit", "-qm", "seed"]).unwrap();
        assert!(matches!(check(&work.display().to_string()), Ok(Access::Catalog)));
        assert!(check(&root.join("nowhere").display().to_string()).unwrap_err().starts_with("no access"));
        let _ = std::fs::remove_dir_all(&root);
    }
}

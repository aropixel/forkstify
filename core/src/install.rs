//! The setup's operations (0033, slice 5): what installing forkstify does
//! to the machine — clone or fork the catalog, sign its commits, generate
//! the cards the library is missing — whatever interface walks the steps.
//! These are the autonomous mode's, with git; the hosted service will
//! bring its own first step.
use std::path::{Path, PathBuf};

pub const REFERENCE_REPO: &str = "aropixel/forkstify-catalog";
pub const REFERENCE_URL: &str = "https://github.com/aropixel/forkstify-catalog.git";

// --- git and gh, blocking, kept short ---

pub fn git(dir: Option<&Path>, args: &[&str]) -> Result<String, String> {
    let mut command = std::process::Command::new("git");
    if let Some(dir) = dir {
        command.arg("-C").arg(dir);
    }
    let out = command.args(args).output().map_err(|e| format!("git not found ({e})"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).lines().last().unwrap_or("git failed").to_string())
    }
}

pub fn gh(args: &[&str]) -> Result<String, String> {
    let out = crate::fork::gh_command().args(args).output().map_err(|e| format!("gh not found ({e})"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).lines().last().unwrap_or("gh failed").to_string())
    }
}

/// Is `gh` there, and logged in?
#[derive(PartialEq, Clone, Copy)]
pub enum Gh {
    Ready,
    NotLoggedIn,
    Absent,
}

pub fn gh_state() -> Gh {
    match crate::fork::gh_command().args(["auth", "status"]).output() {
        Ok(out) if out.status.success() => Gh::Ready,
        Ok(_) => Gh::NotLoggedIn,
        Err(_) => Gh::Absent,
    }
}

pub fn remote_url(dir: &Path, remote: &str) -> Option<String> {
    git(Some(dir), &["remote", "get-url", remote]).ok()
}

/// `owner/repo` out of a remote url, for the screen.
pub fn short_repo(url: &str) -> String {
    let trimmed = url.trim_end_matches('/').trim_end_matches(".git");
    let mut parts = trimmed.rsplit(['/', ':']);
    let repo = parts.next().unwrap_or(trimmed);
    match parts.next() {
        Some(owner) => format!("{owner}/{repo}"),
        None => repo.to_string(),
    }
}

pub fn identity(dir: Option<&Path>, scope: &str) -> (Option<String>, Option<String>) {
    let get = |key: &str| git(dir, &["config", scope, "--get", key]).ok().filter(|v| !v.is_empty());
    (get("user.name"), get("user.email"))
}

/// Sign the catalog's commits: `git config --local`, never global — the
/// identity of the catalog's commits, not the machine's.
pub fn set_identity(dir: &Path, name: &str, mail: &str) -> Result<(), String> {
    git(Some(dir), &["config", "--local", "user.name", name])
        .and_then(|_| git(Some(dir), &["config", "--local", "user.email", mail]))
        .map(|_| ())
}

/// How the catalog is brought in: a url to clone, or `gh` forking the
/// reference for you.
pub enum Cloner {
    Git(String),
    Gh,
}

/// Clone (or fork then clone) the catalog where forkstify expects it, and
/// wire it: local mode or not, `upstream` towards the reference, the merge
/// driver of the learned layer (0017), its path in the configuration.
/// Blocking: run it off the loop. Returns where it lives.
pub fn clone_catalog(cloner: &Cloner, local: bool) -> Result<PathBuf, String> {
    let target = crate::config::default_catalog_dir();
    let already = target.join(".git").exists();
    let target_for_task = target.clone();
    let result: Result<(), String> = (|| {
        if let Some(parent) = target_for_task.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        match (cloner, already) {
            (Cloner::Git(url), false) => git(None, &["clone", "--quiet", url, &target_for_task.display().to_string()]).map(|_| ()),
            (Cloner::Git(url), true) => git(Some(&target_for_task), &["remote", "set-url", "origin", url]).map(|_| ()),
            (Cloner::Gh, _) => {
                // fork if not yet forked (idempotent), then clone through
                // gh: it sets the protocol one chose, and adds upstream
                gh(&["repo", "fork", REFERENCE_REPO, "--clone=false"])?;
                let login = gh(&["api", "user", "--jq", ".login"])?;
                let repo = format!("{login}/forkstify-catalog");
                if already {
                    let url = gh(&["repo", "view", &repo, "--json", "url", "--jq", ".url"])?;
                    git(Some(&target_for_task), &["remote", "set-url", "origin", &url]).map(|_| ())
                } else {
                    gh(&["repo", "clone", &repo, &target_for_task.display().to_string()]).map(|_| ())
                }
            }
        }
    })();
    result?;
    crate::sync::set_local(&target, local);
    if !local && remote_url(&target, "upstream").is_none() {
        let _ = git(Some(&target), &["remote", "add", "upstream", REFERENCE_URL]);
    }
    crate::sync::ensure_merge_driver(&target);
    crate::config::set_catalog_path(&target)?;
    Ok(target)
}

/// A card generated for the library's coverage, taken in: written, the
/// `audience` links pointing at it checked (0026), added to the catalog in
/// memory. Its slug, or why not. The batch commit comes after.
pub fn adopt_draft(dir: &Path, catalog: &mut crate::catalog::Catalog, draft: crate::generate::Draft) -> Result<String, String> {
    let card = toml::from_str::<crate::catalog::Card>(&draft.toml).map_err(|e| e.to_string())?;
    let mut edit = crate::edit::create_card(dir, &draft.slug, &draft.name, &draft.toml, draft.tops, draft.links)?;
    crate::edit::confirm_audience(dir, &mut edit, &draft.slug, &card.tags, &mut catalog.cards)?;
    catalog.cards.insert(draft.slug.clone(), card);
    Ok(draft.slug)
}

/// The texts the fresh cards are vectorized from (0019).
pub fn texts_of(catalog: &crate::catalog::Catalog, written: &[String]) -> Vec<String> {
    written.iter().map(|slug| crate::embed::text_of(slug, &catalog.cards[slug], &catalog.cards)).collect()
}

/// The vectors of freshly written cards (0019), from their texts, then one
/// commit for the batch. How many were vectorized, why the vectors failed if they did,
/// and whether the commit went in. Blocking.
pub fn vectorize_and_commit(dir: &Path, written: &[String], texts: &[String]) -> (usize, Option<String>, Result<(), String>) {
    let mut vectorized = 0;
    let mut failed = None;
    match crate::embed::embed(texts) {
        // each line of the index keeps the fingerprint of the text it came
        // from (2026-09-21)
        Ok(vectors) => {
            for (n, (slug, vector)) in written.iter().zip(&vectors).enumerate() {
                if crate::embed::write_vector(dir, slug, &texts[n], vector).is_ok() {
                    vectorized += 1;
                }
            }
        }
        Err(why) => failed = Some(why),
    }
    if !crate::store::commits() {
        // the service store: the next round sends the cards (0045)
        return (vectorized, failed, Ok(()));
    }
    let commit = git(Some(dir), &["add", "cards", "vectors"]).and_then(|_| {
        git(
            Some(dir),
            &[
                "commit",
                "-q",
                "-m",
                &format!("library: {} cards generated", written.len()),
                "-m",
                &format!("{}\n\n{}", written.join("\n"), crate::sync::trailer("edit")),
            ],
        )
    });
    (vectorized, failed, commit.map(|_| ()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_remote_reads_as_owner_slash_repo() {
        assert_eq!(short_repo("git@github.com:kbyjoel/forkstify-catalog.git"), "kbyjoel/forkstify-catalog");
        assert_eq!(short_repo("https://github.com/aropixel/forkstify-catalog"), "aropixel/forkstify-catalog");
        assert_eq!(short_repo("forkstify-catalog"), "forkstify-catalog");
    }
}

//! Synchronising the catalogue between machines (0017): `learned/` is
//! committed and pushed by the application itself, pulled at start, and
//! merged counter by counter when two machines learned at once.
//!
//! Every commit forkstify makes carries a trailer — `Forkstify: <kind>
//! <version>` — which is what lets anyone count them across public forks:
//! `gh api search/commits -f q='"Forkstify:"' --jq .total_count`.
//!
//! Commit messages are in English: they are a public interface of the
//! repository, like the file format. Git itself is embedded (0046).

use std::path::Path;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The trailer of every commit made by forkstify. `kind` says which gesture
/// wrote it: `learned`, `edit`, `import`, `discography`…
pub fn trailer(kind: &str) -> String {
    format!("Forkstify: {kind} {VERSION}")
}

/// Does `learned/` hold anything not committed yet?
pub fn dirty(dir: &Path) -> bool {
    crate::git::dirty(dir, "learned")
}

/// A merge or a rebase stopped half-way — by the command line, in a clone
/// from before 0046: nothing may be committed on top — a commit of the
/// learned would take in whatever the stopped operation left on disk
/// (Joel, 2026-10-20: a rebase that stopped had removed six learned files,
/// and the ten-minute commit recorded their removal).
pub fn in_progress(dir: &Path) -> bool {
    let git_dir = dir.join(".git");
    git_dir.join("MERGE_HEAD").exists() || git_dir.join("rebase-merge").exists() || git_dir.join("rebase-apply").exists()
}

/// Commit what listening wrote. `Ok(None)` when there was nothing to
/// commit; `Ok(Some(subject))` otherwise.
pub fn commit_learned(dir: &Path) -> Result<Option<String>, String> {
    if in_progress(dir) {
        return Err("a merge or a rebase is stopped in the catalog — :catalog, or git, first".to_string());
    }
    if !dirty(dir) {
        return Ok(None);
    }
    let changed = crate::git::changes(dir, "HEAD", None, "learned").unwrap_or_default();
    let untracked = untracked_learned(dir);
    let artists = changed.iter().map(|(_, p)| p).chain(&untracked).filter(|p| p.starts_with("learned/artists/")).count();
    let marks = changed.iter().map(|(_, p)| p).chain(&untracked).filter(|p| p.starts_with("learned/marks/")).count();
    let patches = changed.iter().map(|(_, p)| p).chain(&untracked).filter(|p| p.starts_with("learned/patches/")).count();
    let mut parts = Vec::new();
    if artists > 0 {
        parts.push(format!("{artists} artist{}", if artists > 1 { "s" } else { "" }));
    }
    if marks > 0 {
        parts.push(format!("{marks} mark file{}", if marks > 1 { "s" } else { "" }));
    }
    if patches > 0 {
        parts.push(format!("{patches} patch{}", if patches > 1 { "es" } else { "" }));
    }
    if parts.is_empty() {
        parts.push(format!("{} file(s)", changed.len() + untracked.len()));
    }
    let subject = format!("learned: {}", parts.join(", "));
    let message = crate::git::message(&subject, None, &trailer("learned"));
    if !crate::git::commit_paths(dir, &["learned".to_string()], &message)? {
        return Ok(None);
    }
    Ok(Some(subject))
}

/// The learned files git does not know yet — a diff against the index
/// does not list them.
fn untracked_learned(dir: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut stack = vec![dir.join("learned")];
    while let Some(folder) = stack.pop() {
        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if let Ok(relative) = path.strip_prefix(dir) {
                let relative = relative.to_string_lossy().to_string();
                if crate::git::show(dir, "HEAD", &relative).is_none() {
                    found.push(relative);
                }
            }
        }
    }
    found
}

/// Commit whatever changed in one folder of the catalogue, and nothing
/// else — what is staged or modified elsewhere stays as it is. `Ok(false)`
/// when the folder had nothing to commit.
pub fn commit_folder(dir: &Path, folder: &str, subject: &str, body: Option<&str>, kind: &str) -> Result<bool, String> {
    // the service store commits nothing; a harvested discography is sent
    // at once, off the caller's thread (0045, 4)
    if !crate::store::commits() {
        if folder == "discography" {
            let dir = dir.to_path_buf();
            std::thread::spawn(move || crate::service::send_discographies(&dir));
        }
        return Ok(false);
    }
    crate::git::commit_paths(dir, &[folder.to_string()], &crate::git::message(subject, body, &trailer(kind)))
}

pub fn push(dir: &Path) -> Result<(), String> {
    if is_local(dir) {
        return Ok(());
    }
    let (remote, branch) = crate::git::upstream(dir)?;
    let here = crate::git::branch(&crate::git::open(dir)?)?;
    crate::git::push(dir, &remote, &[format!("refs/heads/{here}:refs/heads/{branch}")])
}

/// A clone of the reference without a fork of one's own (the setup's
/// "nothing — local mode"): everything works, the learned is committed
/// but never pushed. Marked in the clone's config, never versioned.
pub fn is_local(dir: &Path) -> bool {
    crate::git::config_get(dir, "forkstify.local").is_some_and(|v| v.trim() == "true")
}

pub fn set_local(dir: &Path, local: bool) {
    let _ = crate::git::config_set(dir, "forkstify.local", if local { "true" } else { "false" });
}

/// Commit what we learned here, then bring in what the other machines
/// learned — a fast-forward when only they moved, a merge when both did
/// (0046, 3): the learned counters merged one by one, the vectors' index
/// line by line, a card changed on both sides kept as it is here, the
/// other kept aside. Returns a short word for the screen.
pub fn pull(dir: &Path) -> Result<String, String> {
    let committed = commit_learned(dir)?.is_some();
    if is_local(dir) {
        return Ok(if committed { "learned committed, local".to_string() } else { "local".to_string() });
    }
    let (remote, branch) = crate::git::upstream(dir)?;
    crate::git::fetch(dir, &remote)?;
    let theirs = format!("refs/remotes/{remote}/{branch}");
    if crate::git::rev(dir, &theirs).is_none() {
        // an empty remote: nothing to bring in
        return Ok(if committed { "learned committed, up to date".to_string() } else { "up to date".to_string() });
    }
    let message = crate::git::message("Merge the learned of another computer", None, &trailer("learned"));
    let merged = crate::git::merge(dir, &theirs, &message, false, settle_between_computers)?;
    let moved = !matches!(merged, crate::git::Merged::UpToDate);
    Ok(match (committed, moved) {
        (true, false) => "learned committed, up to date".to_string(),
        (true, true) => "learned committed, catalog updated".to_string(),
        (false, false) => "up to date".to_string(),
        (false, true) => "catalog updated".to_string(),
    })
}

/// Two computers changed the same files: what each kind of file wants.
fn settle_between_computers(merging: &mut crate::git::Merging) -> Result<(), String> {
    use crate::git::Settle;
    for conflict in merging.conflicts()? {
        let text = |side: &Option<Vec<u8>>| side.as_ref().map(|b| String::from_utf8_lossy(b).to_string());
        let (base, ours, theirs) = (text(&conflict.ancestor), text(&conflict.ours), text(&conflict.theirs));
        let how = if conflict.path.starts_with("learned/artists/") {
            match (&ours, &theirs) {
                (Some(ours), Some(theirs)) => Settle::Content(crate::learned::merge_artist(base.as_deref(), ours, theirs)?.into_bytes()),
                // removed on one side, learned on the other: the counters stay
                (None, Some(_)) => Settle::Theirs,
                _ => Settle::Ours,
            }
        } else if conflict.path.starts_with("learned/patches/") {
            // the newer version wins whole; taken off on one side, it is
            // off (0070)
            match (&ours, &theirs) {
                (Some(ours), Some(theirs)) => Settle::Content(crate::patch::merge(ours, theirs).into_bytes()),
                (None, _) => Settle::Ours,
                (_, None) => Settle::Theirs,
            }
        } else if conflict.path == "vectors/vectors.jsonl" {
            Settle::Content(crate::embed::merge_index_text(base.as_deref(), ours.as_deref().unwrap_or(""), theirs.as_deref().unwrap_or("")).into_bytes())
        } else {
            if let (Some(slug), Some(theirs)) = (conflict.path.strip_prefix("cards/").and_then(|p| p.strip_suffix(".toml")), &theirs) {
                crate::fork::put_aside(slug, theirs);
            }
            Settle::Ours
        };
        merging.settle(&conflict.path, how)?;
    }
    Ok(())
}

/// Commit and push now — the way out of a session.
pub fn sync(dir: &Path) -> Result<String, String> {
    let committed = commit_learned(dir)?;
    push(dir)?;
    let local = is_local(dir);
    Ok(match (committed, local) {
        (Some(subject), false) => format!("learned pushed — {subject}"),
        (Some(subject), true) => format!("learned committed, local — {subject}"),
        (None, false) => "nothing new, all pushed".to_string(),
        (None, true) => "nothing new, local".to_string(),
    })
}

/// `:sync` — the whole round, what the start does and could not: the
/// learned committed, the other machines' brought in, ours pushed. The
/// way back from "not synced" without relaunching (Joel, 2026-10-20).
pub fn resync(dir: &Path) -> Result<String, String> {
    let word = pull(dir)?;
    push(dir)?;
    Ok(if is_local(dir) { word } else { format!("{word}, pushed") })
}

/// What the status line says of a sync that failed: the reason, short —
/// "offline" was said for anything, a stopped rebase included.
pub fn failed(why: &str) -> String {
    let short: String = why.chars().take(60).collect();
    format!("⇅ not synced — {short} · :sync to retry")
}

/// `forkstify merge-learned <base> <ours> <theirs>`: git's merge driver
/// contract — the result goes into `ours`, a non-zero exit means conflict.
pub fn merge_learned(base: &Path, ours: &Path, theirs: &Path) -> Result<(), String> {
    let read = |p: &Path| std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()));
    let base_text = read(base).unwrap_or_default();
    let merged = crate::learned::merge_artist(
        if base_text.trim().is_empty() { None } else { Some(base_text.as_str()) },
        &read(ours)?,
        &read(theirs)?,
    )?;
    std::fs::write(ours, merged).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::git::tests::{push_main, scratch, seeded, signed_clone, write};

    /// Two computers learned at once, one of them also took an update from
    /// the reference: the start merges — the counters added up, the
    /// vectors' lines of both kept, the update and its learned left alone
    /// (Joel's 2026-10-20, when a rebase replayed the reference flat).
    #[test]
    fn two_computers_merge_their_learned() {
        let root = scratch("sync-test");
        let seed = root.join("seed");
        seeded(
            &seed,
            &[
                ("cards/a.toml", "format = 1\n"),
                ("learned/mbid.json", "{}\n"),
                ("learned/artists/a.toml", "plays = 1.0\n"),
                ("vectors/vectors.jsonl", "{\"slug\": \"a\", \"v\": [1]}\n"),
            ],
        );
        let bare = root.join("fork.git");
        crate::git::init_repo(&bare, true).unwrap();
        crate::git::set_remote(&seed, "origin", &bare.display().to_string()).unwrap();
        push_main(&seed);
        let here = root.join("here");
        let there = root.join("there");
        signed_clone(&bare, &here);
        signed_clone(&bare, &there);

        write(&there, &[("learned/artists/a.toml", "plays = 3.0\n"), ("cards/b.toml", "format = 1\n"), ("vectors/vectors.jsonl", "{\"slug\": \"a\", \"v\": [1]}\n{\"slug\": \"b\", \"v\": [2]}\n")]);
        commit_learned(&there).unwrap();
        crate::git::commit_paths(&there, &[], "b").unwrap();
        sync(&there).unwrap();

        write(&here, &[("learned/artists/a.toml", "plays = 2.0\n"), ("cards/c.toml", "format = 1\n"), ("vectors/vectors.jsonl", "{\"slug\": \"a\", \"v\": [1]}\n{\"slug\": \"c\", \"v\": [3]}\n")]);
        crate::git::commit_paths(&here, &["cards".to_string(), "vectors".to_string()], "c").unwrap();
        let word = resync(&here).expect("resync");
        assert!(word.contains("pushed"), "{word}");
        assert!(!in_progress(&here));
        assert!(here.join("cards/b.toml").exists() && here.join("cards/c.toml").exists());
        assert!(here.join("learned/mbid.json").exists());
        let counters = std::fs::read_to_string(here.join("learned/artists/a.toml")).unwrap();
        assert!(counters.contains("plays = 4"), "1 + 1 here + 2 there: {counters}");
        let index = std::fs::read_to_string(here.join("vectors/vectors.jsonl")).unwrap();
        assert_eq!(index.lines().count(), 3, "{index}");
        assert!(!crate::git::dirty(&here, ""), "clean after the merge");

        // the other computer takes it in by a fast-forward
        assert_eq!(pull(&there).unwrap(), "catalog updated");
        assert!(there.join("cards/c.toml").exists());

        // nothing is committed while a merge is stopped
        std::fs::write(here.join(".git/MERGE_HEAD"), crate::git::rev(&here, "HEAD").unwrap()).unwrap();
        write(&here, &[("learned/artists/a.toml", "plays = 9.0\n")]);
        assert!(commit_learned(&here).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }
}

//! The fork facing the reference — workstream B of
//! `docs/design/before-release.md`, screens of `Catalogue.dc.html` (Joel,
//! 20/09/2026). Three gestures under `C`: `Cd` **diff**, what this catalog
//! has beyond the reference; `Cp` **propose**, offer those cards upstream
//! as one pull request; `Cu` **update**, bring the reference into the
//! fork. Plus `:catalog`, the state in one line, and `:catalog fork <url>`,
//! the way out of the local mode.
//!
//! The personal overlay is never stored, it is **computed**
//! ([0008](../docs/decisions/0008-the-fork-is-the-overlay.md)): in a
//! fork, what is yours is your commits, and `git diff upstream/main`
//! renders them card by card. A proposal carries the **state of the
//! cards**, never the history of `main` — which mixes in the learned
//! (0014, never upstream) and the vectors (0019, derived). An update is a
//! **merge**, not a rebase: `main` is shared by two machines, rewriting
//! pushed commits would break the other one.
//!
//! Everything here blocks on git (and on the network for fetch and push):
//! the session runs it off the loop, in `spawn_blocking`. Git is embedded
//! (0046): `crate::git`.
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const PROPOSAL_BRANCH: &str = "proposal";

/// Where `gh` is: on the PATH, or where a version manager keeps it —
/// launched from the desktop's bar, forkstify does not have a shell's
/// PATH, and the first `Cp` went to the browser for that (Joel,
/// 20/09/2026).
pub fn gh_command() -> std::process::Command {
    let home = std::env::var("HOME").unwrap_or_default();
    let candidates = [
        format!("{home}/.local/share/mise/shims/gh"),
        format!("{home}/.local/bin/gh"),
        "/usr/local/bin/gh".to_string(),
        "/usr/bin/gh".to_string(),
    ];
    let on_path = std::env::var("PATH")
        .unwrap_or_default()
        .split(':')
        .any(|dir| Path::new(dir).join("gh").is_file());
    if on_path {
        return std::process::Command::new("gh");
    }
    match candidates.iter().find(|c| Path::new(c).is_file()) {
        Some(found) => std::process::Command::new(found),
        None => std::process::Command::new("gh"),
    }
}

fn gh(args: &[&str]) -> Result<String, String> {
    let out = gh_command().args(args).output().map_err(|e| format!("gh not found ({e})"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).lines().last().unwrap_or("gh failed").to_string())
    }
}

/// Is `gh` there and logged in? The proposal goes through it when so, the
/// browser otherwise (Joel, 19/09/2026).
pub fn gh_ready() -> bool {
    gh_command().args(["auth", "status"]).output().is_ok_and(|out| out.status.success())
}

/// `owner/repo` out of a remote url.
pub fn short_repo(url: &str) -> String {
    let trimmed = url.trim_end_matches('/').trim_end_matches(".git");
    let mut parts = trimmed.rsplit(['/', ':']);
    let repo = parts.next().unwrap_or(trimmed);
    match parts.next() {
        Some(owner) => format!("{owner}/{repo}"),
        None => repo.to_string(),
    }
}

fn remote_url(dir: &Path, remote: &str) -> Option<String> {
    crate::git::remote_url(dir, remote)
}

/// The reference's branch, as known locally: `upstream/main` in a fork,
/// `origin/main` in a plain clone of the reference (local mode). A fork
/// whose `upstream` was never fetched has no reference yet — it does not
/// fall back on `origin`, which is the fork itself: every card would then
/// look already known, and `Cd` would show nothing (Joel, 2026-09-24).
fn base(dir: &Path) -> Result<String, String> {
    let fork = remote_url(dir, "upstream").is_some();
    let candidates: &[&str] = if fork { &["upstream/main", "upstream/master"] } else { &["origin/main", "origin/master"] };
    candidates
        .iter()
        .find(|reference| crate::git::rev(dir, reference).is_some())
        .map(|reference| reference.to_string())
        .ok_or_else(|| {
            if fork {
                "the reference has not been fetched yet — Cd, Cp and Cu fetch it".to_string()
            } else {
                "no reference known — this catalog has no remote".to_string()
            }
        })
}

/// The reference's copy of a card, as last fetched — `None` for a card
/// the reference does not have, `Err` when there is no reference to ask
/// (a local catalog, or a fork never fetched). Read at once, no network:
/// what the card marks as personal (3.3b).
pub fn reference_card(dir: &Path, slug: &str) -> Result<Option<String>, String> {
    if crate::store::is_hub() {
        return Ok(crate::hub::reference::card(&crate::hub::files::Places::of(dir), slug));
    }
    let base = base(dir)?;
    Ok(crate::git::show(dir, &base, &format!("cards/{slug}.toml")))
}

/// Bring the reference up to date before comparing to it: a fork fetches
/// `upstream`. Offline, the last fetch serves; never fetched, there is
/// nothing to compare to.
pub fn fetch_reference(dir: &Path) -> Result<(), String> {
    if remote_url(dir, "upstream").is_none() {
        return Ok(());
    }
    match crate::git::fetch(dir, "upstream") {
        Ok(_) => Ok(()),
        Err(why) => base(dir).map(|_| ()).map_err(|_| format!("the reference could not be fetched: {why}")),
    }
}

fn updated_file() -> PathBuf {
    crate::config::state_dir().join("catalog-updated")
}

// --- the cards the last update brought: "new" in the lists (0053) ---

fn arrivals_file() -> PathBuf {
    crate::config::state_dir().join("arrivals.toml")
}

/// The last update that brought cards: when, and which. One batch, on
/// this machine only: the next update that brings cards replaces it.
#[derive(Debug, Default, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Arrivals {
    pub date: String,
    pub slugs: Vec<String>,
}

pub fn note_arrivals(slugs: Vec<String>) {
    if slugs.is_empty() {
        return;
    }
    let arrivals = Arrivals { date: crate::learned::today_iso(), slugs };
    if let Ok(text) = toml::to_string(&arrivals) {
        let _ = std::fs::create_dir_all(crate::config::state_dir());
        let _ = std::fs::write(arrivals_file(), text);
    }
}

pub fn arrivals() -> Arrivals {
    std::fs::read_to_string(arrivals_file()).ok().and_then(|t| toml::from_str(&t).ok()).unwrap_or_default()
}

/// A merge stopped on cards by the command line, before 0046: what HEAD
/// was, for the index to regenerate when `:catalog` resumes.
fn pending_file() -> PathBuf {
    crate::config::state_dir().join("catalog-update-pending")
}

// --- a card changed on both sides: mine kept, the other aside (0046, 4) ---

fn aside_dir() -> PathBuf {
    crate::config::state_dir().join("aside").join("cards")
}

/// The other side's card — the reference's, or another computer's — kept
/// aside while mine stays in the catalog, until it is settled.
pub fn put_aside(slug: &str, text: &str) {
    let _ = std::fs::create_dir_all(aside_dir());
    let _ = std::fs::write(aside_path(slug), text);
}

pub fn aside_path(slug: &str) -> PathBuf {
    aside_dir().join(format!("{slug}.toml"))
}

/// The cards waiting with another version aside, in order.
pub fn aside() -> Vec<String> {
    let mut slugs: Vec<String> = std::fs::read_dir(aside_dir())
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| entry.file_name().to_str().and_then(|n| n.strip_suffix(".toml")).map(String::from))
        .collect();
    slugs.sort();
    slugs
}

/// The card is settled: the version aside goes.
pub fn settle_aside(slug: &str) {
    let _ = std::fs::remove_file(aside_path(slug));
}

fn slug_of(path: &str) -> String {
    path.rsplit('/').next().unwrap_or(path).trim_end_matches(".toml").to_string()
}

// --- :catalog — the state in one line ---

pub struct Status {
    pub origin: Option<String>,
    pub upstream: Option<String>,
    pub local: bool,
    pub ahead: usize,
    pub behind: usize,
    /// The date of the last `Cu`, if any.
    pub updated: Option<String>,
    pub cards: usize,
    /// Cards beyond the reference (new ones).
    pub extra: usize,
    /// A merge stopped by the command line, before 0046.
    pub merging: bool,
    /// Cards changed on both sides, the other version aside.
    pub aside: Vec<String>,
}

/// The date of the last update from the reference, if any.
pub fn last_updated() -> Option<String> {
    std::fs::read_to_string(updated_file()).ok().map(|d| d.trim().to_string()).filter(|d| !d.is_empty())
}

/// How many commits of the reference, as last fetched, this catalog has
/// not taken in — `None` when there is no reference to compare with.
pub fn behind(dir: &Path) -> Option<usize> {
    if crate::store::is_hub() || crate::sync::is_local(dir) {
        return None;
    }
    let base = base(dir).ok()?;
    crate::git::ahead_behind(dir, "HEAD", &base).map(|(_, behind)| behind)
}

pub fn status(dir: &Path) -> Status {
    let local = crate::sync::is_local(dir);
    let origin = remote_url(dir, "origin").map(|u| short_repo(&u));
    let upstream = remote_url(dir, "upstream").map(|u| short_repo(&u));
    let (ahead, behind) = base(dir).ok().and_then(|base| crate::git::ahead_behind(dir, "HEAD", &base)).unwrap_or((0, 0));
    let cards = crate::git::list(dir, "HEAD", "cards").len();
    let extra = base(dir)
        .and_then(|base| crate::git::changes(dir, &base, None, "cards"))
        .map(|changes| changes.iter().filter(|(kind, _)| *kind == 'A').count())
        .unwrap_or(0);
    let updated = std::fs::read_to_string(updated_file()).ok().map(|d| d.trim().to_string()).filter(|d| !d.is_empty());
    Status {
        origin,
        upstream,
        local,
        ahead,
        behind,
        updated,
        cards,
        extra,
        merging: dir.join(".git/MERGE_HEAD").exists(),
        aside: aside(),
    }
}

impl Status {
    /// The one line of `:catalog`, and the lines under it.
    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        if self.merging {
            lines.push("⊘ a merge is stopped in the catalog, from git by hand — :catalog completes it once nothing is unmerged".to_string());
        }
        if !self.aside.is_empty() {
            lines.push(format!(
                "⊘ changed on both sides, yours kept, the other aside: {} — o compares them",
                self.aside.join(", ")
            ));
        }
        match (&self.origin, self.local) {
            (_, true) => lines.push("⇅ local — no fork, the learned commits and stays here · :catalog fork <url> to leave".to_string()),
            (Some(origin), false) => lines.push(format!(
                "⇅ {origin} · {} ahead · {} behind · {}",
                self.ahead,
                self.behind,
                match &self.updated {
                    Some(date) => format!("updated from the reference on {date}"),
                    None => "never updated from the reference".to_string(),
                }
            )),
            (None, false) => lines.push("⇅ no remote — the learned commits and stays here".to_string()),
        }
        lines.push(String::new());
        lines.push(format!(
            "  origin    {}",
            match (&self.origin, self.local) {
                (Some(o), false) => format!("{o} — the learned is pushed there every ten minutes"),
                (Some(o), true) => format!("{o} — the reference, read only"),
                (None, _) => "none".to_string(),
            }
        ));
        lines.push(format!("  upstream  {}", self.upstream.clone().unwrap_or_else(|| if self.local { "origin is the reference".into() } else { "none".into() })));
        lines.push(format!("  cards     {} — {} beyond the reference", self.cards, self.extra));
        lines.push(String::new());
        lines.push("  Cd the detail · Cp propose · Cu update".to_string());
        lines
    }
}

// --- Cd — what this catalog has beyond the reference ---

/// One card of the diff.
pub struct Change {
    pub slug: String,
    pub name: String,
    /// New card: its first tags, and how many links.
    pub summary: String,
    /// Edited card: lines added and removed.
    pub added: usize,
    pub removed: usize,
    /// Edited card: the sections touched — "tops · similar, member".
    pub sections: String,
    /// The provenance note of an added link, when there is one.
    pub note: String,
}

pub struct Diff {
    pub base: String,
    pub new: Vec<Change>,
    pub edited: Vec<Change>,
    pub removed: usize,
    /// The discographies added or changed (0027): MusicBrainz data, carried
    /// by the proposal, listed but not read.
    pub discographies: Vec<String>,
    pub updated: Option<String>,
}

/// The sections of a card a diff touches, from its added and removed
/// lines: tops, tags, description, mbid, spotify, the link types…
pub fn sections_of(diff: &str) -> (BTreeSet<String>, Vec<String>) {
    let mut sections = BTreeSet::new();
    let mut notes = Vec::new();
    for line in diff.lines() {
        let Some(rest) = line.strip_prefix('+').or_else(|| line.strip_prefix('-')) else { continue };
        if rest.starts_with("++") || rest.starts_with("--") {
            continue;
        }
        let trimmed = rest.trim();
        let key = trimmed.split('=').next().unwrap_or("").trim();
        let section = match key {
            "name" | "mbid" | "spotify" | "description" | "tags" | "begin" | "end" | "origin" | "generated" => key.to_string(),
            _ if trimmed.starts_with("{ to") || trimmed.starts_with("{to") => {
                if let Some(note) = trimmed.split("note = \"").nth(1) {
                    notes.push(note.split('"').next().unwrap_or("").to_string());
                }
                trimmed
                    .split("type = \"")
                    .nth(1)
                    .and_then(|t| t.split('"').next())
                    .map(str::to_string)
                    .unwrap_or_else(|| "links".to_string())
            }
            _ if trimmed.starts_with("{ track") => "doors".to_string(),
            _ if trimmed.starts_with('"') => "tops".to_string(),
            "tops" | "links" | "doors" => continue,
            _ => continue,
        };
        sections.insert(section);
    }
    (sections, notes)
}

fn card_summary(text: &str) -> (String, String) {
    let mut name = String::new();
    let mut tags: Vec<String> = Vec::new();
    let mut links = 0;
    let mut similar = 0;
    let mut audience = 0;
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("name = ") {
            name = rest.trim_matches('"').to_string();
        } else if let Some(rest) = trimmed.strip_prefix("tags = [") {
            tags = rest.trim_end_matches(']').split(',').map(|t| t.trim().trim_matches('"').to_string()).filter(|t| !t.is_empty()).take(2).collect();
        } else if trimmed.starts_with("{ to") {
            links += 1;
            if trimmed.contains("type = \"similar\"") {
                similar += 1;
            } else if trimmed.contains("type = \"audience\"") {
                audience += 1;
            }
        }
    }
    let mut summary = tags.join(", ");
    if links > 0 {
        if !summary.is_empty() {
            summary.push_str(" · ");
        }
        let counted: Vec<String> = [(similar, "similar"), (audience, "audience")]
            .iter()
            .filter(|(n, _)| *n > 0)
            .map(|(n, kind)| format!("{n} {kind}"))
            .collect();
        summary.push_str(&match counted.as_slice() {
            [only] if similar + audience == links => only.clone(),
            [] => format!("{links} links"),
            _ => format!("{links} links, {}", counted.join(", ")),
        });
    }
    (name, summary)
}

/// The cards this catalog holds beyond the reference, without fetching:
/// what git already knows, compared from where the fork last met the
/// reference — `true` for a card added here, `false` for one edited. Empty
/// when there is no reference to compare with (the local mode).
pub fn changed_cards(dir: &Path) -> std::collections::HashMap<String, bool> {
    let mut changed = std::collections::HashMap::new();
    if crate::store::is_hub() {
        // against the reference's archive (0045): new, or changed
        let places = crate::hub::files::Places::of(dir);
        for entry in std::fs::read_dir(dir.join("cards")).into_iter().flatten().flatten() {
            let Some(name) = entry.file_name().to_str().map(String::from) else { continue };
            let Some(slug) = name.strip_suffix(".toml") else { continue };
            let reference = crate::hub::reference::card(&places, slug);
            let here = std::fs::read_to_string(entry.path()).ok();
            if reference != here {
                changed.insert(slug.to_string(), reference.is_none());
            }
        }
        return changed;
    }
    let Ok(base) = base(dir) else { return changed };
    // touched here since the fork last met the reference, and not yet
    // the same in the reference as it stands: a card the reference took
    // in (a proposal merged) is not mine to propose any more
    let from = crate::git::merge_base(dir, "HEAD", &base).unwrap_or(base.clone());
    for (kind, path) in crate::git::changes(dir, &from, None, "cards").unwrap_or_default() {
        if kind == 'D' {
            continue;
        }
        let theirs = crate::git::show(dir, &base, &path);
        if theirs.is_some() && theirs == crate::git::show(dir, "HEAD", &path) {
            continue;
        }
        changed.insert(slug_of(&path), theirs.is_none());
    }
    changed
}

/// Proposing to the reference from the hub store is not in v1 (0038).
fn git_only() -> Result<(), String> {
    if crate::store::is_hub() {
        return Err("proposing to the reference goes through a git catalog — not yet from the hub".to_string());
    }
    Ok(())
}

pub fn diff(dir: &Path) -> Result<Diff, String> {
    git_only()?;
    fetch_reference(dir)?;
    let base = base(dir)?;
    let mut new = Vec::new();
    let mut edited = Vec::new();
    let mut removed = 0;
    for (kind, path) in crate::git::changes(dir, &base, None, "cards")? {
        let path = path.as_str();
        let slug = slug_of(path);
        match kind {
            'A' => {
                let text = std::fs::read_to_string(dir.join(path)).unwrap_or_default();
                let (name, summary) = card_summary(&text);
                new.push(Change {
                    name: if name.is_empty() { crate::generate::pretty(&slug) } else { name },
                    slug,
                    summary,
                    added: 0,
                    removed: 0,
                    sections: String::new(),
                    note: String::new(),
                });
            }
            'D' => removed += 1,
            _ => {
                let (added, removed_lines, text) = crate::git::file_diff(dir, &base, None, path);
                let (sections, notes) = sections_of(&text);
                let name = std::fs::read_to_string(dir.join(path)).map(|t| card_summary(&t).0).unwrap_or_default();
                edited.push(Change {
                    name: if name.is_empty() { crate::generate::pretty(&slug) } else { name },
                    slug,
                    summary: String::new(),
                    added,
                    removed: removed_lines,
                    sections: sections.into_iter().collect::<Vec<_>>().join(", "),
                    note: notes.first().cloned().unwrap_or_default(),
                });
            }
        }
    }
    new.sort_by(|a, b| a.name.cmp(&b.name));
    edited.sort_by(|a, b| a.name.cmp(&b.name));
    let mut discographies: Vec<String> = crate::git::changes(dir, &base, None, "discography")?.iter().map(|(_, path)| slug_of(path)).collect();
    discographies.sort();
    let updated = std::fs::read_to_string(updated_file()).ok().map(|d| d.trim().to_string()).filter(|d| !d.is_empty());
    Ok(Diff { base, new, edited, removed, discographies, updated })
}

impl Diff {
    pub fn is_empty(&self) -> bool {
        self.new.is_empty() && self.edited.is_empty() && self.removed == 0 && self.discographies.is_empty()
    }

    /// The overlay of `Cd`: the count and the date, the new cards, the
    /// edited ones — the cards only, never learned/ nor vectors/.
    pub fn lines(&self, at_most: usize) -> Vec<String> {
        let mut lines = Vec::new();
        if self.is_empty() {
            lines.push(format!("nothing beyond {} — the catalog is the reference's", self.base));
            return lines;
        }
        lines.push(format!(
            "{} card(s) beyond the reference · {}",
            self.new.len() + self.edited.len(),
            match &self.updated {
                Some(date) => format!("updated on {date}"),
                None => "never updated".to_string(),
            }
        ));
        lines.push(format!("+ {} new · ~ {} edited · {} removed", self.new.len(), self.edited.len(), self.removed));
        if !self.discographies.is_empty() {
            lines.push(format!("+ {} discography(ies) — MusicBrainz data", self.discographies.len()));
        }
        if !self.new.is_empty() {
            lines.push(String::new());
            lines.push("new".to_string());
            for change in self.new.iter().take(at_most) {
                lines.push(format!("  + {:<24} {}", change.name.chars().take(24).collect::<String>(), change.summary));
            }
            if self.new.len() > at_most {
                lines.push(format!("  … {} more", self.new.len() - at_most));
            }
        }
        if !self.edited.is_empty() {
            lines.push(String::new());
            lines.push("edited — these are the ones that need an ear upstream".to_string());
            for change in &self.edited {
                let mut line = format!("  ~ {:<24} +{} −{}  {}", change.name.chars().take(24).collect::<String>(), change.added, change.removed, change.sections);
                if !change.note.is_empty() {
                    line.push_str(&format!(" — {}", change.note));
                }
                lines.push(line);
            }
        }
        lines
    }

    /// The pull request, written for the reviewer (0022, English): the new
    /// cards first, one line each, to skim; the edited ones after, to read.
    /// Who wrote a card is a question for git, not for the title (0025).
    pub fn title(&self) -> String {
        let mut parts = Vec::new();
        if !self.new.is_empty() {
            parts.push(format!("{} new", self.new.len()));
        }
        if !self.edited.is_empty() {
            parts.push(format!("{} edited", self.edited.len()));
        }
        let cards = self.new.len() + self.edited.len();
        let discographies = match self.discographies.len() {
            0 => String::new(),
            1 => "1 discography".to_string(),
            n => format!("{n} discographies"),
        };
        match (cards, discographies.is_empty()) {
            (0, false) => format!("Propose {discographies}"),
            (_, true) => format!("Propose {cards} cards ({})", parts.join(", ")),
            (_, false) => format!("Propose {cards} cards ({}) and {discographies}", parts.join(", ")),
        }
    }

    pub fn body(&self) -> String {
        let mut body = String::new();
        if !self.new.is_empty() {
            body.push_str(&format!("## New cards ({}) — to skim\n\n", self.new.len()));
            for change in &self.new {
                body.push_str(&format!("- {}{}\n", change.slug, if change.summary.is_empty() { String::new() } else { format!(" · {}", change.summary) }));
            }
            body.push('\n');
        }
        if !self.edited.is_empty() {
            body.push_str(&format!("## Edited cards ({}) — please read\n\n", self.edited.len()));
            for change in &self.edited {
                if change.added + change.removed == 0 {
                    body.push_str(&format!("- {} · {}\n", change.slug, change.sections));
                } else {
                    body.push_str(&format!("- {} +{} −{} · {}\n", change.slug, change.added, change.removed, change.sections));
                }
                if !change.note.is_empty() {
                    body.push_str(&format!("  source: {}\n", change.note));
                }
            }
            body.push('\n');
        }
        if self.removed > 0 {
            body.push_str(&format!("{} card(s) removed.\n\n", self.removed));
        }
        if !self.discographies.is_empty() {
            body.push_str(&format!(
                "## Discographies ({}) — MusicBrainz data, nothing to read\n\n{}\n\n",
                self.discographies.len(),
                self.discographies.join(", ")
            ));
        }
        body.push_str(&crate::sync::trailer("proposal"));
        body.push('\n');
        body
    }
}

// --- Cp — propose the cards to the reference ---

pub struct Proposal {
    pub title: String,
    pub body: String,
    pub count: usize,
    /// `owner:proposal` — the head of the pull request.
    pub head: String,
    /// `owner/repo` — the reference.
    pub upstream: String,
    /// The pull request already open on this branch, updated by the push.
    pub existing: Option<String>,
    /// `gh` will create it on `y`; otherwise the browser opened already.
    pub through_gh: bool,
    /// The gh account, when `gh` is there — said on the confirmation.
    pub account: Option<String>,
}

/// Where the proposal was prepared before 0046, in a worktree apart: gone.
fn old_worktree(dir: &Path) {
    let _ = std::fs::remove_dir_all(crate::config::state_dir().join("proposal"));
    let _ = std::fs::remove_dir_all(dir.join(".git/worktrees/proposal"));
}

/// The proposal: the state of the cards on a branch `proposal` from
/// `upstream/main`, its commit made in memory (0046, 6) — the clone the
/// session reads never changes branch, the learned goes on committing on
/// `main` — one commit, pushed with force: one open proposal at a time,
/// rewritten.
pub fn propose(dir: &Path) -> Result<Proposal, String> {
    git_only()?;
    if crate::sync::is_local(dir) {
        return Err("local mode — nothing to propose from: :catalog fork <url> first".to_string());
    }
    let upstream_url = remote_url(dir, "upstream").ok_or("no upstream remote — this catalog is not a fork of the reference")?;
    let origin_url = remote_url(dir, "origin").ok_or("no origin remote")?;
    let diff = diff(dir)?; // fetches upstream first
    if diff.is_empty() {
        return Err("nothing beyond the reference — nothing to propose".to_string());
    }
    old_worktree(dir);
    let (title, body) = (diff.title(), diff.body());
    let message = format!("{title}\n\n{}", body.trim_end());
    if crate::git::commit_folders_on(dir, &diff.base, "HEAD", &["cards", "discography"], &message, PROPOSAL_BRANCH)?.is_none() {
        return Err("nothing to propose once the cards are compared".to_string());
    }
    send(dir, &origin_url, &upstream_url, title, body, diff.new.len() + diff.edited.len(), PROPOSAL_BRANCH)
}

/// The proposal branch pushed, and what follows: the open pull request
/// updated, or `gh` ready to open one, or the browser's comparison page.
fn send(dir: &Path, origin_url: &str, upstream_url: &str, title: String, body: String, count: usize, branch: &str) -> Result<Proposal, String> {
    crate::git::push(dir, "origin", &[format!("+refs/heads/{branch}:refs/heads/{branch}")])?;

    let owner = short_repo(origin_url).split('/').next().unwrap_or("me").to_string();
    let head = format!("{owner}:{branch}");
    let upstream = short_repo(upstream_url);
    let through_gh = gh_ready();
    let account = through_gh.then(|| gh(&["api", "user", "--jq", ".login"]).ok()).flatten();
    // GitHub only opens a pull request between repositories of one fork
    // network — and detaches the private forks of a repository that goes
    // public (Joel, 20/09/2026: "Head repository can't be blank…"). Said
    // in one sentence, with the way out, rather than GraphQL's list.
    if through_gh {
        let origin_repo = short_repo(origin_url);
        let parent = gh(&["api", &format!("repos/{origin_repo}"), "--jq", ".parent.full_name // empty"]).unwrap_or_default();
        if parent != upstream {
            return Err(format!(
                "{origin_repo} is not a fork of {upstream} for GitHub{} — a private fork is detached when the reference goes public: rename it, fork the reference again under its name, push main and proposal there",
                if parent.is_empty() { String::new() } else { format!(" (it descends from {parent})") }
            ));
        }
    }
    // `gh pr list --head` wants the bare branch name, not `owner:branch`
    // — with the latter it answers nothing, and `y` then ran into "a pull
    // request already exists" (Joel, 20/09/2026); the owner is filtered
    // on the answer instead
    let existing = if through_gh {
        gh(&[
            "pr",
            "list",
            "--repo",
            &upstream,
            "--head",
            branch,
            "--state",
            "open",
            "--json",
            "url,headRepositoryOwner",
            "--jq",
            &format!(".[] | select(.headRepositoryOwner.login == \"{owner}\") | .url"),
        ])
        .ok()
        .and_then(|out| out.lines().next().map(str::to_string))
        .filter(|u| !u.is_empty())
    } else {
        None
    };
    // the push rewrote the branch: the open pull request follows, and so
    // does its text, written for the reviewer
    if let Some(url) = &existing {
        let _ = gh(&["pr", "edit", url, "--title", &title, "--body", &body]);
    }
    if !through_gh && existing.is_none() {
        // the browser: the comparison page, title and body in the url —
        // one reads, one clicks. Nothing leaves without that click.
        let url = format!(
            "https://github.com/{upstream}/compare/main...{}?expand=1&title={}&body={}",
            head.replace(':', ":"),
            crate::spotify::encode(&title),
            crate::spotify::encode(&body)
        );
        let _ = std::process::Command::new("xdg-open").arg(&url).spawn();
    }
    Ok(Proposal { title, body, count, head, upstream, existing, through_gh, account })
}

// --- "my catalog", changed by me: propose a selection (0056) ---

/// One card changed here, told as a person reads it (0056, 3): what
/// changed, and the before and after of what can be shown. Links are
/// never in it, nor an edited card's tops — they are mine, never proposed
/// (0055, 0057); a new card's tops are what it is born with.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct CardChange {
    pub slug: String,
    pub name: String,
    /// A card the reference does not have.
    pub new: bool,
    /// What changed, as codes the interface words: `name`, `tags`,
    /// `description`, `mbid`, `spotify`, `dates`, `origin`, `doors`,
    /// `discography`.
    pub what: Vec<String>,
    pub tags_before: Vec<String>,
    pub tags_after: Vec<String>,
    pub tops_after: Vec<String>,
    pub description_before: Option<String>,
    pub description_after: Option<String>,
}

/// What "changed by me" can propose, or why it cannot yet.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Changes {
    pub cards: Vec<CardChange>,
    /// Proposing is not possible from here, said why: the hub store
    /// (0056, 5), the local mode, no reference fetched.
    pub unavailable: Option<String>,
}

fn parse_card(text: &str) -> Option<crate::catalog::Card> {
    toml::from_str(text).ok()
}

/// The cards and discographies changed here, without fetching, as
/// `changed_cards` (0056): touched since the fork last met the reference,
/// compared with the reference as last fetched — so what a merged
/// proposal brought into it is not offered again. The app fetches the
/// reference on opening "changed by me" (`Command::FetchReference`).
pub fn changes(dir: &Path) -> Changes {
    let unavailable = if crate::store::is_hub() {
        Some("proposing from the hub is not there yet — a git catalog proposes".to_string())
    } else if crate::sync::is_local(dir) {
        Some("local mode — make a fork of the reference to propose to it".to_string())
    } else {
        None
    };
    let Ok(base) = base(dir) else {
        return Changes { cards: vec![], unavailable: Some(unavailable.unwrap_or_else(|| "the reference has not been fetched yet".to_string())) };
    };
    if crate::store::is_hub() {
        return Changes { cards: vec![], unavailable };
    }
    let from = crate::git::merge_base(dir, "HEAD", &base).unwrap_or(base.clone());
    let mut cards: std::collections::BTreeMap<String, CardChange> = Default::default();
    for (kind, path) in crate::git::changes(dir, &from, None, "cards").unwrap_or_default() {
        if kind == 'D' {
            continue;
        }
        let slug = slug_of(&path);
        let Some(mine) = std::fs::read_to_string(dir.join(&path)).ok().and_then(|t| parse_card(&t)) else { continue };
        let theirs = crate::git::show(dir, &base, &path).and_then(|t| parse_card(&t));
        let mut what = Vec::new();
        if let Some(theirs) = &theirs {
            let mut differs = |code: &str, yes: bool| {
                if yes {
                    what.push(code.to_string());
                }
            };
            differs("name", mine.name != theirs.name);
            differs("mbid", mine.mbid != theirs.mbid);
            differs("spotify", mine.spotify != theirs.spotify);
            differs("tags", mine.tags != theirs.tags);
            differs("doors", mine.doors != theirs.doors);
            differs("dates", mine.begin != theirs.begin || mine.end != theirs.end);
            differs("origin", mine.origin != theirs.origin);
            differs("description", mine.description != theirs.description);
            if what.is_empty() {
                continue; // only links or tops differ: mine, never proposed (0055, 0057)
            }
        }
        let theirs = theirs.as_ref();
        cards.insert(
            slug.clone(),
            CardChange {
                name: mine.name.clone(),
                new: theirs.is_none(),
                what,
                tags_before: theirs.map(|c| c.tags.clone()).unwrap_or_default(),
                tags_after: mine.tags.clone(),
                tops_after: mine.tops.clone(),
                description_before: theirs.and_then(|c| c.description.clone()),
                description_after: mine.description.clone(),
                slug,
            },
        );
    }
    for (kind, path) in crate::git::changes(dir, &from, None, "discography").unwrap_or_default() {
        if kind == 'D' {
            continue;
        }
        let theirs = crate::git::show(dir, &base, &path);
        if theirs.is_some() && theirs == crate::git::show(dir, "HEAD", &path) {
            continue; // the reference has it as it is here
        }
        let slug = slug_of(&path);
        let entry = cards.entry(slug.clone()).or_insert_with(|| CardChange {
            name: std::fs::read_to_string(dir.join(format!("cards/{slug}.toml")))
                .ok()
                .and_then(|t| parse_card(&t))
                .map(|c| c.name)
                .unwrap_or_else(|| crate::generate::pretty(&slug)),
            slug: slug.clone(),
            new: false,
            what: vec![],
            tags_before: vec![],
            tags_after: vec![],
            tops_after: vec![],
            description_before: None,
            description_after: None,
        });
        entry.what.push("discography".to_string());
    }
    let mut cards: Vec<CardChange> = cards.into_values().collect();
    cards.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Changes { cards, unavailable }
}

/// Propose a selection (0056): only these artists' cards and
/// discographies on the proposal branch, a card edited here carrying the
/// reference's links rather than mine (0055); the pull request titled from
/// the selection, with a word for whoever reviews it.
pub fn propose_selection(dir: &Path, slugs: &[String], word: Option<&str>) -> Result<Proposal, String> {
    git_only()?;
    if crate::sync::is_local(dir) {
        return Err("local mode — nothing to propose from: make a fork of the reference first".to_string());
    }
    let upstream_url = remote_url(dir, "upstream").ok_or("no upstream remote — this catalog is not a fork of the reference")?;
    let origin_url = remote_url(dir, "origin").ok_or("no origin remote")?;
    fetch_reference(dir)?;
    let base = base(dir)?;
    let chosen: Vec<CardChange> = changes(dir).cards.into_iter().filter(|c| slugs.contains(&c.slug)).collect();
    if chosen.is_empty() {
        return Err("nothing chosen to propose".to_string());
    }
    let mut files = Vec::new();
    let (mut new, mut edited, mut discographies) = (Vec::new(), Vec::new(), Vec::new());
    for change in &chosen {
        if change.what.iter().any(|w| w != "discography") || change.new {
            let path = format!("cards/{}.toml", change.slug);
            let Some(mine) = crate::git::show(dir, "HEAD", &path) else { continue };
            let text = match crate::git::show(dir, &base, &path) {
                Some(reference) => crate::edit::array_as_reference(&crate::edit::links_as_reference(&mine, &reference), &reference, "tops"),
                None => mine,
            };
            files.push((path, Some(text)));
            if change.new { &mut new } else { &mut edited }.push(change);
        }
        if change.what.iter().any(|w| w == "discography") {
            let path = format!("discography/{}.toml", change.slug);
            if let Some(text) = crate::git::show(dir, "HEAD", &path) {
                files.push((path, Some(text)));
                discographies.push(change.slug.clone());
            }
        }
    }
    let diff = Diff {
        base: base.clone(),
        new: new.iter().map(|c| Change { slug: c.slug.clone(), name: c.name.clone(), summary: c.tags_after.iter().take(2).cloned().collect::<Vec<_>>().join(", "), added: 0, removed: 0, sections: String::new(), note: String::new() }).collect(),
        edited: edited.iter().map(|c| Change { slug: c.slug.clone(), name: c.name.clone(), summary: String::new(), added: 0, removed: 0, sections: c.what.iter().filter(|w| *w != "discography").cloned().collect::<Vec<_>>().join(", "), note: String::new() }).collect(),
        removed: 0,
        discographies,
        updated: None,
    };
    let title = diff.title();
    let mut body = String::new();
    if let Some(word) = word.map(str::trim).filter(|w| !w.is_empty()) {
        body.push_str(word);
        body.push_str("\n\n");
    }
    body.push_str(&diff.body());
    old_worktree(dir);
    let message = format!("{title}\n\n{}", body.trim_end());
    if crate::git::commit_files_on(dir, &base, &files, &message, PROPOSAL_BRANCH)?.is_none() {
        return Err("nothing to propose once compared with the reference".to_string());
    }
    send(dir, &origin_url, &upstream_url, title, body, chosen.len(), PROPOSAL_BRANCH)
}

/// The reference's copy of a patch, as last fetched — `None` for one the
/// reference does not have, `Err` when there is no reference to ask.
pub fn reference_patch(dir: &Path, slug: &str) -> Result<Option<String>, String> {
    if crate::store::is_hub() {
        let places = crate::hub::files::Places::of(dir);
        return Ok(std::fs::read_to_string(places.pristine.join("patches").join(format!("{slug}.toml"))).ok());
    }
    let base = base(dir)?;
    Ok(crate::git::show(dir, &base, &format!("patches/{slug}.toml")))
}

/// Propose a patch made here to the reference (0071, 6): its file and
/// the cards of its artists the reference lacks, on a branch of its own
/// — `patch-<slug>` — so it is a pull request apart from the cards'.
/// Proposing it again updates the same pull request.
pub fn propose_patch(dir: &Path, slug: &str, word: Option<&str>) -> Result<Proposal, String> {
    git_only()?;
    if crate::sync::is_local(dir) {
        return Err("local mode — nothing to propose from: make a fork of the reference first".to_string());
    }
    let upstream_url = remote_url(dir, "upstream").ok_or("no upstream remote — this catalog is not a fork of the reference")?;
    let origin_url = remote_url(dir, "origin").ok_or("no origin remote")?;
    fetch_reference(dir)?;
    let base = base(dir)?;
    let path = format!("patches/{slug}.toml");
    let text = crate::git::show(dir, "HEAD", &path).ok_or_else(|| format!("{path} is not committed"))?;
    let patch = crate::patch::parse(&text)?;
    let mut files = vec![(path, Some(text))];
    let mut cards = Vec::new();
    for artist in patch.artists.keys() {
        let card = format!("cards/{artist}.toml");
        if crate::git::show(dir, &base, &card).is_none() {
            if let Some(mine) = crate::git::show(dir, "HEAD", &card) {
                files.push((card, Some(mine)));
                cards.push(artist.clone());
            }
        }
    }
    let known = crate::git::show(dir, &base, &format!("patches/{slug}.toml")).is_some();
    let title = if known { format!("Patch: {}, version {}", patch.name, patch.version) } else { format!("Patch: {}", patch.name) };
    let mut body = String::new();
    if let Some(word) = word.map(str::trim).filter(|w| !w.is_empty()) {
        body.push_str(word);
        body.push_str("\n\n");
    }
    body.push_str(&format!(
        "`patches/{slug}.toml` — {}, by {}: {} artists, {} links.\n\n{}\n",
        patch.kind,
        patch.by,
        patch.artists.len(),
        patch.links.len(),
        patch.description
    ));
    if !cards.is_empty() {
        body.push_str(&format!("\nIts artists the reference lacks, their cards with it: {}.\n", cards.join(", ")));
    }
    old_worktree(dir);
    let branch = format!("patch-{slug}");
    let message = format!("{title}\n\n{}", body.trim_end());
    if crate::git::commit_files_on(dir, &base, &files, &message, &branch)?.is_none() {
        return Err("the reference already has this patch as it is".to_string());
    }
    send(dir, &origin_url, &upstream_url, title, body, 1 + cards.len(), &branch)
}

/// The reference's branch, as known locally (`base`): what `forkstify
/// qualify` builds on.
pub fn reference_base(dir: &Path) -> Result<String, String> {
    base(dir)
}

/// A branch built in memory sent as a pull request on the reference, by
/// the maintainer's own tools (`forkstify qualify`): pushed to the fork,
/// then the open pull request updated, or one opened through gh, or the
/// browser's comparison page. The second value is the pull request opened.
pub fn send_branch(dir: &Path, title: String, body: String, count: usize, branch: &str) -> Result<(Proposal, Option<Result<String, String>>), String> {
    let upstream_url = remote_url(dir, "upstream").ok_or("no upstream remote — this catalog is not a fork of the reference")?;
    let origin_url = remote_url(dir, "origin").ok_or("no origin remote")?;
    let proposal = send(dir, &origin_url, &upstream_url, title, body, count, branch)?;
    let opened = (proposal.through_gh && proposal.existing.is_none()).then(|| create_pull_request(&proposal));
    Ok((proposal, opened))
}

/// `y` on the proposal: the pull request, through gh.
pub fn create_pull_request(proposal: &Proposal) -> Result<String, String> {
    gh(&[
        "pr",
        "create",
        "--repo",
        &proposal.upstream,
        "--head",
        &proposal.head,
        "--title",
        &proposal.title,
        "--body",
        &proposal.body,
    ])
    .map(|out| out.lines().last().unwrap_or("").to_string())
}

/// A comment on a pull request, through gh: `forkstify qualify`'s report
/// of each pass.
pub fn comment_pull_request(url: &str, body: &str) -> Result<(), String> {
    gh(&["pr", "comment", url, "--body", body]).map(|_| ())
}

// --- Cu — bring the reference into the fork ---

pub struct Update {
    /// Cards added or changed by the reference.
    pub cards: usize,
    /// Cards changed on both sides, the reference's kept aside: (slug,
    /// what each side changed).
    pub conflicts: Vec<(String, String)>,
    pub word: String,
}

/// What each side changed on a card, said in a sentence.
fn conflict_reason(dir: &Path, base_commit: &str, theirs: &str, ours: &str, path: &str) -> String {
    let describe = |against: &str| -> String {
        let (_, _, text) = crate::git::file_diff(dir, base_commit, Some(against), path);
        let (sections, _) = sections_of(&text);
        let list: Vec<String> = sections.into_iter().collect();
        if list.is_empty() {
            "the same lines".to_string()
        } else {
            list.join(", ")
        }
    };
    format!("upstream changed the {} · you changed the {}", describe(theirs), describe(ours))
}

pub fn update(dir: &Path) -> Result<Update, String> {
    if crate::store::is_hub() {
        return crate::hub::update(dir);
    }
    update_with(dir, true)
}

/// `regenerate`: the index after a merge that changed cards — off in the
/// tests, which have no model to run.
pub fn update_with(dir: &Path, regenerate: bool) -> Result<Update, String> {
    if crate::sync::is_local(dir) {
        // the reference is origin: a pull is the update
        return crate::sync::pull(dir).map(|word| Update { cards: 0, conflicts: Vec::new(), word });
    }
    if dir.join(".git/MERGE_HEAD").exists() {
        return resume(dir);
    }
    // the learned first, as :sync does — a merge wants a clean tree
    crate::sync::commit_learned(dir)?;
    crate::git::fetch(dir, "upstream")?;
    let reference = base(dir)?;
    let before = crate::git::rev(dir, "HEAD").ok_or("the catalog has no commit")?;
    let theirs = crate::git::rev(dir, &reference).ok_or("the reference is not fetched")?;
    let base_commit = crate::git::merge_base(dir, "HEAD", &reference).unwrap_or_else(|| before.clone());
    let mut kept: Vec<(String, String, String)> = Vec::new();
    let message = crate::git::message("Update from the reference", None, &crate::sync::trailer("update"));
    crate::git::merge(dir, &theirs, &message, true, |merging| {
        // the learned is the fork's own (0014): whatever the reference
        // did to `learned/` — it carried one until 2026-09-20, and
        // removing it would delete, in every fork, the files nobody had
        // touched since (Joel, 2026-10-20) — it stays exactly as it was
        merging.keep_ours("learned")?;
        for conflict in merging.conflicts()? {
            if conflict.path.starts_with("cards/") {
                // mine stays, the reference's aside (0046, 4)
                if let Some(text) = &conflict.theirs {
                    kept.push((slug_of(&conflict.path), conflict.path.clone(), String::from_utf8_lossy(text).to_string()));
                }
                merging.settle(&conflict.path, crate::git::Settle::Ours)?;
            } else {
                // the vectors are regenerated anyway, the tooling and the
                // discographies are the reference's
                merging.settle(&conflict.path, crate::git::Settle::Theirs)?;
            }
        }
        Ok(())
    })?;
    let mut conflicts = Vec::new();
    for (slug, path, text) in kept {
        put_aside(&slug, &text);
        conflicts.push((slug, conflict_reason(dir, &base_commit, &theirs, &before, &path)));
    }
    let mut update = finish(dir, &before, regenerate)?;
    update.conflicts = conflicts;
    Ok(update)
}

/// After a merge: the index regenerated when cards changed, the date
/// remembered. An index that could not be regenerated is said, never
/// fatal: `forkstify vectors` catches up, as after an import.
fn finish(dir: &Path, before: &str, regenerate: bool) -> Result<Update, String> {
    let cards = crate::git::changes(dir, before, Some("HEAD"), "cards")?.len();
    let mut regenerated = false;
    let mut caveat = String::new();
    if cards > 0 && regenerate {
        let outcome = crate::catalog::Catalog::load(dir)
            .map_err(|e| e.to_string())
            .and_then(|catalog| crate::embed::regenerate(dir, &catalog.cards));
        match outcome {
            Ok(_) => {
                let message = crate::git::message("Index regenerated after the update", None, &crate::sync::trailer("update"));
                crate::git::commit_paths(dir, &["vectors".to_string()], &message)?;
                regenerated = true;
            }
            Err(why) => caveat = format!(" · index not regenerated ({why}) — forkstify vectors will catch up"),
        }
    }
    let _ = std::fs::write(updated_file(), crate::learned::today_iso());
    let _ = std::fs::remove_file(pending_file());
    // pushed at once: an update left unpushed is a merge the next start
    // would have to bring in again — best effort, the sync retries
    let _ = crate::sync::push(dir);
    let word = match (cards, regenerated) {
        (0, _) => "up to date with the reference".to_string(),
        (n, true) => format!("{n} card(s) from the reference · index regenerated"),
        (n, false) => format!("{n} card(s) from the reference{caveat}"),
    };
    Ok(Update { cards, conflicts: Vec::new(), word })
}

/// `:catalog` while a merge stopped by the command line waits (a clone
/// from before 0046): once nothing is unmerged, it is committed and the
/// index follows.
pub fn resume(dir: &Path) -> Result<Update, String> {
    resume_with(dir, true)
}

pub fn resume_with(dir: &Path, regenerate: bool) -> Result<Update, String> {
    let before = std::fs::read_to_string(pending_file()).map(|t| t.trim().to_string()).unwrap_or_default();
    if dir.join(".git/MERGE_HEAD").exists() {
        let message = crate::git::message("Update from the reference", None, &crate::sync::trailer("update"));
        crate::git::finish_stopped_merge(dir, &message)?;
    }
    if before.is_empty() {
        return Err("nothing to resume".to_string());
    }
    finish(dir, &before, regenerate)
}

// --- :catalog fork <url> — out of the local mode ---

pub fn fork(dir: &Path, url: &str) -> Result<String, String> {
    if !crate::sync::is_local(dir) {
        return Err("this catalog is a fork already".to_string());
    }
    let reference = remote_url(dir, "origin").ok_or("no origin remote")?;
    if remote_url(dir, "upstream").is_none() {
        crate::git::set_remote(dir, "upstream", &reference)?;
    }
    crate::git::set_remote(dir, "origin", url)?;
    let branch = crate::git::branch(&crate::git::open(dir)?)?;
    crate::git::push(dir, "origin", &[format!("refs/heads/{branch}:refs/heads/{branch}")])?;
    crate::git::set_upstream(dir, "origin")?;
    crate::sync::set_local(dir, false);
    Ok(format!("⇅ fork {} — the learned will be pushed there from now on", short_repo(url)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_card_diff_names_its_sections() {
        let diff = "\
--- a/cards/the-cure.toml
+++ b/cards/the-cure.toml
@@ -12,2 +12,3 @@
-  \"A Forest\",
+  \"A Forest\",
+  \"Lullaby\",
@@ -20 +21 @@
+  { to = \"siouxsie\", type = \"member\", note = \"linked while listening, 2026-09-06\" },
-description = \"old\"
+description = \"new\"
";
        let (sections, notes) = sections_of(diff);
        assert_eq!(sections.into_iter().collect::<Vec<_>>(), vec!["description", "member", "tops"]);
        assert_eq!(notes, vec!["linked while listening, 2026-09-06"]);
    }

    #[test]
    fn a_new_card_sums_up_in_a_line() {
        let card = "format = 1\nname = \"Codeine\"\nmbid = \"x\"\n\ntags = [\"slowcore\", \"us\", \"90s\"]\n\nlinks = [\n  { to = \"duster\", type = \"similar\" },\n  { to = \"low\", type = \"similar\" },\n]\n";
        let (name, summary) = card_summary(card);
        assert_eq!(name, "Codeine");
        assert_eq!(summary, "slowcore, us · 2 similar");
        // 0026: what a service reports is counted for what it is
        let (_, summary) = card_summary(&card.replace("{ to = \"low\", type = \"similar\" }", "{ to = \"low\", type = \"audience\" }"));
        assert_eq!(summary, "slowcore, us · 2 links, 1 similar, 1 audience");
    }

    /// The pull request is written for the reviewer: the new cards to
    /// skim, the edited ones to read, the trailer last.
    #[test]
    fn the_proposal_reads_in_two_lists() {
        let diff = Diff {
            base: "upstream/main".into(),
            new: vec![Change { slug: "codeine".into(), name: "Codeine".into(), summary: "slowcore · 4 similar".into(), added: 0, removed: 0, sections: String::new(), note: String::new() }],
            edited: vec![Change { slug: "the-cure".into(), name: "The Cure".into(), summary: String::new(), added: 3, removed: 1, sections: "member, tops".into(), note: "listening, 09/2026".into() }],
            removed: 0,
            discographies: Vec::new(),
            updated: None,
        };
        assert_eq!(diff.title(), "Propose 2 cards (1 new, 1 edited)");
        let body = diff.body();
        assert!(body.starts_with("## New cards (1) — to skim\n\n- codeine · slowcore · 4 similar\n"), "{body}");
        assert!(body.contains("## Edited cards (1) — please read\n\n- the-cure +3 −1 · member, tops\n  source: listening, 09/2026\n"), "{body}");
        assert!(body.trim_end().ends_with(&crate::sync::trailer("proposal")), "{body}");
        let lines = diff.lines(10);
        assert!(lines[1].contains("+ 1 new · ~ 1 edited · 0 removed"), "{:?}", lines);
        assert!(lines.iter().any(|l| l.contains("~ The Cure") && l.contains("+3 −1") && l.contains("member, tops")), "{:?}", lines);
        // discographies ride along, listed but not read
        let with = Diff { discographies: vec!["codeine".into(), "the-cure".into()], ..diff };
        assert_eq!(with.title(), "Propose 2 cards (1 new, 1 edited) and 2 discographies");
        assert!(with.body().contains("## Discographies (2) — MusicBrainz data, nothing to read\n\ncodeine, the-cure\n"), "{}", with.body());
        let only = Diff { new: Vec::new(), edited: Vec::new(), ..with };
        assert_eq!(only.title(), "Propose 2 discographies");
        assert!(!only.is_empty());
    }

    /// Three repositories in a temp dir — the reference (bare), the fork
    /// (bare), and the clone the session reads — and the three gestures
    /// on them: what is beyond the reference, the proposal branch, the
    /// update that merges, and the one that keeps my card and puts the
    /// reference's aside.
    #[test]
    fn diff_propose_and_update_on_real_repositories() {
        use crate::git::tests::{push_main, scratch, seeded, signed_clone, write};
        let root = scratch("fork-test");
        let card = |name: &str, tops: &[&str]| {
            format!(
                "format = 1\nname = \"{name}\"\nmbid = \"{}\"\n\ntags = [\"post-punk\"]\n\ntops = [\n{}]\n",
                name.to_lowercase(),
                tops.iter().map(|t| format!("  \"{t}\",\n")).collect::<String>()
            )
        };
        let commit_all = |dir: &Path, message: &str| crate::git::commit_paths(dir, &[], message).unwrap();

        // the reference: one card, seeded through a working copy — it
        // carried a learned/ once (until 2026-09-20)
        let reference = root.join("reference.git");
        crate::git::init_repo(&reference, true).unwrap();
        let seed = root.join("seed");
        seeded(
            &seed,
            &[
                ("cards/the-cure.toml", &card("The Cure", &["A Forest"])),
                ("catalog.toml", "[proximity]\nsimilar = 4\n"),
                ("learned/mbid.json", "{}\n"),
                ("learned/artists/slowdive.toml", "plays = 2.0\n"),
            ],
        );
        crate::git::set_remote(&seed, "origin", &reference.display().to_string()).unwrap();
        push_main(&seed);

        // the fork (bare, a copy of the reference) and its clone: origin =
        // the fork, upstream = the reference
        let fork_bare = root.join("fork.git");
        crate::git::init_repo(&fork_bare, true).unwrap();
        crate::git::set_remote(&seed, "fork", &fork_bare.display().to_string()).unwrap();
        crate::git::push(&seed, "fork", &["refs/heads/main:refs/heads/main".to_string()]).unwrap();
        let clone = root.join("clone");
        signed_clone(&fork_bare, &clone);
        crate::git::set_remote(&clone, "upstream", &reference.display().to_string()).unwrap();
        // not fetched yet: the reference is unknown, and origin — the fork
        // itself — never stands in for it
        assert!(base(&clone).unwrap_err().contains("not been fetched"));

        // what is mine: a new generated card, a top added, some learned
        write(
            &clone,
            &[
                ("cards/codeine.toml", &card("Codeine", &["D"])),
                ("cards/the-cure.toml", &card("The Cure", &["A Forest", "Lullaby"])),
                ("learned/artists/the-cure.toml", "plays = 3.0\n"),
                ("discography/codeine.toml", "format = 1\n"),
            ],
        );
        commit_all(&clone, "mine");

        // Cd fetches the reference on its own
        let diff = diff(&clone).expect("diff");
        assert_eq!(base(&clone).as_deref(), Ok("upstream/main"));
        assert_eq!(diff.new.len(), 1);
        assert_eq!(diff.new[0].name, "Codeine");
        assert_eq!(diff.edited.len(), 1);
        assert_eq!(diff.edited[0].slug, "the-cure");
        assert_eq!((diff.edited[0].added, diff.edited[0].removed), (1, 0));
        assert_eq!(diff.edited[0].sections, "tops");
        assert_eq!(diff.discographies, ["codeine"]);
        assert_eq!(diff.title(), "Propose 2 cards (1 new, 1 edited) and 1 discography");
        // "my catalog" reads the same, from what is fetched, without fetching
        let changed = changed_cards(&clone);
        assert_eq!(changed.len(), 2);
        assert_eq!(changed.get("codeine"), Some(&true));
        assert_eq!(changed.get("the-cure"), Some(&false));

        // the proposal: a branch on the fork, from the reference, the
        // cards only — no learned, one commit
        let proposal = propose(&clone).expect("propose");
        assert_eq!(proposal.count, 2);
        assert!(!proposal.through_gh || proposal.existing.is_none());
        let files = crate::git::list(&fork_bare, PROPOSAL_BRANCH, "cards");
        assert!(files.contains(&"cards/codeine.toml".to_string()), "{files:?}");
        assert_eq!(crate::git::list(&fork_bare, PROPOSAL_BRANCH, "discography"), vec!["discography/codeine.toml".to_string()]);
        // the fork's learned never leaves with a proposal
        assert!(crate::git::show(&fork_bare, PROPOSAL_BRANCH, "learned/artists/the-cure.toml").is_none());
        let upstream_main = crate::git::rev(&clone, "upstream/main").unwrap();
        let proposed = crate::git::open(&fork_bare).unwrap();
        let tip = proposed.revparse_single(PROPOSAL_BRANCH).unwrap().peel_to_commit().unwrap();
        assert_eq!(tip.parent_id(0).unwrap().to_string(), upstream_main, "one commit on the reference");
        assert_eq!(tip.summary(), Some("Propose 2 cards (1 new, 1 edited) and 1 discography"));
        // a second proposal rewrites the same branch
        let again = propose(&clone).expect("propose again");
        assert_eq!(again.count, 2);

        // the reference moves on: a new card — the update merges it, and
        // commits the learned first; and it drops its learned: the fork's,
        // untouched since, stays
        write(&seed, &[("cards/slowdive.toml", &card("Slowdive", &["Alison"]))]);
        std::fs::remove_dir_all(seed.join("learned")).unwrap();
        commit_all(&seed, "slowdive");
        push_main(&seed);
        write(&clone, &[("learned/artists/codeine.toml", "plays = 1.0\n")]);
        let update = update_with(&clone, false).expect("update");
        assert_eq!(update.cards, 1, "{}", update.word);
        assert!(update.conflicts.is_empty());
        assert!(clone.join("cards/slowdive.toml").exists());
        assert!(clone.join("cards/codeine.toml").exists());
        assert!(!crate::git::dirty(&clone, ""), "clean after the update");
        assert!(clone.join("learned/mbid.json").exists(), "the reference's removal does not reach the fork's learned");
        assert!(clone.join("learned/artists/slowdive.toml").exists());
        assert_eq!(std::fs::read_to_string(clone.join("learned/artists/codeine.toml")).unwrap(), "plays = 1.0\n");
        assert_eq!(crate::git::open(&clone).unwrap().head().unwrap().peel_to_commit().unwrap().summary(), Some("Update from the reference"));

        // both sides touch the same line of the same card: mine stays, the
        // reference's waits aside — the update goes through
        write(&seed, &[("cards/the-cure.toml", &card("The Cure", &["A Forest", "Boys Don't Cry"]))]);
        commit_all(&seed, "tops upstream");
        push_main(&seed);
        let kept = update_with(&clone, false).expect("update, mine kept");
        assert_eq!(kept.conflicts.len(), 1, "{:?}", kept.conflicts);
        assert_eq!(kept.conflicts[0].0, "the-cure");
        assert!(kept.conflicts[0].1.contains("tops"), "{}", kept.conflicts[0].1);
        assert!(!clone.join(".git/MERGE_HEAD").exists(), "nothing left half-way");
        assert!(std::fs::read_to_string(clone.join("cards/the-cure.toml")).unwrap().contains("Lullaby"));
        assert!(std::fs::read_to_string(aside_path("the-cure")).unwrap().contains("Boys Don't Cry"));
        assert!(status(&clone).aside.contains(&"the-cure".to_string()));
        settle_aside("the-cure");
        assert!(!status(&clone).aside.contains(&"the-cure".to_string()));
        assert!(clone.join("learned/mbid.json").exists());

        // the proposal merged: the reference now holds my card and its
        // discography as they are here — once fetched, without any update,
        // "changed by me" no longer offers them
        assert!(changes(&clone).cards.iter().any(|c| c.slug == "codeine"));
        write(&seed, &[("cards/codeine.toml", &card("Codeine", &["D"])), ("discography/codeine.toml", "format = 1\n")]);
        commit_all(&seed, "merged proposal");
        push_main(&seed);
        fetch_reference(&clone).expect("fetch");
        assert!(!changed_cards(&clone).contains_key("codeine"));
        assert!(changes(&clone).cards.iter().all(|c| c.slug != "codeine"), "{:?}", changes(&clone).cards);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_remote_reads_as_owner_slash_repo() {
        assert_eq!(short_repo("git@github.com:kbyjoel/forkstify-catalog.git"), "kbyjoel/forkstify-catalog");
        assert_eq!(short_repo("https://github.com/aropixel/forkstify-catalog"), "aropixel/forkstify-catalog");
    }
}

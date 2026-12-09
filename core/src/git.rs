//! Git, embedded (0046): the whole core goes through here, with `git2`
//! (libgit2, OpenSSL and libssh2 built into the binary) — nothing is
//! needed on the machine. What forkstify asks of git is small: commit a
//! folder or a few files, fetch, push, merge with a hand on the conflicts,
//! read a file or a folder at a revision, compare two states of `cards/`.
//!
//! The network waits five seconds for a connection: a sync at start must
//! not hang the screen when the machine is offline. Authentication, in
//! order (0046, 5): SSH through the agent, else a key of `~/.ssh` without a
//! passphrase; HTTPS through git's credential helper, else the token typed
//! in the assistant, else `gh`'s.
use git2::{
    AutotagOption, CertificateCheckStatus, Commit, Config, ConfigLevel, Cred, CredentialType, Direction, FetchOptions, Index, IndexAddOption,
    IndexEntry, IndexTime, ObjectType, Oid, PushOptions, RemoteCallbacks, Repository, RepositoryInitOptions, Signature, StatusOptions,
};
use std::cell::RefCell;
use std::path::{Path, PathBuf};

type Result<T> = std::result::Result<T, String>;

fn e(err: git2::Error) -> String {
    err.message().to_string()
}

fn init() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| unsafe {
        let _ = git2::opts::set_server_connect_timeout_in_milliseconds(5_000);
        let _ = git2::opts::set_server_timeout_in_milliseconds(30_000);
    });
}

pub fn open(dir: &Path) -> Result<Repository> {
    Repository::open(dir).map_err(|err| format!("{} is not a git catalog ({})", dir.display(), err.message()))
}

/// A repository, empty, its branch `main` — the tests' and a seed's.
pub fn init_repo(dir: &Path, bare: bool) -> Result<()> {
    let mut opts = RepositoryInitOptions::new();
    opts.bare(bare).initial_head("main");
    Repository::init_opts(dir, &opts).map(|_| ()).map_err(e)
}

// --- who signs ---

/// The repository's identity, else the machine's, else a neutral one: a
/// commit never fails for want of a name.
fn signature(repo: &Repository) -> Signature<'static> {
    repo.signature()
        .or_else(|_| Signature::now("forkstify", "forkstify@localhost"))
        .expect("a signature")
}

/// The identity this computer signs with, outside any repository.
pub fn global_identity() -> (Option<String>, Option<String>) {
    let Ok(config) = Config::open_default() else { return (None, None) };
    let get = |key: &str| config.get_string(key).ok().filter(|v| !v.trim().is_empty());
    (get("user.name"), get("user.email"))
}

pub fn config_get(dir: &Path, key: &str) -> Option<String> {
    open(dir).ok()?.config().ok()?.get_string(key).ok()
}

/// The clone's own configuration only, not the machine's.
pub fn config_get_local(dir: &Path, key: &str) -> Option<String> {
    open(dir).ok()?.config().ok()?.open_level(ConfigLevel::Local).ok()?.get_string(key).ok()
}

/// In the clone's own configuration, never versioned, never global.
pub fn config_set(dir: &Path, key: &str, value: &str) -> Result<()> {
    let repo = open(dir)?;
    let mut config = repo.config().and_then(|c| c.open_level(ConfigLevel::Local)).map_err(e)?;
    config.set_str(key, value).map_err(e)
}

// --- remotes ---

pub fn remote_url(dir: &Path, name: &str) -> Option<String> {
    let repo = open(dir).ok()?;
    let remote = repo.find_remote(name).ok()?;
    remote.url().map(str::to_string).filter(|u| !u.is_empty())
}

/// Add the remote, or point it elsewhere.
pub fn set_remote(dir: &Path, name: &str, url: &str) -> Result<()> {
    let repo = open(dir)?;
    if repo.find_remote(name).is_ok() {
        repo.remote_set_url(name, url).map_err(e)
    } else {
        repo.remote(name, url).map(|_| ()).map_err(e)
    }
}

pub fn rename_remote(dir: &Path, from: &str, to: &str) -> Result<()> {
    open(dir)?.remote_rename(from, to).map(|_| ()).map_err(e)
}

/// The branch HEAD names, born or not.
pub fn branch(repo: &Repository) -> Result<String> {
    let head = repo.find_reference("HEAD").map_err(e)?;
    let target = head.symbolic_target().map(str::to_string).or_else(|| repo.head().ok().and_then(|h| h.name().map(str::to_string)));
    target
        .and_then(|t| t.strip_prefix("refs/heads/").map(str::to_string))
        .ok_or_else(|| "HEAD is not on a branch".to_string())
}

/// Where the branch pushes and pulls: its remote, and the branch there.
pub fn upstream(dir: &Path) -> Result<(String, String)> {
    let repo = open(dir)?;
    let branch = branch(&repo)?;
    let config = repo.config().map_err(e)?;
    let remote = config.get_string(&format!("branch.{branch}.remote")).unwrap_or_else(|_| "origin".to_string());
    let merge = config.get_string(&format!("branch.{branch}.merge")).unwrap_or_else(|_| format!("refs/heads/{branch}"));
    Ok((remote, merge.trim_start_matches("refs/heads/").to_string()))
}

pub fn set_upstream(dir: &Path, remote: &str) -> Result<()> {
    let repo = open(dir)?;
    let branch = branch(&repo)?;
    config_set(dir, &format!("branch.{branch}.remote"), remote)?;
    config_set(dir, &format!("branch.{branch}.merge"), &format!("refs/heads/{branch}"))
}

// --- the network ---

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_default())
}

/// The token typed in the assistant for an HTTPS remote (0046, 5): a file
/// of the profile's state, 0600, as `service.toml` is.
fn token_file() -> PathBuf {
    crate::config::state_dir().join("git-token")
}

pub fn save_token(token: &str) -> Result<()> {
    let path = token_file();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(&path, format!("{}\n", token.trim())).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn saved_token() -> Option<String> {
    std::fs::read_to_string(token_file()).ok().map(|t| t.trim().to_string()).filter(|t| !t.is_empty())
}

fn gh_token() -> Option<String> {
    let out = crate::fork::gh_command().args(["auth", "token"]).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string()).filter(|t| !t.is_empty())
}

/// Every way to sign in is tried once, in order; then the answer is no.
fn callbacks<'a>() -> RemoteCallbacks<'a> {
    let mut callbacks = RemoteCallbacks::new();
    let mut tried: Vec<String> = Vec::new();
    callbacks.credentials(move |url, user, allowed| {
        let mut first = |what: &str| {
            let fresh = !tried.iter().any(|t| t == what);
            if fresh {
                tried.push(what.to_string());
            }
            fresh
        };
        if allowed.contains(CredentialType::USERNAME) {
            return Cred::username(user.unwrap_or("git"));
        }
        if allowed.contains(CredentialType::SSH_KEY) {
            let user = user.unwrap_or("git");
            if first("agent") {
                if let Ok(cred) = Cred::ssh_key_from_agent(user) {
                    return Ok(cred);
                }
            }
            for key in ["id_ed25519", "id_ecdsa", "id_rsa"] {
                let private = home().join(".ssh").join(key);
                if private.is_file() && first(key) {
                    let public = private.with_extension("pub");
                    if let Ok(cred) = Cred::ssh_key(user, public.is_file().then_some(public.as_path()), &private, None) {
                        return Ok(cred);
                    }
                }
            }
            return Err(git2::Error::from_str("no SSH key this computer can use — an SSH agent, or a key without a passphrase in ~/.ssh"));
        }
        if allowed.contains(CredentialType::USER_PASS_PLAINTEXT) {
            if first("helper") {
                if let Ok(cred) = Config::open_default().and_then(|config| Cred::credential_helper(&config, url, user)) {
                    return Ok(cred);
                }
            }
            if first("token") {
                if let Some(token) = saved_token() {
                    return Cred::userpass_plaintext(user.unwrap_or("x-access-token"), &token);
                }
            }
            if url.contains("github.com") && first("gh") {
                if let Some(token) = gh_token() {
                    return Cred::userpass_plaintext("x-access-token", &token);
                }
            }
            return Err(git2::Error::from_str("the repository asks for a sign-in — a token, or gh signed in"));
        }
        if allowed.contains(CredentialType::DEFAULT) && first("default") {
            return Cred::default();
        }
        Err(git2::Error::from_str("no way to sign in"))
    });
    // libgit2 checks the host against ~/.ssh/known_hosts and the
    // certificate against the system's authorities; an unknown host is
    // refused, as `ssh -o BatchMode=yes` did
    callbacks.certificate_check(|_, _| Ok(CertificateCheckStatus::CertificatePassthrough));
    callbacks
}

fn fetch_options<'a>() -> FetchOptions<'a> {
    let mut opts = FetchOptions::new();
    opts.remote_callbacks(callbacks());
    opts.download_tags(AutotagOption::None);
    opts
}

/// Fetch a remote, with the refspecs it is configured with.
pub fn fetch(dir: &Path, remote: &str) -> Result<()> {
    init();
    let repo = open(dir)?;
    let mut found = repo.find_remote(remote).map_err(|_| format!("no remote {remote}"))?;
    found.fetch(&[] as &[&str], Some(&mut fetch_options()), None).map_err(e)
}

/// Push these refspecs; a reference the remote refuses is an error.
pub fn push(dir: &Path, remote: &str, refspecs: &[String]) -> Result<()> {
    init();
    let repo = open(dir)?;
    let mut found = repo.find_remote(remote).map_err(|_| format!("no remote {remote}"))?;
    let refused = RefCell::new(None::<String>);
    {
        let mut callbacks = callbacks();
        callbacks.push_update_reference(|name, status| {
            if let Some(status) = status {
                *refused.borrow_mut() = Some(format!("{} refused: {status}", name.trim_start_matches("refs/heads/")));
            }
            Ok(())
        });
        let mut opts = PushOptions::new();
        opts.remote_callbacks(callbacks);
        found.push(refspecs, Some(&mut opts)).map_err(e)?;
    }
    match refused.into_inner() {
        Some(why) => Err(why),
        None => Ok(()),
    }
}

/// Clone, with the same ways to sign in.
pub fn clone(url: &str, into: &Path) -> Result<()> {
    init();
    let mut builder = git2::build::RepoBuilder::new();
    builder.fetch_options(fetch_options());
    let repo = builder.clone(url, into).map_err(e)?;
    // an empty repository: its first commit goes on `main`
    if repo.head().is_err() {
        repo.set_head("refs/heads/main").map_err(e)?;
    }
    Ok(())
}

/// How many branches a repository has, read without cloning it: 0 for an
/// empty one. "check access".
pub fn branches_at(url: &str) -> Result<usize> {
    init();
    let mut remote = git2::Remote::create_detached(url).map_err(e)?;
    let connection = remote.connect_auth(Direction::Fetch, Some(callbacks()), None).map_err(e)?;
    let heads = connection.list().map_err(e)?;
    Ok(heads.iter().filter(|h| h.name().starts_with("refs/heads/")).count())
}

// --- committing ---

fn under(path: &[u8], spec: &str) -> bool {
    spec.is_empty() || path == spec.as_bytes() || (path.starts_with(spec.as_bytes()) && path.get(spec.len()) == Some(&b'/'))
}

fn stage(entry: &IndexEntry) -> u16 {
    (entry.flags >> 12) & 0x3
}

fn head_commit(repo: &Repository) -> Option<Commit<'_>> {
    repo.head().ok()?.peel_to_commit().ok()
}

/// A commit message: the subject, an optional body, the trailer (0017).
pub fn message(subject: &str, body: Option<&str>, trailer: &str) -> String {
    match body {
        Some(body) if !body.trim().is_empty() => format!("{subject}\n\n{}\n\n{trailer}\n", body.trim_end()),
        _ => format!("{subject}\n\n{trailer}\n"),
    }
}

/// Is anything changed under `spec` — modified, new, removed — and not
/// committed yet?
pub fn dirty(dir: &Path, spec: &str) -> bool {
    let Ok(repo) = open(dir) else { return false };
    let mut opts = StatusOptions::new();
    opts.pathspec(spec).include_untracked(true).recurse_untracked_dirs(true).include_ignored(false);
    repo.statuses(Some(&mut opts)).map(|s| !s.is_empty()).unwrap_or(false)
}

/// Commit what changed under these paths — files or folders, relative to
/// the catalog — and nothing else: what is staged elsewhere stays staged.
/// An empty list is everything. `Ok(false)` when there was nothing.
pub fn commit_paths(dir: &Path, paths: &[String], message: &str) -> Result<bool> {
    let repo = open(dir)?;
    let specs: Vec<String> = if paths.is_empty() { vec!["*".to_string()] } else { paths.to_vec() };
    let mut index = repo.index().map_err(e)?;
    index.add_all(specs.iter(), IndexAddOption::DEFAULT, None).map_err(e)?;
    index.update_all(specs.iter(), None).map_err(e)?;
    index.write().map_err(e)?;
    let head = head_commit(&repo);
    let mut next = Index::new().map_err(e)?;
    if let Some(head) = &head {
        next.read_tree(&head.tree().map_err(e)?).map_err(e)?;
    }
    let mine = |path: &[u8]| paths.is_empty() || paths.iter().any(|p| under(path, p));
    let stale: Vec<Vec<u8>> = next.iter().filter(|entry| mine(&entry.path)).map(|entry| entry.path).collect();
    for path in stale {
        next.remove_path(&bytes_path(&path)).map_err(e)?;
    }
    for entry in index.iter().filter(|entry| stage(entry) == 0 && mine(&entry.path)) {
        next.add(&entry).map_err(e)?;
    }
    let tree_id = next.write_tree_to(&repo).map_err(e)?;
    let unchanged = match &head {
        Some(head) => head.tree_id() == tree_id,
        None => next.is_empty(),
    };
    if unchanged {
        return Ok(false);
    }
    let tree = repo.find_tree(tree_id).map_err(e)?;
    let signature = signature(&repo);
    let parents: Vec<&Commit> = head.iter().collect();
    repo.commit(Some("HEAD"), &signature, &signature, message, &tree, &parents).map_err(e)?;
    Ok(true)
}

fn bytes_path(path: &[u8]) -> PathBuf {
    PathBuf::from(String::from_utf8_lossy(path).to_string())
}

// --- reading ---

pub fn rev(dir: &Path, name: &str) -> Option<String> {
    let repo = open(dir).ok()?;
    let found = repo.revparse_single(name).ok()?.peel_to_commit().ok()?;
    Some(found.id().to_string())
}

pub fn merge_base(dir: &Path, one: &str, two: &str) -> Option<String> {
    let repo = open(dir).ok()?;
    let one = repo.revparse_single(one).ok()?.peel_to_commit().ok()?.id();
    let two = repo.revparse_single(two).ok()?.peel_to_commit().ok()?.id();
    repo.merge_base(one, two).ok().map(|oid| oid.to_string())
}

/// Commits on `local` not on `other`, and the reverse.
pub fn ahead_behind(dir: &Path, local: &str, other: &str) -> Option<(usize, usize)> {
    let repo = open(dir).ok()?;
    let local = repo.revparse_single(local).ok()?.peel_to_commit().ok()?.id();
    let other = repo.revparse_single(other).ok()?.peel_to_commit().ok()?.id();
    repo.graph_ahead_behind(local, other).ok()
}

/// A file as it is at a revision.
pub fn show(dir: &Path, rev: &str, path: &str) -> Option<String> {
    let repo = open(dir).ok()?;
    let tree = repo.revparse_single(rev).ok()?.peel_to_tree().ok()?;
    let entry = tree.get_path(Path::new(path)).ok()?;
    let blob = repo.find_blob(entry.id()).ok()?;
    Some(String::from_utf8_lossy(blob.content()).to_string())
}

/// The files of a folder at a revision, as `folder/name`.
pub fn list(dir: &Path, rev: &str, folder: &str) -> Vec<String> {
    let Ok(repo) = open(dir) else { return Vec::new() };
    let Some(tree) = repo.revparse_single(rev).ok().and_then(|o| o.peel_to_tree().ok()) else { return Vec::new() };
    let Ok(entry) = tree.get_path(Path::new(folder)) else { return Vec::new() };
    let Ok(sub) = repo.find_tree(entry.id()) else { return Vec::new() };
    sub.iter()
        .filter(|e| e.kind() == Some(ObjectType::Blob))
        .filter_map(|e| e.name().map(|name| format!("{folder}/{name}")))
        .collect()
}

/// The files under `folder` that differ from `from` to `to` — a revision,
/// or the working tree with `None` — each with its kind: `A`dded,
/// `D`eleted, `M`odified.
pub fn changes(dir: &Path, from: &str, to: Option<&str>, folder: &str) -> Result<Vec<(char, String)>> {
    let repo = open(dir)?;
    let diff = diff(&repo, from, to, folder, 3)?;
    Ok(diff
        .deltas()
        .filter_map(|delta| {
            let kind = match delta.status() {
                git2::Delta::Added | git2::Delta::Untracked => 'A',
                git2::Delta::Deleted => 'D',
                _ => 'M',
            };
            let path = delta.new_file().path().or_else(|| delta.old_file().path())?;
            Some((kind, path.to_string_lossy().to_string()))
        })
        .collect())
}

fn diff<'r>(repo: &'r Repository, from: &str, to: Option<&str>, spec: &str, context: u32) -> Result<git2::Diff<'r>> {
    let tree = |rev: &str| repo.revparse_single(rev).and_then(|o| o.peel_to_tree()).map_err(|_| format!("no revision {rev}"));
    let old = tree(from)?;
    let mut opts = git2::DiffOptions::new();
    opts.pathspec(spec).context_lines(context);
    match to {
        Some(to) => repo.diff_tree_to_tree(Some(&old), Some(&tree(to)?), Some(&mut opts)),
        None => repo.diff_tree_to_workdir_with_index(Some(&old), Some(&mut opts)),
    }
    .map_err(e)
}

/// One file's lines added and removed, and its diff with no context.
pub fn file_diff(dir: &Path, from: &str, to: Option<&str>, path: &str) -> (usize, usize, String) {
    let Ok(repo) = open(dir) else { return (0, 0, String::new()) };
    let Ok(diff) = diff(&repo, from, to, path, 0) else { return (0, 0, String::new()) };
    let Ok(Some(mut patch)) = git2::Patch::from_diff(&diff, 0) else { return (0, 0, String::new()) };
    let (_, added, removed) = patch.line_stats().unwrap_or((0, 0, 0));
    let text = patch.to_buf().ok().and_then(|b| b.as_str().map(str::to_string)).unwrap_or_default();
    (added, removed, text)
}

// --- merging ---

pub enum Merged {
    UpToDate,
    FastForward,
    Merged,
}

/// One path the merge could not settle alone: its three versions.
pub struct Conflict {
    pub path: String,
    pub ancestor: Option<Vec<u8>>,
    pub ours: Option<Vec<u8>>,
    pub theirs: Option<Vec<u8>>,
}

/// What to put in place of a conflict.
pub enum Settle {
    /// This content, as a file.
    Content(Vec<u8>),
    /// Our side, as it is (or its removal).
    Ours,
    /// Their side, as it is (or its removal).
    Theirs,
}

fn entry(path: &[u8], id: Oid, mode: u32) -> IndexEntry {
    IndexEntry {
        ctime: IndexTime::new(0, 0),
        mtime: IndexTime::new(0, 0),
        dev: 0,
        ino: 0,
        mode,
        uid: 0,
        gid: 0,
        file_size: 0,
        id,
        flags: path.len().min(0xfff) as u16,
        flags_extended: 0,
        path: path.to_vec(),
    }
}

/// A merge in memory, held while the caller settles it.
pub struct Merging<'r> {
    repo: &'r Repository,
    index: Index,
    ours: Commit<'r>,
}

impl Merging<'_> {
    pub fn conflicts(&self) -> Result<Vec<Conflict>> {
        let blob = |entry: &Option<IndexEntry>| -> Option<Vec<u8>> {
            entry.as_ref().and_then(|entry| self.repo.find_blob(entry.id).ok()).map(|b| b.content().to_vec())
        };
        let mut found = Vec::new();
        for conflict in self.index.conflicts().map_err(e)? {
            let conflict = conflict.map_err(e)?;
            let path = [&conflict.our, &conflict.their, &conflict.ancestor]
                .iter()
                .find_map(|side| side.as_ref().map(|entry| String::from_utf8_lossy(&entry.path).to_string()))
                .unwrap_or_default();
            found.push(Conflict { path, ancestor: blob(&conflict.ancestor), ours: blob(&conflict.our), theirs: blob(&conflict.their) });
        }
        Ok(found)
    }

    pub fn settle(&mut self, path: &str, how: Settle) -> Result<()> {
        let sides = self.index.conflicts().map_err(e)?.filter_map(|c| c.ok()).find(|c| {
            [&c.our, &c.their, &c.ancestor].iter().any(|side| side.as_ref().is_some_and(|entry| entry.path == path.as_bytes()))
        });
        let Some(sides) = sides else { return Ok(()) };
        self.index.conflict_remove(Path::new(path)).map_err(e)?;
        let chosen = match how {
            Settle::Ours => sides.our,
            Settle::Theirs => sides.their,
            Settle::Content(bytes) => {
                let id = self.repo.blob(&bytes).map_err(e)?;
                let mode = sides.our.as_ref().or(sides.their.as_ref()).map(|e| e.mode).unwrap_or(0o100644);
                Some(entry(path.as_bytes(), id, mode))
            }
        };
        if let Some(mut chosen) = chosen {
            chosen.flags &= !0x3000;
            self.index.add(&chosen).map_err(e)?;
        }
        Ok(())
    }

    /// Everything under `folder` exactly as our side had it, whatever
    /// their side did to it.
    pub fn keep_ours(&mut self, folder: &str) -> Result<()> {
        let paths: Vec<Vec<u8>> = self.index.iter().filter(|entry| under(&entry.path, folder)).map(|entry| entry.path).collect();
        for path in &paths {
            let path = bytes_path(path);
            let _ = self.index.conflict_remove(&path);
            let _ = self.index.remove_path(&path);
        }
        let tree = self.ours.tree().map_err(e)?;
        let Ok(found) = tree.get_path(Path::new(folder)) else { return Ok(()) };
        let sub = self.repo.find_tree(found.id()).map_err(e)?;
        let mut kept = Vec::new();
        sub.walk(git2::TreeWalkMode::PreOrder, |root, item| {
            if item.kind() == Some(ObjectType::Blob) {
                let path = format!("{folder}/{root}{}", item.name().unwrap_or(""));
                kept.push(entry(path.as_bytes(), item.id(), item.filemode() as u32));
            }
            git2::TreeWalkResult::Ok
        })
        .map_err(e)?;
        for item in kept {
            self.index.add(&item).map_err(e)?;
        }
        Ok(())
    }
}

/// Bring `theirs` (a revision) into HEAD. Up to date when it is already
/// in; a fast-forward when HEAD has not moved and `no_ff` is off;
/// otherwise a merge in memory that `settle` must leave without conflict,
/// committed, then put on disk. Nothing is left half-way: a merge that
/// cannot settle, or a working tree in the way, leaves the catalog as it
/// was.
pub fn merge(dir: &Path, theirs: &str, message: &str, no_ff: bool, settle: impl FnOnce(&mut Merging) -> Result<()>) -> Result<Merged> {
    let repo = open(dir)?;
    let theirs = repo.revparse_single(theirs).and_then(|o| o.peel_to_commit()).map_err(|_| format!("no revision {theirs}"))?;
    let ours = head_commit(&repo).ok_or("the catalog has no commit yet")?;
    if ours.id() == theirs.id() || repo.graph_descendant_of(ours.id(), theirs.id()).map_err(e)? {
        return Ok(Merged::UpToDate);
    }
    if !no_ff && repo.graph_descendant_of(theirs.id(), ours.id()).map_err(e)? {
        move_head(&repo, &theirs)?;
        return Ok(Merged::FastForward);
    }
    let index = repo.merge_commits(&ours, &theirs, None).map_err(e)?;
    let mut merging = Merging { repo: &repo, index, ours: ours.clone() };
    settle(&mut merging)?;
    let mut index = merging.index;
    if index.has_conflicts() {
        return Err("the merge left conflicts".to_string());
    }
    let tree = repo.find_tree(index.write_tree_to(&repo).map_err(e)?).map_err(e)?;
    let signature = signature(&repo);
    let id = repo.commit(None, &signature, &signature, message, &tree, &[&ours, &theirs]).map_err(e)?;
    move_head(&repo, &repo.find_commit(id).map_err(e)?)?;
    Ok(Merged::Merged)
}

/// The working tree and the branch, moved to `commit` — refused, with
/// nothing changed, when a file changed by hand is in the way.
fn move_head(repo: &Repository, commit: &Commit) -> Result<()> {
    let mut checkout = git2::build::CheckoutBuilder::new();
    checkout.safe();
    repo.checkout_tree(commit.as_object(), Some(&mut checkout)).map_err(|err| format!("the catalog has changes in the way ({})", err.message()))?;
    let name = format!("refs/heads/{}", branch(repo)?);
    repo.reference(&name, commit.id(), true, "forkstify: merge").map_err(e)?;
    Ok(())
}

/// A merge stopped by the command line, in a clone from before 0046:
/// committed once nothing is left unmerged.
pub fn finish_stopped_merge(dir: &Path, message: &str) -> Result<()> {
    let repo = open(dir)?;
    let mut index = repo.index().map_err(e)?;
    if index.has_conflicts() {
        let count = index.conflicts().map(|c| c.count()).unwrap_or(0);
        return Err(format!("{count} card(s) still unmerged — settle them, then :catalog"));
    }
    let merge_head = std::fs::read_to_string(dir.join(".git/MERGE_HEAD")).map_err(|_| "no merge stopped".to_string())?;
    let theirs = repo.find_commit(Oid::from_str(merge_head.trim()).map_err(e)?).map_err(e)?;
    let ours = head_commit(&repo).ok_or("no HEAD")?;
    let tree = repo.find_tree(index.write_tree_to(&repo).map_err(e)?).map_err(e)?;
    let signature = signature(&repo);
    repo.commit(Some("HEAD"), &signature, &signature, message, &tree, &[&ours, &theirs]).map_err(e)?;
    repo.cleanup_state().map_err(e)
}

/// A commit made in memory: `base`'s tree with these folders taken from
/// `from` (or removed when `from` has none), on top of `base`, set as
/// `branch` — the proposal (0046, 6). `None` when it would change nothing.
pub fn commit_folders_on(dir: &Path, base: &str, from: &str, folders: &[&str], message: &str, branch: &str) -> Result<Option<String>> {
    let repo = open(dir)?;
    let base = repo.revparse_single(base).and_then(|o| o.peel_to_commit()).map_err(e)?;
    let from = repo.revparse_single(from).and_then(|o| o.peel_to_tree()).map_err(e)?;
    let base_tree = base.tree().map_err(e)?;
    let mut builder = repo.treebuilder(Some(&base_tree)).map_err(e)?;
    for folder in folders {
        match from.get_path(Path::new(folder)) {
            Ok(found) => builder.insert(folder, found.id(), found.filemode()).map(|_| ()).map_err(e)?,
            Err(_) => {
                if builder.get(folder).map_err(e)?.is_some() {
                    builder.remove(folder).map_err(e)?;
                }
            }
        }
    }
    let tree_id = builder.write().map_err(e)?;
    if tree_id == base_tree.id() {
        return Ok(None);
    }
    let tree = repo.find_tree(tree_id).map_err(e)?;
    let signature = signature(&repo);
    let id = repo.commit(None, &signature, &signature, message, &tree, &[&base]).map_err(e)?;
    repo.reference(&format!("refs/heads/{branch}"), id, true, "forkstify: proposal").map_err(e)?;
    Ok(Some(id.to_string()))
}

/// A commit made in memory: `base`'s tree with these files put in (their
/// text) or taken out (`None`), on top of `base`, set as `branch` — a
/// proposal of a selection (0056). Paths are `folder/file`, one level
/// deep, as the catalog's are. `None` when it would change nothing.
pub fn commit_files_on(dir: &Path, base: &str, files: &[(String, Option<String>)], message: &str, branch: &str) -> Result<Option<String>> {
    let repo = open(dir)?;
    let base = repo.revparse_single(base).and_then(|o| o.peel_to_commit()).map_err(e)?;
    let base_tree = base.tree().map_err(e)?;
    let mut folders: std::collections::BTreeMap<&str, Vec<(&str, &Option<String>)>> = Default::default();
    for (path, text) in files {
        let (folder, name) = path.split_once('/').ok_or_else(|| format!("{path}: not in a folder"))?;
        folders.entry(folder).or_default().push((name, text));
    }
    let mut root = repo.treebuilder(Some(&base_tree)).map_err(e)?;
    for (folder, entries) in folders {
        let existing = base_tree.get_name(folder).and_then(|t| t.to_object(&repo).ok()).and_then(|o| o.into_tree().ok());
        let mut sub = repo.treebuilder(existing.as_ref()).map_err(e)?;
        for (name, text) in entries {
            match text {
                Some(text) => {
                    let blob = repo.blob(text.as_bytes()).map_err(e)?;
                    sub.insert(name, blob, 0o100644).map_err(e)?;
                }
                None => {
                    if sub.get(name).map_err(e)?.is_some() {
                        sub.remove(name).map_err(e)?;
                    }
                }
            }
        }
        if sub.len() == 0 {
            if root.get(folder).map_err(e)?.is_some() {
                root.remove(folder).map_err(e)?;
            }
        } else {
            root.insert(folder, sub.write().map_err(e)?, 0o040000).map_err(e)?;
        }
    }
    let tree_id = root.write().map_err(e)?;
    if tree_id == base_tree.id() {
        return Ok(None);
    }
    let tree = repo.find_tree(tree_id).map_err(e)?;
    let signature = signature(&repo);
    let id = repo.commit(None, &signature, &signature, message, &tree, &[&base]).map_err(e)?;
    repo.reference(&format!("refs/heads/{branch}"), id, true, "forkstify: proposal").map_err(e)?;
    Ok(Some(id.to_string()))
}

/// Files of a revision written into the working tree, as they are there.
pub fn checkout_files(dir: &Path, rev: &str, paths: &[String]) -> Result<()> {
    for path in paths {
        let text = show(dir, rev, path).ok_or_else(|| format!("{path} is not in {rev}"))?;
        let target = dir.join(path);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::write(&target, text).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A temp dir of the tests' own.
    pub fn scratch(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("forkstify-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    /// A working repository signed by "Test", seeded with these files and
    /// committed.
    pub fn seeded(dir: &Path, files: &[(&str, &str)]) {
        init_repo(dir, false).unwrap();
        config_set(dir, "user.name", "Test").unwrap();
        config_set(dir, "user.email", "test@example.net").unwrap();
        write(dir, files);
        assert!(commit_paths(dir, &[], "seed").unwrap());
    }

    pub fn write(dir: &Path, files: &[(&str, &str)]) {
        for (path, text) in files {
            let path = dir.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
    }

    pub fn signed_clone(url: &Path, into: &Path) {
        clone(&url.display().to_string(), into).unwrap();
        config_set(into, "user.name", "Test").unwrap();
        config_set(into, "user.email", "test@example.net").unwrap();
    }

    pub fn push_main(dir: &Path) {
        push(dir, "origin", &["refs/heads/main:refs/heads/main".to_string()]).unwrap();
    }

    #[test]
    fn a_folder_is_committed_alone() {
        let root = scratch("git-commit");
        let dir = root.join("repo");
        seeded(&dir, &[("cards/a.toml", "a\n"), ("learned/x.toml", "1\n")]);
        write(&dir, &[("cards/a.toml", "a2\n"), ("learned/x.toml", "2\n"), ("learned/y.toml", "3\n")]);
        assert!(dirty(&dir, "learned"));
        assert!(commit_paths(&dir, &["learned".to_string()], "learned").unwrap());
        assert!(!dirty(&dir, "learned"));
        assert!(dirty(&dir, "cards"), "the card stays uncommitted");
        assert_eq!(show(&dir, "HEAD", "learned/y.toml").as_deref(), Some("3\n"));
        assert_eq!(show(&dir, "HEAD", "cards/a.toml").as_deref(), Some("a\n"));
        assert!(!commit_paths(&dir, &["learned".to_string()], "nothing").unwrap());
        // a removal is committed too
        std::fs::remove_file(dir.join("learned/x.toml")).unwrap();
        assert!(commit_paths(&dir, &["learned".to_string()], "gone").unwrap());
        assert!(show(&dir, "HEAD", "learned/x.toml").is_none());
        assert_eq!(list(&dir, "HEAD", "learned"), vec!["learned/y.toml".to_string()]);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// 0056: a selection proposed carries only the chosen files, on top
    /// of the base, the rest of the fork left out.
    #[test]
    fn only_the_chosen_files_are_committed_on_the_base() {
        let root = scratch("git-files-on");
        let dir = root.join("repo");
        seeded(&dir, &[("cards/a.toml", "a\n"), ("cards/b.toml", "b\n"), ("learned/x.toml", "1\n")]);
        let base = rev(&dir, "HEAD").unwrap();
        write(&dir, &[("cards/a.toml", "a2\n"), ("cards/b.toml", "b2\n")]);
        commit_paths(&dir, &[], "mine").unwrap();
        let files = vec![
            ("cards/a.toml".to_string(), Some("a2\n".to_string())),
            ("discography/a.toml".to_string(), Some("d\n".to_string())),
        ];
        assert!(commit_files_on(&dir, &base, &files, "propose", "proposal").unwrap().is_some());
        assert_eq!(show(&dir, "proposal", "cards/a.toml").as_deref(), Some("a2\n"));
        assert_eq!(show(&dir, "proposal", "cards/b.toml").as_deref(), Some("b\n"), "b was not chosen");
        assert_eq!(show(&dir, "proposal", "discography/a.toml").as_deref(), Some("d\n"));
        assert_eq!(show(&dir, "proposal", "learned/x.toml").as_deref(), Some("1\n"));
        assert!(commit_files_on(&dir, &base, &[("cards/b.toml".to_string(), Some("b\n".to_string()))], "same", "proposal").unwrap().is_none());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_bare_repository_is_pushed_to_and_read() {
        let root = scratch("git-push");
        let bare = root.join("bare.git");
        init_repo(&bare, true).unwrap();
        assert_eq!(branches_at(&bare.display().to_string()).unwrap(), 0);
        let one = root.join("one");
        signed_clone(&bare, &one);
        write(&one, &[("a.txt", "a\n")]);
        commit_paths(&one, &[], "a").unwrap();
        push_main(&one);
        assert_eq!(branches_at(&bare.display().to_string()).unwrap(), 1);
        let two = root.join("two");
        signed_clone(&bare, &two);
        assert_eq!(std::fs::read_to_string(two.join("a.txt")).unwrap(), "a\n");
        // both move: the second push is refused until a merge
        write(&one, &[("b.txt", "b\n")]);
        commit_paths(&one, &[], "b").unwrap();
        push_main(&one);
        write(&two, &[("c.txt", "c\n")]);
        commit_paths(&two, &[], "c").unwrap();
        assert!(push(&two, "origin", &["refs/heads/main:refs/heads/main".to_string()]).is_err());
        fetch(&two, "origin").unwrap();
        assert!(matches!(merge(&two, "refs/remotes/origin/main", "merge", false, |_| Ok(())).unwrap(), Merged::Merged));
        assert!(two.join("b.txt").exists() && two.join("c.txt").exists());
        push_main(&two);
        fetch(&one, "origin").unwrap();
        assert!(matches!(merge(&one, "refs/remotes/origin/main", "merge", false, |_| Ok(())).unwrap(), Merged::FastForward));
        assert!(one.join("c.txt").exists());
        assert!(branches_at(&root.join("nowhere").display().to_string()).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }
}

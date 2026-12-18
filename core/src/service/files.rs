//! The catalog's files on the service (0040; 0045 §3–5). The state lives
//! in the profile's state directory: the feed's cursor, and for each file
//! its revision and the content last received — the common ancestor. A
//! file that differs from its ancestor is a change of this machine; no
//! queue is kept, and offline works by itself.
//!
//! A round brings in what the service has (at start and on `:sync`), then
//! sends what is mine. A learned file changed on both sides is merged
//! counter by counter (0017); a card or a mark file changed on both sides
//! keeps mine on disk and the service's aside, and neither is sent until
//! it is settled.
use super::client::{Client, Failed};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// Files per `POST /v1/changes` (0040).
const BATCH: usize = 100;
/// The service's limit on one file (0040).
const MAX_SIZE: usize = 256 * 1024;
/// The folders the service keeps (0040).
const FOLDERS: [&str; 4] = ["cards", "learned/artists", "learned/marks", "learned/patches"];

/// What a round needs to call: the service, or a fake one in the tests.
pub trait Api {
    fn json(&mut self, method: &str, path: &str, body: Option<&Value>) -> Result<Value, Failed>;
}

impl Api for Client {
    fn json(&mut self, method: &str, path: &str, body: Option<&Value>) -> Result<Value, Failed> {
        Client::json(self, method, path, body)
    }
}

/// Where a profile's service store keeps things.
pub struct Places {
    /// The catalog, as every interface reads it.
    pub catalog: PathBuf,
    /// The sync state: `state.json`, `base/` (the ancestors), `theirs/`
    /// (the service's side of a card changed on both sides).
    pub root: PathBuf,
    /// The reference's archive as it came, untouched.
    pub pristine: PathBuf,
}

impl Places {
    pub fn of(catalog: &Path) -> Places {
        Places {
            catalog: catalog.to_path_buf(),
            root: crate::config::state_dir().join("service"),
            pristine: crate::profile::data_dir().join("reference"),
        }
    }

    fn base(&self, path: &str) -> PathBuf {
        self.root.join("base").join(path)
    }

    fn theirs(&self, path: &str) -> PathBuf {
        self.root.join("theirs").join(path)
    }
}

#[derive(Serialize, Deserialize, Default, Debug)]
pub struct State {
    /// The feed's cursor, `GET /v1/changes?since=`.
    #[serde(default)]
    pub cursor: u64,
    /// Each file's revision on the service, as last received or sent.
    #[serde(default)]
    pub revisions: BTreeMap<String, u64>,
    #[serde(default)]
    pub discographies_cursor: u64,
    /// Each discography's revision in force, as last received.
    #[serde(default)]
    pub discographies: BTreeMap<String, u64>,
    /// The reference's commit the pristine copy comes from.
    #[serde(default)]
    pub reference: Option<String>,
}

impl State {
    pub fn load(root: &Path) -> State {
        std::fs::read_to_string(root.join("state.json"))
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, root: &Path) -> Result<(), String> {
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        write(&root.join("state.json"), Some(&text))
    }
}

pub fn read(path: &Path) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

/// Write a file whole, or remove it for `None`.
pub fn write(path: &Path, content: Option<&str>) -> Result<(), String> {
    match content {
        Some(text) => {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
            }
            let partial = path.with_extension("partial");
            std::fs::write(&partial, text).map_err(|e| format!("{}: {e}", path.display()))?;
            std::fs::rename(&partial, path).map_err(|e| format!("{}: {e}", path.display()))
        }
        None => match std::fs::remove_file(path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("{}: {e}", path.display())),
            _ => Ok(()),
        },
    }
}

pub fn valid_slug(slug: &str) -> bool {
    let bytes = slug.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= 200
        && (bytes[0].is_ascii_lowercase() || bytes[0].is_ascii_digit())
        && bytes.iter().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
}

/// A path the service keeps: `cards|learned/artists|learned/marks|learned/patches/<slug>.toml`.
pub fn syncable(path: &str) -> bool {
    FOLDERS.iter().any(|folder| {
        path.strip_prefix(folder)
            .and_then(|rest| rest.strip_prefix('/'))
            .and_then(|file| file.strip_suffix(".toml"))
            .is_some_and(valid_slug)
    })
}

fn is_card(path: &str) -> bool {
    path.starts_with("cards/")
}

/// The `.toml` files of a folder, as paths relative to `root`.
fn listed(root: &Path, folder: &str) -> Vec<String> {
    std::fs::read_dir(root.join(folder))
        .map(|entries| {
            entries
                .flatten()
                .filter_map(|e| e.file_name().to_str().map(|name| format!("{folder}/{name}")))
                .filter(|path| path.ends_with(".toml"))
                .collect()
        })
        .unwrap_or_default()
}

/// Has this machine changed the file since the service last had it? A
/// card the service never had is mine when it differs from the
/// reference's copy.
fn changed(places: &Places, path: &str) -> bool {
    match (read(&places.catalog.join(path)), read(&places.base(path))) {
        (None, None) => false,
        (None, Some(_)) => true,
        (Some(local), None) => !is_card(path) || read(&places.pristine.join(path)).as_deref() != Some(local.as_str()),
        (Some(local), Some(base)) => local != base,
    }
}

/// Write a file of the catalog as the service has it; a card removed goes
/// back to the reference's copy, if the reference has one.
fn write_local(places: &Places, path: &str, content: Option<&str>) -> Result<(), String> {
    let reference = if content.is_none() && is_card(path) { read(&places.pristine.join(path)) } else { None };
    write(&places.catalog.join(path), content.or(reference.as_deref()))
}

/// A card changed on both sides: the service's side, kept aside.
#[derive(Serialize, Deserialize)]
struct Aside {
    revision: u64,
    content: Option<String>,
}

/// The files changed on both sides, waiting to be settled.
pub fn conflicts(places: &Places) -> Vec<String> {
    let mut paths: Vec<String> = FOLDERS.iter().flat_map(|folder| listed(&places.root.join("theirs"), folder)).collect();
    paths.sort();
    paths
}

/// A file as the feed gives it.
#[derive(Deserialize, Debug, Clone)]
pub struct Remote {
    pub path: String,
    pub revision: u64,
    pub content: Option<String>,
    #[serde(default)]
    pub deleted: bool,
}

#[derive(Default, Debug)]
pub struct Report {
    /// Files of the catalog written from the service.
    pub received: usize,
    /// …of which cards: their vectors are made here (0045, 6).
    pub cards_received: usize,
    pub sent: usize,
    pub discographies: usize,
    pub discographies_sent: usize,
    /// Discographies held for the reference's review (0044).
    pub pending: usize,
    pub conflicts: usize,
    pub refused: Vec<String>,
}

impl Report {
    pub fn quiet(&self) -> bool {
        self.received + self.sent + self.discographies + self.discographies_sent + self.pending == 0 && self.refused.is_empty()
    }

    pub fn word(&self) -> String {
        let mut parts = Vec::new();
        if self.received > 0 {
            parts.push(format!("{} in", self.received));
        }
        if self.sent > 0 {
            parts.push(format!("{} out", self.sent));
        }
        if self.discographies > 0 {
            parts.push(format!("{} discograph{} in", self.discographies, if self.discographies > 1 { "ies" } else { "y" }));
        }
        if self.discographies_sent > 0 {
            parts.push(format!("{} discograph{} shared", self.discographies_sent, if self.discographies_sent > 1 { "ies" } else { "y" }));
        }
        if self.pending > 0 {
            parts.push(format!("{} held for review", self.pending));
        }
        if !self.refused.is_empty() {
            parts.push(format!("{} refused", self.refused.len()));
        }
        if self.conflicts > 0 {
            parts.push(format!(
                "{} changed on another computer too — yours kept",
                if self.conflicts > 1 { format!("{} cards", self.conflicts) } else { "a card".to_string() }
            ));
        }
        if parts.is_empty() {
            "up to date".to_string()
        } else {
            parts.join(", ")
        }
    }
}

enum Taken {
    Nothing,
    Written,
    Merged,
    Conflict,
}

/// One file of the service's: written, merged, or kept aside.
fn take(places: &Places, state: &mut State, remote: &Remote) -> Result<Taken, String> {
    if !syncable(&remote.path) {
        return Ok(Taken::Nothing);
    }
    let path = remote.path.as_str();
    let theirs = if remote.deleted { None } else { remote.content.clone() };
    let local = read(&places.catalog.join(path));
    let settle = |state: &mut State| -> Result<(), String> {
        write(&places.base(path), theirs.as_deref())?;
        state.revisions.insert(path.to_string(), remote.revision);
        write(&places.theirs(path), None)
    };
    if local == theirs {
        settle(state)?;
        return Ok(Taken::Nothing);
    }
    // the ancestor itself — this machine's own write coming back through
    // the feed: nothing new, whatever was changed here since
    if read(&places.base(path)) == theirs && (theirs.is_some() || state.revisions.contains_key(path)) {
        state.revisions.insert(path.to_string(), remote.revision);
        return Ok(Taken::Nothing);
    }
    if !changed(places, path) {
        write_local(places, path, theirs.as_deref())?;
        settle(state)?;
        return Ok(Taken::Written);
    }
    if path.starts_with("learned/artists/") {
        let merged = match (&local, &theirs) {
            (Some(ours), Some(other)) => crate::learned::merge_artist(read(&places.base(path)).as_deref(), ours, other)
                .map_err(|why| format!("{path}: {why}"))?,
            (Some(ours), None) => ours.clone(),
            (None, Some(other)) => other.clone(),
            (None, None) => String::new(),
        };
        if !merged.is_empty() {
            write(&places.catalog.join(path), Some(&merged))?;
        }
        settle(state)?;
        return Ok(Taken::Merged);
    }
    if path.starts_with("learned/patches/") {
        // the newer version wins whole; taken off on one side, it is off
        // (0070)
        let merged = match (&local, &theirs) {
            (Some(ours), Some(other)) => Some(crate::patch::merge(ours, other)),
            _ => None,
        };
        write_local(places, path, merged.as_deref())?;
        settle(state)?;
        return Ok(Taken::Merged);
    }
    let aside = Aside { revision: remote.revision, content: theirs.clone() };
    write(&places.theirs(path), Some(&serde_json::to_string(&aside).map_err(|e| e.to_string())?))?;
    Ok(Taken::Conflict)
}

fn count(report: &mut Report, path: &str, taken: Taken) {
    if matches!(taken, Taken::Written | Taken::Merged) {
        report.received += 1;
        if is_card(path) {
            report.cards_received += 1;
        }
    }
}

fn unreadable(what: &str) -> impl Fn(serde_json::Error) -> String + '_ {
    move |e| format!("the service's {what} is unreadable ({e})")
}

/// What the service has that this machine has not seen.
fn pull(places: &Places, api: &mut dyn Api, state: &mut State, report: &mut Report) -> Result<(), String> {
    loop {
        let page = api.json("GET", &format!("/v1/changes?since={}", state.cursor), None)?;
        let files: Vec<Remote> = serde_json::from_value(page["files"].clone()).map_err(unreadable("feed"))?;
        for remote in &files {
            let taken = take(places, state, remote)?;
            count(report, &remote.path, taken);
        }
        state.cursor = page["cursor"].as_u64().unwrap_or(state.cursor);
        if !page["more"].as_bool().unwrap_or(false) {
            return Ok(());
        }
    }
}

/// The files changed here, not waiting on a conflict.
fn local_changes(places: &Places) -> Vec<String> {
    let mut paths = BTreeSet::new();
    for folder in FOLDERS {
        paths.extend(listed(&places.catalog, folder));
        paths.extend(listed(&places.root.join("base"), folder));
    }
    paths
        .into_iter()
        .filter(|path| syncable(path) && !places.theirs(path).exists() && changed(places, path))
        .collect()
}

/// Send what is mine. `true` when the service had moved some of it
/// meanwhile — merged or kept aside, it is worth another pass.
fn push(places: &Places, api: &mut dyn Api, state: &mut State, report: &mut Report) -> Result<bool, String> {
    let mut items = Vec::new();
    for path in local_changes(places) {
        let content = read(&places.catalog.join(&path));
        if content.as_ref().is_some_and(|c| c.len() > MAX_SIZE) {
            report.refused.push(format!("{path}: over 256 KB"));
            continue;
        }
        items.push((path, content));
    }
    let mut stale = false;
    for chunk in items.chunks(BATCH) {
        let files: Vec<Value> = chunk
            .iter()
            .map(|(path, content)| {
                let mut file = json!({
                    "path": path,
                    "base": state.revisions.get(path).copied().unwrap_or(0),
                    "content": content,
                });
                if let (true, Some(reference)) = (is_card(path), &state.reference) {
                    file["based_on"] = json!(reference);
                }
                file
            })
            .collect();
        let answer = api.json("POST", "/v1/changes", Some(&json!({ "files": files })))?;
        let results = answer["results"].as_array().cloned().unwrap_or_default();
        for (result, (path, content)) in results.iter().zip(chunk) {
            match result["status"].as_str() {
                Some("applied") => {
                    write(&places.base(path), content.as_deref())?;
                    if let Some(revision) = result["revision"].as_u64() {
                        state.revisions.insert(path.clone(), revision);
                    }
                    if content.is_none() {
                        write_local(places, path, None)?;
                    }
                    report.sent += 1;
                }
                Some("stale") => {
                    stale = true;
                    if result["current"].is_null() {
                        // the service has no such file any more: sent
                        // again as new
                        state.revisions.remove(path);
                        write(&places.base(path), None)?;
                    } else {
                        let remote: Remote = serde_json::from_value(result["current"].clone()).map_err(unreadable("answer"))?;
                        let taken = take(places, state, &remote)?;
                        count(report, path, taken);
                    }
                }
                _ => report.refused.push(format!("{path}: {}", result)),
            }
        }
    }
    Ok(stale)
}

#[derive(Deserialize)]
struct SharedDiscography {
    slug: String,
    revision: u64,
    content: String,
}

fn discography_base(places: &Places, slug: &str) -> PathBuf {
    places.root.join("base").join("discography").join(format!("{slug}.toml"))
}

/// The shared discographies in force (0041, 0044). One harvested here and
/// not yet in force stays as it is, and goes at the next push.
fn pull_discographies(places: &Places, api: &mut dyn Api, state: &mut State, report: &mut Report) -> Result<(), String> {
    loop {
        let page = api.json("GET", &format!("/v1/discographies?since={}", state.discographies_cursor), None)?;
        let shared: Vec<SharedDiscography> = serde_json::from_value(page["discographies"].clone()).map_err(unreadable("discographies"))?;
        for discography in shared {
            if !valid_slug(&discography.slug) {
                continue;
            }
            let path = crate::releases::path_of(&places.catalog, &discography.slug);
            let local = read(&path);
            let base = read(&discography_base(places, &discography.slug));
            if local.is_none() || local == base {
                if local.as_deref() != Some(discography.content.as_str()) {
                    write(&path, Some(&discography.content))?;
                    report.discographies += 1;
                }
            }
            write(&discography_base(places, &discography.slug), Some(&discography.content))?;
            state.discographies.insert(discography.slug, discography.revision);
        }
        state.discographies_cursor = page["cursor"].as_u64().unwrap_or(state.discographies_cursor);
        if !page["more"].as_bool().unwrap_or(false) {
            return Ok(());
        }
    }
}

/// The discographies harvested here, sent (0044): in force at once when
/// new or a pure addition, held for review otherwise.
fn push_discographies(places: &Places, api: &mut dyn Api, state: &mut State, report: &mut Report) -> Result<(), String> {
    let mut slugs: Vec<String> = listed(&places.catalog, "discography")
        .into_iter()
        .filter_map(|path| path.strip_prefix("discography/")?.strip_suffix(".toml").map(String::from))
        .filter(|slug| valid_slug(slug))
        .collect();
    slugs.sort();
    for slug in slugs {
        let Some(content) = read(&crate::releases::path_of(&places.catalog, &slug)) else { continue };
        let base_path = discography_base(places, &slug);
        if read(&base_path).as_deref() == Some(content.as_str()) {
            continue;
        }
        let body = json!({ "base": state.discographies.get(&slug).copied().unwrap_or(0), "content": content });
        match api.json("PUT", &format!("/v1/discographies/{slug}"), Some(&body)) {
            Ok(answer) => match answer["status"].as_str() {
                Some("applied") => {
                    write(&base_path, Some(&content))?;
                    if let Some(revision) = answer["revision"].as_u64() {
                        state.discographies.insert(slug.clone(), revision);
                    }
                    report.discographies_sent += 1;
                }
                Some("pending") => {
                    write(&base_path, Some(&content))?;
                    report.pending += 1;
                }
                Some("stale") => match serde_json::from_value::<SharedDiscography>(answer["current"].clone()) {
                    Ok(current) => {
                        write(&base_path, Some(&current.content))?;
                        state.discographies.insert(slug.clone(), current.revision);
                    }
                    Err(_) => {
                        state.discographies.remove(&slug);
                    }
                },
                _ => report.refused.push(format!("discography/{slug}: {answer}")),
            },
            // refused as it is: not sent again until it changes
            Err(Failed { status: 422, why }) => {
                write(&base_path, Some(&content))?;
                report.refused.push(format!("discography/{slug}: {why}"));
            }
            Err(failed) => return Err(failed.why),
        }
    }
    Ok(())
}

fn run(places: &Places, api: &mut dyn Api, state: &mut State, report: &mut Report, whole: bool) -> Result<(), String> {
    if whole {
        pull(places, api, state, report)?;
        pull_discographies(places, api, state, report)?;
    }
    for _ in 0..3 {
        if !push(places, api, state, report)? {
            break;
        }
    }
    push_discographies(places, api, state, report)
}

/// One round. `whole`: what the service has first, then what is mine;
/// otherwise only what is mine. The state is kept whatever happens: what
/// went, went.
pub fn round(places: &Places, api: &mut dyn Api, whole: bool) -> Result<Report, String> {
    let mut state = State::load(&places.root);
    let mut report = Report::default();
    let result = run(places, api, &mut state, &mut report, whole);
    state.save(&places.root)?;
    report.conflicts = conflicts(places).len();
    result.map(|()| report)
}

/// Only the discographies harvested here — sent as soon as the harvest
/// wrote them (0045, 4).
pub fn send_discographies(places: &Places, api: &mut dyn Api) -> Result<Report, String> {
    let mut state = State::load(&places.root);
    let mut report = Report::default();
    let result = push_discographies(places, api, &mut state, &mut report);
    state.save(&places.root)?;
    result.map(|()| report)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// The service, in memory, as `openapi.yaml` describes it.
    #[derive(Default)]
    pub struct Fake {
        counter: u64,
        files: BTreeMap<String, (u64, Option<String>)>,
        discographies: BTreeMap<String, (u64, String)>,
        pub calls: usize,
    }

    fn file_json(path: &str, revision: u64, content: &Option<String>) -> Value {
        json!({ "path": path, "revision": revision, "content": content, "based_on": null, "deleted": content.is_none() })
    }

    impl Api for Fake {
        fn json(&mut self, method: &str, path: &str, body: Option<&Value>) -> Result<Value, Failed> {
            self.calls += 1;
            let since = |prefix: &str| path.strip_prefix(prefix).and_then(|s| s.parse::<u64>().ok());
            if let (Some(since), "GET") = (since("/v1/changes?since="), method) {
                let mut files: Vec<(&String, &(u64, Option<String>))> = self.files.iter().filter(|(_, (r, _))| *r > since).collect();
                files.sort_by_key(|(_, (r, _))| *r);
                let cursor = files.last().map(|(_, (r, _))| *r).unwrap_or(since);
                let files: Vec<Value> = files.iter().map(|(p, (r, c))| file_json(p, *r, c)).collect();
                return Ok(json!({ "files": files, "cursor": cursor, "more": false }));
            }
            if let (Some(since), "GET") = (since("/v1/discographies?since="), method) {
                let list: Vec<Value> = self
                    .discographies
                    .iter()
                    .filter(|(_, (r, _))| *r > since)
                    .map(|(slug, (r, c))| json!({ "slug": slug, "revision": r, "content": c }))
                    .collect();
                let cursor = self.discographies.values().map(|(r, _)| *r).max().unwrap_or(0).max(since);
                return Ok(json!({ "discographies": list, "cursor": cursor, "more": false }));
            }
            if method == "POST" && path == "/v1/changes" {
                let mut results = Vec::new();
                for file in body.unwrap()["files"].as_array().unwrap() {
                    let path = file["path"].as_str().unwrap().to_string();
                    let content = file["content"].as_str().map(String::from);
                    let base = file["base"].as_u64().unwrap();
                    let current = self.files.get(&path).cloned();
                    let held = current.as_ref().map(|(r, _)| *r).unwrap_or(0);
                    if current.as_ref().is_some_and(|(_, c)| *c == content) {
                        results.push(json!({ "path": path, "status": "applied", "revision": held }));
                    } else if base != held {
                        let current = current.map(|(r, c)| file_json(&path, r, &c)).unwrap_or(Value::Null);
                        results.push(json!({ "path": path, "status": "stale", "current": current }));
                    } else {
                        self.counter += 1;
                        self.files.insert(path.clone(), (self.counter, content));
                        results.push(json!({ "path": path, "status": "applied", "revision": self.counter }));
                    }
                }
                return Ok(json!({ "results": results }));
            }
            if let (Some(slug), "PUT") = (path.strip_prefix("/v1/discographies/"), method) {
                let body = body.unwrap();
                let held = self.discographies.get(slug).map(|(r, _)| *r).unwrap_or(0);
                if body["base"].as_u64().unwrap() != held {
                    let (r, c) = self.discographies[slug].clone();
                    return Ok(json!({ "status": "stale", "current": { "slug": slug, "revision": r, "content": c } }));
                }
                self.counter += 1;
                self.discographies.insert(slug.to_string(), (self.counter, body["content"].as_str().unwrap().to_string()));
                return Ok(json!({ "status": "applied", "revision": self.counter }));
            }
            Err(Failed { status: 404, why: format!("{method} {path}") })
        }
    }

    /// One machine: its catalog, its state, the reference as it came.
    pub fn machine(name: &str) -> Places {
        let root = std::env::temp_dir().join(format!("forkstify-service-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let places = Places { catalog: root.join("catalog"), root: root.join("state"), pristine: root.join("reference") };
        write(&places.pristine.join("cards/slowdive.toml"), Some("format = 1\nname = \"Slowdive\"\n")).unwrap();
        write(&places.catalog.join("cards/slowdive.toml"), Some("format = 1\nname = \"Slowdive\"\n")).unwrap();
        places
    }

    fn put(places: &Places, path: &str, text: &str) {
        write(&places.catalog.join(path), Some(text)).unwrap();
    }

    fn get(places: &Places, path: &str) -> Option<String> {
        read(&places.catalog.join(path))
    }

    #[test]
    fn what_one_machine_writes_reaches_the_other() {
        let mut service = Fake::default();
        let (a, b) = (machine("a1"), machine("b1"));
        put(&a, "cards/ride.toml", "format = 1\nname = \"Ride\"\n");
        put(&a, "learned/artists/ride.toml", "weight = 1.4\n");
        let sent = round(&a, &mut service, true).unwrap();
        assert_eq!(sent.sent, 2, "the reference's card stays home: {sent:?}");
        let got = round(&b, &mut service, true).unwrap();
        assert_eq!((got.received, got.cards_received, got.sent), (2, 1, 0));
        assert_eq!(get(&b, "cards/ride.toml").as_deref(), Some("format = 1\nname = \"Ride\"\n"));
        let calls = service.calls;
        assert!(round(&b, &mut service, false).unwrap().quiet());
        assert_eq!(service.calls, calls, "nothing changed, nothing called");
        // removed there, removed here; a reference card goes back to the
        // reference's copy
        std::fs::remove_file(a.catalog.join("cards/ride.toml")).unwrap();
        put(&a, "cards/slowdive.toml", "format = 1\nname = \"Slowdive\"\ntags = [\"shoegaze\"]\n");
        assert_eq!(round(&a, &mut service, false).unwrap().sent, 2);
        round(&b, &mut service, true).unwrap();
        assert!(get(&b, "cards/ride.toml").is_none());
        assert!(get(&b, "cards/slowdive.toml").unwrap().contains("shoegaze"));
        std::fs::remove_file(a.catalog.join("cards/slowdive.toml")).unwrap();
        round(&a, &mut service, false).unwrap();
        assert_eq!(get(&a, "cards/slowdive.toml").as_deref(), Some("format = 1\nname = \"Slowdive\"\n"), "back to the reference's");
        round(&b, &mut service, true).unwrap();
        assert_eq!(get(&b, "cards/slowdive.toml").as_deref(), Some("format = 1\nname = \"Slowdive\"\n"));
        assert!(round(&b, &mut service, false).unwrap().quiet(), "the reference's copy is not mine");
    }

    #[test]
    fn the_learned_counters_merge_and_a_card_waits() {
        let mut service = Fake::default();
        let (a, b) = (machine("a2"), machine("b2"));
        put(&a, "learned/artists/ride.toml", "[tops.\"Vapour Trail\"]\nliked = true\n");
        put(&a, "cards/ride.toml", "format = 1\nname = \"Ride\"\n");
        round(&a, &mut service, true).unwrap();
        round(&b, &mut service, true).unwrap();
        // both learned, both edited the card, offline
        put(&a, "learned/artists/ride.toml", "[tops.\"Vapour Trail\"]\nliked = true\n\n[tops.\"Leave Them All Behind\"]\nliked = true\n");
        put(&b, "learned/artists/ride.toml", "[tops.\"Vapour Trail\"]\nliked = true\n\n[tops.\"Twisterella\"]\nliked = true\n");
        put(&a, "cards/ride.toml", "format = 1\nname = \"Ride\"\ntags = [\"shoegaze\"]\n");
        put(&b, "cards/ride.toml", "format = 1\nname = \"Ride\"\ntags = [\"britpop\"]\n");
        round(&a, &mut service, false).unwrap();
        let report = round(&b, &mut service, false).unwrap();
        assert_eq!(report.conflicts, 1, "{report:?}");
        assert!(report.word().contains("a card changed on another computer too"), "{}", report.word());
        let merged = get(&b, "learned/artists/ride.toml").unwrap();
        assert!(merged.contains("Leave Them All Behind") && merged.contains("Twisterella"), "{merged}");
        assert!(get(&b, "cards/ride.toml").unwrap().contains("britpop"), "mine kept");
        assert_eq!(conflicts(&b), vec!["cards/ride.toml".to_string()]);
        // the merge went up; the card did not
        round(&a, &mut service, true).unwrap();
        let there = get(&a, "learned/artists/ride.toml").unwrap();
        assert!(there.contains("Twisterella"), "{there}");
        assert!(get(&a, "cards/ride.toml").unwrap().contains("shoegaze"));
    }

    /// The feed gives back what this machine sent: an echo, not a change
    /// — even when the file moved here since (seen live, 2026-12-05).
    #[test]
    fn my_own_write_coming_back_is_no_conflict() {
        let mut service = Fake::default();
        let a = machine("a4");
        put(&a, "cards/ride.toml", "format = 1\nname = \"Ride\"\n");
        put(&a, "learned/artists/ride.toml", "weight = 1.4\n");
        round(&a, &mut service, false).unwrap();
        put(&a, "cards/ride.toml", "format = 1\nname = \"Ride\"\ntags = [\"shoegaze\"]\n");
        put(&a, "learned/artists/ride.toml", "weight = 1.6\n");
        let report = round(&a, &mut service, true).unwrap();
        assert_eq!((report.received, report.conflicts, report.sent), (0, 0, 2), "{report:?}");
        assert_eq!(get(&a, "learned/artists/ride.toml").as_deref(), Some("weight = 1.6\n"), "not merged with itself");
    }

    #[test]
    fn discographies_come_down_and_go_up() {
        let mut service = Fake::default();
        service.discographies.insert("slowdive".into(), (1, "format = 1\n".into()));
        service.counter = 1;
        let a = machine("a3");
        put(&a, "discography/ride.toml", "format = 1\nartists = []\n");
        let report = round(&a, &mut service, true).unwrap();
        assert_eq!((report.discographies, report.discographies_sent), (1, 1), "{report:?}");
        assert_eq!(get(&a, "discography/slowdive.toml").as_deref(), Some("format = 1\n"));
        assert!(service.discographies.contains_key("ride"));
        assert!(round(&a, &mut service, false).unwrap().quiet());
    }
}

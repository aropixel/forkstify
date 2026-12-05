//! The service store's client (0040, 0045): signing in, the rounds that
//! sync the catalog's files and the shared discographies, the reference
//! as an archive, a git profile moving to an account. What the
//! interfaces call goes through `store`; the terminal's `forkstify
//! service …` calls the rest.
pub mod auth;
pub mod client;
pub mod files;
pub mod reference;

use crate::store::Store;
use client::Client;
use files::Places;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn address() -> Result<String, String> {
    match crate::store::active() {
        Store::Service { address } => Ok(address),
        Store::Git => Err("this profile keeps its catalog with git".to_string()),
    }
}

/// The profile's catalog, as the configuration names it.
pub fn catalog_dir() -> PathBuf {
    match crate::config::Config::load().catalog.path.trim() {
        "" => crate::config::default_catalog_dir(),
        path => PathBuf::from(path),
    }
}

/// The cards received get their vectors here (0045, 6): only the ones
/// with none, or whose text moved, go through the model.
fn vectorize(dir: &Path) -> Result<usize, String> {
    let catalog = crate::catalog::Catalog::load(dir).map_err(|e| e.to_string())?;
    crate::embed::regenerate(dir, &catalog.cards)
}

/// A round, and what it says. `whole` at start and on `:sync`.
pub fn sync(dir: &Path, whole: bool) -> Result<String, String> {
    let mut client = Client::open(&address()?)?;
    let places = Places::of(dir);
    let mut said = Vec::new();
    if whole && !places.pristine.exists() {
        // a catalog that never had its reference (an interrupted sign-in)
        let sha = reference::latest_commit()?;
        reference::install(&places, &sha, None)?;
        said.push("the reference fetched".to_string());
    }
    let report = files::round(&places, &mut client, whole)?;
    if report.cards_received > 0 || !said.is_empty() {
        if let Err(why) = vectorize(dir) {
            said.push(format!("vectors not made ({why})"));
        }
    }
    said.insert(0, report.word());
    Ok(said.join(", "))
}

/// Every ten minutes: what is mine, sent. `None` when nothing moved.
pub fn save(dir: &Path) -> Result<Option<String>, String> {
    let mut client = Client::open(&address()?)?;
    let report = files::round(&Places::of(dir), &mut client, false)?;
    Ok((!report.quiet()).then(|| report.word()))
}

/// A harvest wrote discographies: they go now, not in ten minutes (0045,
/// 4). Quiet when it cannot — the next round sends them.
pub fn send_discographies(dir: &Path) {
    let Ok(address) = address() else { return };
    let Ok(mut client) = Client::open(&address) else { return };
    let _ = files::send_discographies(&Places::of(dir), &mut client);
}

/// `Cu`: the reference's archive, when it moved.
pub fn update(dir: &Path) -> Result<crate::fork::Update, String> {
    let places = Places::of(dir);
    match reference::update(&places)? {
        None => Ok(crate::fork::Update { cards: 0, conflicts: Vec::new(), word: "the reference has not moved".to_string() }),
        Some(cards) => {
            let vectors = match vectorize(dir) {
                Ok(_) => String::new(),
                Err(why) => format!(" — vectors not made ({why})"),
            };
            Ok(crate::fork::Update { cards, conflicts: Vec::new(), word: format!("{cards} card(s) from the reference{vectors}") })
        }
    }
}

/// Who the account is, from the service.
pub fn whoami(client: &mut Client) -> Result<serde_json::Value, String> {
    client.get("/v1/me").map_err(String::from)
}

/// A new account's state starts empty: nothing of another account's
/// revisions may be sent against this one.
fn reset_state(places: &Places) {
    let _ = std::fs::remove_dir_all(&places.root);
}

fn adopt(address: &str) -> Result<(), String> {
    crate::config::set_catalog_key("store", "service")?;
    crate::config::set_catalog_key("service", address)
}

/// `forkstify service sign-in <address>`: a profile with no catalog yet
/// starts one on the account — the reference's archive, then what the
/// account holds. A profile already on that service signs in again.
pub fn sign_in(address: &str, show: impl FnOnce(&str)) -> Result<String, String> {
    let address = client::normalize(address)?;
    match crate::store::active() {
        Store::Service { address: current } if current == address => {
            auth::sign_in(&address, show)?;
            let mut client = Client::open(&address)?;
            let me = whoami(&mut client)?;
            return Ok(format!("signed in again as {}", me["email"].as_str().unwrap_or("?")));
        }
        Store::Service { address: current } => {
            return Err(format!("this profile keeps its catalog on {current} — one account per profile (0040); another profile for another service"))
        }
        Store::Git => {}
    }
    let dir = catalog_dir();
    if dir.join(".git").exists() || dir.join("cards").exists() {
        return Err(format!(
            "this profile already has a catalog, kept with git — `forkstify service join {address}` moves it to the account"
        ));
    }
    auth::sign_in(&address, show)?;
    let mut client = Client::open(&address)?;
    let me = whoami(&mut client)?;
    let places = Places::of(&dir);
    reset_state(&places);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let sha = reference::latest_commit()?;
    reference::install(&places, &sha, None)?;
    adopt(&address)?;
    crate::config::set_catalog_path(&dir)?;
    let report = files::round(&places, &mut client, true)?;
    let vectors = vectorize(&dir).map(|_| String::new()).unwrap_or_else(|why| format!(" — vectors not made ({why})"));
    Ok(format!("signed in as {} — the catalog in {}: {}{vectors}", me["email"].as_str().unwrap_or("?"), dir.display(), report.word()))
}

/// `forkstify service join <address>`: a git profile moves to an account
/// (0045, 9). The cards git calls mine and the learned layer are sent; the
/// rest of the catalog becomes the reference's archive. `.git` stays,
/// unused.
pub fn join(address: &str, show: impl FnOnce(&str)) -> Result<String, String> {
    let address = client::normalize(address)?;
    if let Store::Service { address: current } = crate::store::active() {
        return Err(format!("this profile is on {current} already"));
    }
    let dir = catalog_dir();
    if !dir.join(".git").exists() {
        return Err(format!("no git catalog in {} — `forkstify service sign-in {address}` starts one", dir.display()));
    }
    // mine is what git says against the reference: it must be known
    crate::fork::reference_card(&dir, "-")?;
    let mine: BTreeSet<String> = crate::fork::changed_cards(&dir).into_keys().collect();
    auth::sign_in(&address, show)?;
    let mut client = Client::open(&address)?;
    let me = whoami(&mut client)?;
    let places = Places::of(&dir);
    reset_state(&places);
    let sha = reference::latest_commit()?;
    reference::install(&places, &sha, Some(&mine))?;
    adopt(&address)?;
    let report = files::round(&places, &mut client, true)?;
    let vectors = vectorize(&dir).map(|_| String::new()).unwrap_or_else(|why| format!(" — vectors not made ({why})"));
    Ok(format!(
        "{} joined {address} — {} card(s) of yours, the learned layer: {}{vectors}",
        me["email"].as_str().unwrap_or("?"),
        mine.len(),
        report.word()
    ))
}

/// What `:catalog` and `forkstify service status` say, with no call.
pub fn status_lines(dir: &Path) -> Vec<String> {
    let Ok(address) = address() else { return vec!["⇅ git".to_string()] };
    let places = Places::of(dir);
    let state = files::State::load(&places.root);
    let signed_in = client::credentials().is_some_and(|c| c.address == address);
    let conflicts = files::conflicts(&places);
    let mut lines = vec![format!(
        "⇅ {address} · {}",
        if signed_in { "signed in — the learned and my cards sent every ten minutes" } else { "not signed in — forkstify service sign-in" }
    )];
    lines.push(String::new());
    lines.push(format!("  files     {} on the service, as last synced", state.revisions.len()));
    lines.push(format!(
        "  reference {}",
        state.reference.as_deref().map(|sha| format!("{} — Cu updates from its archive", &sha[..sha.len().min(7)])).unwrap_or_else(|| "not fetched".into())
    ));
    lines.push(format!("  discographies {} shared", state.discographies.len()));
    if !conflicts.is_empty() {
        lines.push(String::new());
        lines.push(format!("  changed on another computer too, yours kept: {}", conflicts.join(", ")));
    }
    lines
}

/// `forkstify service sign-out`: this machine's tokens revoked on the
/// service, forgotten here. The catalog stays on disk.
pub fn sign_out() -> Result<String, String> {
    let address = address()?;
    let mut client = Client::open(&address)?;
    let me = whoami(&mut client)?;
    let this = me["devices"]
        .as_array()
        .and_then(|devices| devices.iter().find(|d| d["this"].as_bool() == Some(true)))
        .and_then(|d| d["id"].as_str().map(String::from));
    if let Some(id) = this {
        client.json("DELETE", &format!("/v1/me/devices/{id}"), None).map_err(String::from)?;
    }
    client::forget_credentials();
    Ok(format!("signed out of {address}"))
}

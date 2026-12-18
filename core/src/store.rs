//! Where the active profile keeps its catalog (0037, 0045): a git clone,
//! or an account on a forkstify service. The interfaces call this module
//! where they called `sync`; `sync` and `fork` stay git's, `service` is the
//! client of the other store.
use std::path::Path;

#[derive(Clone, Debug, PartialEq)]
pub enum Store {
    Git,
    Service { address: String },
}

/// The store of the active profile, read from its configuration — without
/// writing the commented default file the way `Config::load` does, since
/// every gesture asks.
pub fn active() -> Store {
    let text = std::fs::read_to_string(crate::profile::config_dir().join("config.toml")).unwrap_or_default();
    parse(&text)
}

fn parse(text: &str) -> Store {
    let Ok(config) = toml::from_str::<crate::config::Config>(text) else { return Store::Git };
    let catalog = config.catalog;
    if catalog.store.trim() == "service" && !catalog.service.trim().is_empty() {
        Store::Service { address: catalog.service.trim().trim_end_matches('/').to_string() }
    } else {
        Store::Git
    }
}

/// The gestures' one test (0045, 4): with git, an edit, a generated card,
/// a harvested discography is committed; with the service it is not — the
/// next round sends what changed.
pub fn commits() -> bool {
    active() == Store::Git
}

pub fn is_service() -> bool {
    !commits()
}

/// At start: git brings in what the other machines learned (0017); the
/// service runs a whole round — what it has, then what is mine.
pub fn open(dir: &Path) -> Result<String, String> {
    let synced = match active() {
        Store::Git => crate::sync::pull(dir),
        Store::Service { .. } => crate::service::sync(dir, true),
    };
    // the followed official patches take the version the catalog carries
    // (0067, 8), before the learned layer is read
    crate::patch::follow_official(dir);
    synced
}

/// Every ten minutes, off the loop: what listening wrote leaves.
/// `Ok(None)` when nothing moved. A refused git push (the fork moved
/// meanwhile) brings the fork in and pushes again, as `:sync` does.
pub fn save(dir: &Path) -> Result<Option<String>, String> {
    match active() {
        Store::Git => {
            if !crate::sync::dirty(dir) {
                return Ok(None);
            }
            let Some(subject) = crate::sync::commit_learned(dir)? else { return Ok(None) };
            match crate::sync::push(dir) {
                Ok(()) => Ok(Some(format!("learned pushed — {subject}"))),
                Err(_) => crate::sync::resync(dir).map(Some),
            }
        }
        Store::Service { .. } => crate::service::save(dir),
    }
}

/// On the way out: what is left leaves.
pub fn close(dir: &Path) -> Result<String, String> {
    match active() {
        Store::Git => crate::sync::sync(dir),
        Store::Service { .. } => crate::service::sync(dir, false),
    }
}

/// `:sync` — the whole round.
pub fn resync(dir: &Path) -> Result<String, String> {
    match active() {
        Store::Git => crate::sync::resync(dir),
        Store::Service { .. } => crate::service::sync(dir, true),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_store_is_git_unless_the_service_is_named() {
        assert_eq!(parse(""), Store::Git);
        assert_eq!(parse("[catalog]\npath = \"/x\"\n"), Store::Git);
        assert_eq!(parse("[catalog]\nstore = \"service\"\n"), Store::Git, "no address, no service");
        assert_eq!(
            parse("[catalog]\nstore = \"service\"\nservice = \"https://example.net/\"\n"),
            Store::Service { address: "https://example.net".into() }
        );
    }
}

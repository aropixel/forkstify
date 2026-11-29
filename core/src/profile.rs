//! Profiles (0034): several people on one computer, each with a folder in
//! every XDG directory — configuration, catalog, state — and the caches
//! shared by the machine. Every path of the core goes through the active
//! profile, chosen once at launch and switched by `:profile`.
use std::path::PathBuf;
use std::sync::RwLock;

static ACTIVE: RwLock<Option<String>> = RwLock::new(None);

fn xdg(var: &str, fallback: &str) -> PathBuf {
    std::env::var(var)
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(fallback))
        .join("forkstify")
}

/// The active profile's name. Before one is chosen — a subcommand run by
/// git, a test — `default`.
pub fn active() -> String {
    ACTIVE.read().ok().and_then(|a| a.clone()).unwrap_or_else(|| "default".to_string())
}

pub fn set_active(name: &str) {
    if let Ok(mut active) = ACTIVE.write() {
        *active = Some(name.to_string());
    }
    let _ = std::fs::write(xdg("XDG_STATE_HOME", ".local/state").join("last-profile"), name);
}

fn profile_dir(var: &str, fallback: &str) -> PathBuf {
    xdg(var, fallback).join("profiles").join(active())
}

/// `$XDG_CONFIG_HOME/forkstify/profiles/<name>`.
pub fn config_dir() -> PathBuf {
    profile_dir("XDG_CONFIG_HOME", ".config")
}

/// `$XDG_DATA_HOME/forkstify/profiles/<name>` — where the catalog is cloned.
pub fn data_dir() -> PathBuf {
    profile_dir("XDG_DATA_HOME", ".local/share")
}

/// `$XDG_STATE_HOME/forkstify/profiles/<name>`, created.
pub fn state_dir() -> PathBuf {
    let dir = profile_dir("XDG_STATE_HOME", ".local/state");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

/// `$XDG_CACHE_HOME/forkstify`, shared by every profile: the harvested
/// discographies, the embedding model, the resolution cache.
pub fn shared_cache() -> PathBuf {
    let dir = xdg("XDG_CACHE_HOME", ".cache");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

/// The profiles on this machine, by name.
pub fn list() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(xdg("XDG_STATE_HOME", ".local/state").join("profiles"))
        .map(|entries| {
            entries
                .flatten()
                .filter(|e| e.path().is_dir())
                .filter_map(|e| e.file_name().to_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

/// The profile used last, if it still exists.
pub fn last_used() -> Option<String> {
    let name = std::fs::read_to_string(xdg("XDG_STATE_HOME", ".local/state").join("last-profile")).ok()?;
    let name = name.trim().to_string();
    list().contains(&name).then_some(name)
}

/// A profile's name must make a folder: letters, digits, `-` and `_`.
pub fn valid_name(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_')
}

/// What the layout before profiles left: a configuration, a state, a
/// catalog at the old places.
fn legacy() -> bool {
    let state = xdg("XDG_STATE_HOME", ".local/state");
    xdg("XDG_CONFIG_HOME", ".config").join("config.toml").exists()
        || xdg("XDG_DATA_HOME", ".local/share").join("catalog").exists()
        || std::fs::read_dir(&state)
            .map(|entries| entries.flatten().any(|e| !matches!(e.file_name().to_str(), Some("profiles" | "last-profile"))))
            .unwrap_or(false)
}

/// Move the layout before profiles into profile `name` (0034 §5), once:
/// the configuration, the catalog — its path in the configuration
/// following when it was the default one — the state, the journey kept
/// for "resume"; the resolution cache goes to the shared cache.
fn migrate(name: &str) -> Result<(), String> {
    set_active(name);
    let move_to = |from: PathBuf, to: PathBuf| -> Result<(), String> {
        if !from.exists() || to.exists() {
            return Ok(());
        }
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        std::fs::rename(&from, &to).map_err(|e| format!("{} → {}: {e}", from.display(), to.display()))
    };
    let old_catalog = xdg("XDG_DATA_HOME", ".local/share").join("catalog");
    let new_catalog = data_dir().join("catalog");
    move_to(xdg("XDG_CONFIG_HOME", ".config").join("config.toml"), config_dir().join("config.toml"))?;
    move_to(old_catalog.clone(), new_catalog.clone())?;
    let config = std::fs::read_to_string(config_dir().join("config.toml")).unwrap_or_default();
    if config.contains(&*old_catalog.to_string_lossy()) {
        crate::config::set_catalog_path(&new_catalog)?;
    }
    let state = xdg("XDG_STATE_HOME", ".local/state");
    let entries: Vec<PathBuf> = std::fs::read_dir(&state)
        .map(|entries| entries.flatten().map(|e| e.path()).collect())
        .unwrap_or_default();
    for path in entries {
        let Some(file) = path.file_name().and_then(|f| f.to_str()).map(String::from) else { continue };
        match file.as_str() {
            "profiles" | "last-profile" => {}
            "resolve-cache.json" => move_to(path, shared_cache().join(file))?,
            _ => move_to(path, state_dir().join(file))?,
        }
    }
    move_to(xdg("XDG_CACHE_HOME", ".cache").join("last.json"), state_dir().join("last.json"))?;
    Ok(())
}

/// Open the profile to use: the one asked, else the only one, else the one
/// used last. A layout from before profiles moves into the profile asked —
/// and one must be asked for it, since its name is its owner's to give.
pub fn open(asked: Option<&str>) -> Result<String, String> {
    if let Some(name) = asked {
        if !valid_name(name) {
            return Err(format!("{name}: a profile's name is letters, digits, - and _"));
        }
    }
    if list().is_empty() && legacy() {
        let Some(name) = asked else {
            return Err("forkstify keeps one folder per profile now (0034): launch it once with \
                        `forkstify --profile <your name>` — what exists moves into that profile."
                .to_string());
        };
        migrate(name)?;
        return Ok(name.to_string());
    }
    let name = match asked {
        Some(name) => name.to_string(),
        None => match list().as_slice() {
            [] => std::env::var("USER").ok().filter(|u| valid_name(u)).unwrap_or_else(|| "me".to_string()),
            [only] => only.clone(),
            all => last_used().unwrap_or_else(|| all[0].clone()),
        },
    };
    set_active(&name);
    let _ = state_dir();
    Ok(name)
}

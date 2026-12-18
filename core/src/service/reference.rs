//! The reference catalog for the service store (0038; 0045 §2): its
//! cards, `catalog.toml`, vectors and patches (0070) from GitHub as an archive, with no
//! git. The archive is kept as it came, beside the catalog — the pristine
//! copy — so an update replaces only the files this machine has not
//! changed, and a card is mine when it differs from the reference's.
use super::files::{read, write, Places, State};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::path::{Component, Path, PathBuf};

const BRANCH: &str = "main";
const INDEX: &str = "vectors/vectors.jsonl";

/// The reference's copy of a card, as last fetched.
pub fn card(places: &Places, slug: &str) -> Option<String> {
    read(&places.pristine.join("cards").join(format!("{slug}.toml")))
}

/// The reference's last commit, in one small call.
pub fn latest_commit() -> Result<String, String> {
    let repo = crate::install::REFERENCE_REPO;
    super::client::agent()
        .get(&format!("https://api.github.com/repos/{repo}/commits/{BRANCH}"))
        .set("Accept", "application/vnd.github.sha")
        .call()
        .map_err(|e| format!("the reference is out of reach ({e})"))?
        .into_string()
        .map(|sha| sha.trim().to_string())
        .map_err(|e| e.to_string())
}

/// What the catalog takes from the archive.
fn kept(path: &str) -> bool {
    let one_level = |folder: &str| path.strip_prefix(folder).is_some_and(|rest| !rest.is_empty() && !rest.contains('/'));
    path == "catalog.toml"
        || (one_level("cards/") && path.ends_with(".toml"))
        || (one_level("patches/") && path.ends_with(".toml"))
        || one_level("vectors/")
}

/// Unpack the archive's kept files into `into`, its top folder dropped.
pub fn unpack(reader: impl Read, into: &Path) -> Result<usize, String> {
    let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(reader));
    let mut count = 0;
    for entry in archive.entries().map_err(|e| format!("the archive is unreadable ({e})"))? {
        let mut entry = entry.map_err(|e| format!("the archive is unreadable ({e})"))?;
        if !entry.header().entry_type().is_file() {
            continue;
        }
        let path = entry.path().map_err(|e| e.to_string())?.into_owned();
        let inner: PathBuf = path.components().skip(1).collect();
        if inner.components().any(|c| !matches!(c, Component::Normal(_))) {
            continue;
        }
        let Some(name) = inner.to_str() else { continue };
        if !kept(name) {
            continue;
        }
        let target = into.join(&inner);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        entry.unpack(&target).map_err(|e| format!("{name}: {e}"))?;
        count += 1;
    }
    Ok(count)
}

fn download(sha: &str, into: &Path) -> Result<usize, String> {
    let repo = crate::install::REFERENCE_REPO;
    let response = super::client::agent()
        .get(&format!("https://codeload.github.com/{repo}/tar.gz/{sha}"))
        .call()
        .map_err(|e| format!("the reference's archive is out of reach ({e})"))?;
    unpack(response.into_reader(), into)
}

/// The files of a tree the archive brings, relative.
fn files(root: &Path) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    if root.join("catalog.toml").exists() {
        found.insert("catalog.toml".to_string());
    }
    for folder in ["cards", "vectors", "patches"] {
        if let Ok(entries) = std::fs::read_dir(root.join(folder)) {
            for entry in entries.flatten() {
                if let Some(name) = entry.file_name().to_str() {
                    found.insert(format!("{folder}/{name}"));
                }
            }
        }
    }
    found
}

/// One line per slug of a vector index.
fn index_lines(path: &Path) -> BTreeMap<String, String> {
    read(path)
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            let slug = serde_json::from_str::<serde_json::Value>(line).ok()?["slug"].as_str()?.to_string();
            Some((slug, line.to_string()))
        })
        .collect()
}

/// The index: the reference's lines, and this machine's for the cards that
/// are not the reference's; a card gone takes its line with it. What has
/// no line yet is vectorized after (0045, 6).
fn merge_index(catalog: &Path, fresh: &Path) -> Result<(), String> {
    let mut lines = index_lines(&fresh.join(INDEX));
    for (slug, line) in index_lines(&catalog.join(INDEX)) {
        let card = format!("cards/{slug}.toml");
        let here = read(&catalog.join(&card));
        if here.is_some() && here != read(&fresh.join(&card)) {
            lines.insert(slug, line);
        }
    }
    lines.retain(|slug, _| catalog.join("cards").join(format!("{slug}.toml")).exists());
    let mut text: String = lines.into_values().collect::<Vec<_>>().join("\n");
    text.push('\n');
    write(&catalog.join(INDEX), Some(&text))
}

/// Bring a fresh archive into the catalog. A file is replaced when this
/// machine left it as the last archive had it; `mine`, given when a git
/// catalog moves to the service, names the cards to keep instead. The
/// number of cards written.
fn apply(places: &Places, old: Option<&Path>, fresh: &Path, mine: Option<&BTreeSet<String>>) -> Result<usize, String> {
    let mut paths = files(fresh);
    if let Some(old) = old {
        paths.extend(files(old));
    }
    if mine.is_some() {
        paths.extend(files(&places.catalog).into_iter().filter(|p| p.starts_with("cards/")));
    }
    let mut cards = 0;
    for path in paths.iter().filter(|p| p.as_str() != INDEX) {
        let before = old.and_then(|old| read(&old.join(path)));
        let after = read(&fresh.join(path));
        let here = read(&places.catalog.join(path));
        let take = match mine {
            Some(mine) => {
                let slug = path.strip_prefix("cards/").and_then(|f| f.strip_suffix(".toml"));
                !slug.is_some_and(|slug| mine.contains(slug))
            }
            None => here == before,
        };
        if take && here != after {
            write(&places.catalog.join(path), after.as_deref())?;
            if path.starts_with("cards/") {
                cards += 1;
            }
        }
    }
    merge_index(&places.catalog, fresh)?;
    Ok(cards)
}

/// Fetch the reference at `sha` and bring it in.
pub fn install(places: &Places, sha: &str, mine: Option<&BTreeSet<String>>) -> Result<usize, String> {
    let fresh = places.pristine.with_extension("new");
    let _ = std::fs::remove_dir_all(&fresh);
    std::fs::create_dir_all(&fresh).map_err(|e| e.to_string())?;
    download(sha, &fresh)?;
    install_from(places, &fresh, sha, mine)
}

fn install_from(places: &Places, fresh: &Path, sha: &str, mine: Option<&BTreeSet<String>>) -> Result<usize, String> {
    let old = places.pristine.exists().then(|| places.pristine.clone());
    let cards = apply(places, old.as_deref(), fresh, mine)?;
    let _ = std::fs::remove_dir_all(&places.pristine);
    std::fs::rename(fresh, &places.pristine).map_err(|e| format!("the reference not kept ({e})"))?;
    let mut state = State::load(&places.root);
    state.reference = Some(sha.to_string());
    state.save(&places.root)?;
    Ok(cards)
}

/// `Cu` with the service store: the reference's last commit, brought in
/// when it moved. `None` when it had not.
pub fn update(places: &Places) -> Result<Option<usize>, String> {
    let sha = latest_commit()?;
    if State::load(&places.root).reference.as_deref() == Some(sha.as_str()) && places.pristine.exists() {
        return Ok(None);
    }
    install(places, &sha, None).map(Some)
}

#[cfg(test)]
mod tests {
    use super::super::files::tests::machine;
    use super::*;

    fn archive(files: &[(&str, &str)]) -> Vec<u8> {
        let mut builder = tar::Builder::new(flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast()));
        for (path, text) in files {
            let mut header = tar::Header::new_gnu();
            header.set_size(text.len() as u64);
            header.set_mode(0o644);
            header.set_cksum();
            builder.append_data(&mut header, format!("forkstify-catalog-abc/{path}"), text.as_bytes()).unwrap();
        }
        builder.into_inner().unwrap().finish().unwrap()
    }

    #[test]
    fn an_update_leaves_my_cards_alone() {
        let places = machine("ref1");
        write(&places.catalog.join(INDEX), Some("{\"slug\": \"mine\", \"v\": [1]}\n{\"slug\": \"slowdive\", \"v\": [0]}\n")).unwrap();
        write(&places.catalog.join("cards/mine.toml"), Some("format = 1\nname = \"Mine\"\n")).unwrap();
        let fresh = places.pristine.with_extension("new");
        let bytes = archive(&[
            ("cards/slowdive.toml", "format = 1\nname = \"Slowdive\"\ntags = [\"shoegaze\"]\n"),
            ("cards/ride.toml", "format = 1\nname = \"Ride\"\n"),
            ("catalog.toml", "format = 1\n"),
            (INDEX, "{\"slug\": \"ride\", \"v\": [2]}\n{\"slug\": \"slowdive\", \"v\": [3]}\n"),
            ("README.md", "not kept\n"),
            ("discography/ride.toml", "not kept either\n"),
            ("patches/after-bristol.toml", "format = 1\n"),
        ]);
        assert_eq!(unpack(bytes.as_slice(), &fresh).unwrap(), 5);
        assert_eq!(install_from(&places, &fresh, "abc123", None).unwrap(), 2);
        let here = |p: &str| read(&places.catalog.join(p));
        assert!(here("cards/slowdive.toml").unwrap().contains("shoegaze"), "untouched here: updated");
        assert!(here("cards/ride.toml").is_some());
        assert!(here("cards/mine.toml").is_some(), "mine stays");
        assert!(here("patches/after-bristol.toml").is_some(), "the official patches come with it");
        assert!(here("README.md").is_none() && here("discography/ride.toml").is_none());
        let index = here(INDEX).unwrap();
        assert_eq!(index, "{\"slug\": \"mine\", \"v\": [1]}\n{\"slug\": \"ride\", \"v\": [2]}\n{\"slug\": \"slowdive\", \"v\": [3]}\n");
        assert_eq!(State::load(&places.root).reference.as_deref(), Some("abc123"));

        // the next update: a card changed here stays, one the reference
        // dropped goes
        write(&places.catalog.join("cards/slowdive.toml"), Some("format = 1\nname = \"Slowdive\"\ntags = [\"dream pop\"]\n")).unwrap();
        let bytes = archive(&[("cards/slowdive.toml", "format = 1\nname = \"Slowdive\"\ntags = [\"ambient\"]\n"), ("catalog.toml", "format = 1\n")]);
        unpack(bytes.as_slice(), &fresh).unwrap();
        install_from(&places, &fresh, "def456", None).unwrap();
        assert!(here("cards/slowdive.toml").unwrap().contains("dream pop"));
        assert!(here("cards/ride.toml").is_none());
        assert!(card(&places, "slowdive").unwrap().contains("ambient"), "the pristine copy follows");
    }

    #[test]
    fn joining_keeps_the_cards_git_calls_mine() {
        let places = machine("ref2");
        let _ = std::fs::remove_dir_all(&places.pristine);
        write(&places.catalog.join("cards/old.toml"), Some("format = 1\nname = \"Old\"\n")).unwrap();
        write(&places.catalog.join("cards/mine.toml"), Some("format = 1\nname = \"Mine\"\n")).unwrap();
        let fresh = places.pristine.with_extension("new");
        unpack(archive(&[("cards/slowdive.toml", "format = 1\nname = \"Slowdive\"\ntags = []\n")]).as_slice(), &fresh).unwrap();
        let mine: BTreeSet<String> = ["mine".to_string()].into();
        install_from(&places, &fresh, "abc", Some(&mine)).unwrap();
        let here = |p: &str| read(&places.catalog.join(p));
        assert!(here("cards/old.toml").is_none(), "behind the reference, not mine: gone");
        assert!(here("cards/mine.toml").is_some());
        assert!(here("cards/slowdive.toml").unwrap().contains("tags"));
    }
}

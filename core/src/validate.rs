//! `forkstify validate [catalog]` — what the reference's GitHub action runs
//! on every pull request (workstream B, "Review on the reference side" in
//! `docs/design/before-release.md`): every card reads, carries `format = 1`, a
//! name, an `mbid` **unique across the catalog** — that is what catches a
//! "Ye" proposed while `kanye-west` exists —, a file named as a slug, and
//! links whose targets are slugs and whose types are the closed list of
//! [0010](../docs/decisions/0010-revised-format-links-without-doors.md).
//!
//! The discographies (0027–0029) are checked too: each file belongs to a
//! card, starts its `artists` with that card's mbid, and every release
//! and track carries what the format says.
//!
//! The patches (0069) are checked too: `patches/<slug>.toml`, its head
//! (format, name, a kind of the closed list, by, version, description),
//! its `[artists]` — each a card of this catalog, with that card's mbid —
//! and its links between them, read both ways, with a strength 1–5 and a
//! type that is not `audience`, or `removed = true`. An official patch
//! carries no cards. Given the revision a pull request starts from
//! (`--since`), a patch that changed must have raised its `version`.
//!
//! A link to a card that does not exist is **not** an error: it is a
//! proposal ([0016](../docs/decisions/0016-broad-base-and-on-the-fly-generation.md)).
//! A card whose name no longer matches its file ("Ye" at `kanye-west`) is
//! a warning: the file name is the key, the name may move on.
use std::collections::HashMap;
use std::path::Path;

/// The closed list of link types (0010, `audience` since 0026), what
/// `catalog.toml` may extend.
const LINK_TYPES: [&str; 7] = ["member", "collab", "similar", "family", "scene", "influence", "audience"];

/// What a patch may be (0069, 5).
pub const PATCH_KINDS: [&str; 5] = ["label", "scene", "era", "family-tree", "style"];

/// A patch's keys, and a link's (0069, 2): anything else is a typo.
const PATCH_KEYS: [&str; 8] = ["format", "name", "kind", "by", "version", "description", "artists", "links"];
const PATCH_LINK_KEYS: [&str; 6] = ["from", "to", "strength", "how", "why", "removed"];

#[derive(Default, Debug)]
pub struct Report {
    pub cards: usize,
    pub discographies: usize,
    pub patches: usize,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

impl Report {
    pub fn ok(&self) -> bool {
        self.errors.is_empty()
    }
}

fn is_slug(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// One card's text against the rules. `slug` is the file stem.
pub fn check_card(slug: &str, text: &str, types: &[String], report: &mut Report) -> Option<String> {
    let table: toml::Table = match toml::from_str(text) {
        Ok(table) => table,
        Err(e) => {
            report.errors.push(format!("{slug}: unreadable TOML — {}", e.message()));
            return None;
        }
    };
    if let Err(e) = toml::from_str::<crate::catalog::Card>(text) {
        report.errors.push(format!("{slug}: {}", e.message()));
        return None;
    }
    if !is_slug(slug) {
        report.errors.push(format!("{slug}: the file name is not a slug (lower case, digits, hyphens)"));
    }
    match table.get("format").and_then(|v| v.as_integer()) {
        Some(1) => {}
        Some(other) => report.errors.push(format!("{slug}: format = {other}, expected 1")),
        None => report.errors.push(format!("{slug}: no format")),
    }
    let name = table.get("name").and_then(|v| v.as_str()).unwrap_or("").trim();
    if name.is_empty() {
        report.errors.push(format!("{slug}: no name"));
    } else {
        // a name in another script is filed by its Latin one (0090)
        let name = table.get("latin").and_then(|v| v.as_str()).map(str::trim).filter(|l| !l.is_empty()).unwrap_or(name);
        if crate::generate::slugify(name) != slug {
            report.warnings.push(format!("{slug}: named \"{name}\" — the file would be {}", crate::generate::slugify(name)));
        }
    }
    let mbid = table.get("mbid").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    if mbid.is_empty() {
        report.errors.push(format!("{slug}: no mbid"));
    } else if !crate::generate::is_mbid(&mbid) {
        report.errors.push(format!("{slug}: mbid \"{mbid}\" is not a MusicBrainz id"));
    }
    if let Some(links) = table.get("links").and_then(|v| v.as_array()) {
        for link in links {
            let to = link.get("to").and_then(|v| v.as_str()).unwrap_or("");
            if !is_slug(to) {
                report.errors.push(format!("{slug}: link to \"{to}\" — the target is not a slug"));
            }
            let kind = link.get("type").and_then(|v| v.as_str()).unwrap_or("");
            if !types.iter().any(|t| t == kind) {
                report.errors.push(format!("{slug}: link type \"{kind}\" — not one of {}", types.join(", ")));
            }
        }
    }
    (!mbid.is_empty()).then_some(mbid)
}

/// The catalog at `dir`. `since` is the revision a pull request starts
/// from: a patch changed since then must have raised its version.
pub fn validate(dir: &Path, since: Option<&str>) -> Report {
    let mut report = Report::default();
    let mut types: Vec<String> = LINK_TYPES.iter().map(|t| t.to_string()).collect();
    match std::fs::read_to_string(dir.join("catalog.toml")) {
        Ok(text) => match toml::from_str::<toml::Table>(&text) {
            Ok(table) => {
                if let Some(proximity) = table.get("proximity").and_then(|v| v.as_table()) {
                    let declared: Vec<String> = proximity.keys().filter(|k| !types.contains(k)).cloned().collect();
                    types.extend(declared);
                }
            }
            Err(e) => report.errors.push(format!("catalog.toml: unreadable — {}", e.message())),
        },
        Err(_) => report.warnings.push("no catalog.toml — the built-in proximities apply".to_string()),
    }
    let mut files: Vec<_> = match std::fs::read_dir(dir.join("cards")) {
        Ok(entries) => entries.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "toml")).collect(),
        Err(_) => {
            report.errors.push("no cards/ folder".to_string());
            return report;
        }
    };
    files.sort();
    let mut seen: HashMap<String, String> = HashMap::new();
    let mut mbids: HashMap<String, String> = HashMap::new();
    for path in files {
        let slug = path.file_stem().unwrap_or_default().to_string_lossy().to_string();
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) => {
                report.errors.push(format!("{slug}: {e}"));
                continue;
            }
        };
        report.cards += 1;
        if let Some(mbid) = check_card(&slug, &text, &types, &mut report) {
            if let Some(other) = seen.insert(mbid.clone(), slug.clone()) {
                report.errors.push(format!("{slug} and {other}: the same mbid {mbid} — one artist, two cards"));
            }
            mbids.insert(slug, mbid);
        }
    }
    let mut discographies: Vec<_> = std::fs::read_dir(dir.join("discography"))
        .map(|entries| entries.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "toml")).collect())
        .unwrap_or_default();
    discographies.sort();
    for path in discographies {
        let slug = path.file_stem().unwrap_or_default().to_string_lossy().to_string();
        report.discographies += 1;
        match std::fs::read_to_string(&path) {
            Ok(text) => check_discography(&slug, &text, mbids.get(&slug).map(String::as_str), &mut report),
            Err(e) => report.errors.push(format!("discography/{slug}: {e}")),
        }
    }
    if let Some(rev) = since {
        if crate::git::rev(dir, rev).is_none() {
            report.errors.push(format!("--since {rev}: no such revision — the versions of the patches cannot be compared"));
        }
    }
    let mut patches: Vec<_> = std::fs::read_dir(dir.join("patches"))
        .map(|entries| entries.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "toml")).collect())
        .unwrap_or_default();
    patches.sort();
    for path in patches {
        let slug = path.file_stem().unwrap_or_default().to_string_lossy().to_string();
        report.patches += 1;
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) => {
                report.errors.push(format!("patches/{slug}: {e}"));
                continue;
            }
        };
        let Some(version) = check_patch(&slug, &text, &types, &mbids, &mut report) else { continue };
        let before = since
            .filter(|rev| crate::git::rev(dir, rev).is_some())
            .and_then(|rev| crate::git::show(dir, rev, &format!("patches/{slug}.toml")));
        if let Some(before) = before.filter(|before| *before != text) {
            check_version_raised(&slug, &before, version, &mut report);
        }
    }
    report
}

/// A patch changed since the pull request's base must carry a higher
/// version than it had (0069, 6).
pub fn check_version_raised(slug: &str, before: &str, version: i64, report: &mut Report) {
    let old = toml::from_str::<toml::Table>(before).ok().and_then(|t| t.get("version").and_then(|v| v.as_integer()));
    if let Some(old) = old.filter(|old| version <= *old) {
        report.errors.push(format!("patches/{slug}: changed, but its version stays at {version} — raise it above {old}"));
    }
}

/// One patch's text against 0069. `cards` maps each card's slug to its
/// mbid; `types` are the catalog's link types. Returns its version when
/// it has one.
pub fn check_patch(slug: &str, text: &str, types: &[String], cards: &HashMap<String, String>, report: &mut Report) -> Option<i64> {
    let at = format!("patches/{slug}");
    let table: toml::Table = match toml::from_str(text) {
        Ok(table) => table,
        Err(e) => {
            report.errors.push(format!("{at}: unreadable TOML — {}", e.message()));
            return None;
        }
    };
    if !is_slug(slug) {
        report.errors.push(format!("{at}: the file name is not a slug (lower case, digits, hyphens)"));
    }
    for key in table.keys() {
        if key == "cards" {
            report.errors.push(format!("{at}: an official patch carries no cards — its artists have theirs in cards/"));
        } else if !PATCH_KEYS.contains(&key.as_str()) {
            report.errors.push(format!("{at}: unknown key \"{key}\""));
        }
    }
    match table.get("format").and_then(|v| v.as_integer()) {
        Some(1) => {}
        Some(other) => report.errors.push(format!("{at}: format = {other}, expected 1")),
        None => report.errors.push(format!("{at}: no format")),
    }
    for key in ["name", "by", "description"] {
        if table.get(key).and_then(|v| v.as_str()).map_or(true, |v| v.trim().is_empty()) {
            report.errors.push(format!("{at}: no {key}"));
        }
    }
    let kind = table.get("kind").and_then(|v| v.as_str()).unwrap_or("");
    if !PATCH_KINDS.contains(&kind) {
        report.errors.push(format!("{at}: kind \"{kind}\" — not one of {}", PATCH_KINDS.join(", ")));
    }
    let version = table.get("version").and_then(|v| v.as_integer());
    if version.map_or(true, |v| v < 1) {
        report.errors.push(format!("{at}: version must be a whole number from 1"));
    }

    // the roster: slug = mbid, each a card of this catalog
    let mut roster: Vec<&str> = Vec::new();
    match table.get("artists").and_then(|v| v.as_table()) {
        Some(artists) if !artists.is_empty() => {
            let mut seen: HashMap<&str, &str> = HashMap::new();
            for (artist, mbid) in artists {
                roster.push(artist);
                let Some(mbid) = mbid.as_str() else {
                    report.errors.push(format!("{at}: {artist} = … must be its mbid"));
                    continue;
                };
                if let Some(other) = seen.insert(mbid, artist) {
                    report.errors.push(format!("{at}: {artist} and {other} share the mbid {mbid}"));
                }
                match cards.get(artist) {
                    None => report.errors.push(format!("{at}: {artist} has no card in cards/ — an official patch's artists have theirs")),
                    Some(card) if card != mbid => {
                        report.errors.push(format!("{at}: {artist} = {mbid}, but its card says {card}"))
                    }
                    Some(_) => {}
                }
            }
        }
        _ => report.errors.push(format!("{at}: no [artists] — a patch names its artists, slug = mbid")),
    }

    // the links: between the roster's artists, read both ways
    let links = match table.get("links") {
        None => &[][..],
        Some(links) => match links.as_array() {
            Some(links) => links.as_slice(),
            None => {
                report.errors.push(format!("{at}: links must be [[links]] tables"));
                &[][..]
            }
        },
    };
    let mut pairs = std::collections::HashSet::new();
    for (i, link) in links.iter().enumerate() {
        let Some(link) = link.as_table() else {
            report.errors.push(format!("{at}: link {} is not a table", i + 1));
            continue;
        };
        let from = link.get("from").and_then(|v| v.as_str()).unwrap_or("");
        let to = link.get("to").and_then(|v| v.as_str()).unwrap_or("");
        let what = format!("{at}: link {from} → {to}");
        for key in link.keys() {
            if !PATCH_LINK_KEYS.contains(&key.as_str()) {
                report.errors.push(format!("{what}: unknown key \"{key}\""));
            }
        }
        for end in [from, to] {
            if !roster.contains(&end) {
                report.errors.push(format!("{what}: \"{end}\" is not in [artists]"));
            }
        }
        if from == to {
            report.errors.push(format!("{what}: an artist linked to itself"));
        }
        let pair = if from < to { (from, to) } else { (to, from) };
        if !pairs.insert(pair) {
            report.errors.push(format!("{what}: twice — a link is read both ways"));
        }
        match link.get("removed") {
            Some(removed) => {
                if removed.as_bool() != Some(true) {
                    report.errors.push(format!("{what}: removed is true or absent"));
                }
                if ["strength", "how", "why"].iter().any(|k| link.contains_key(*k)) {
                    report.errors.push(format!("{what}: a removed link carries nothing else"));
                }
                continue;
            }
            None => {}
        }
        if !link.get("strength").and_then(|v| v.as_integer()).is_some_and(|s| (1..=5).contains(&s)) {
            report.errors.push(format!("{what}: strength must be 1 to 5"));
        }
        if let Some(how) = link.get("how") {
            let how = how.as_str().unwrap_or("");
            if how == crate::catalog::AUDIENCE {
                report.errors.push(format!("{what}: how = \"audience\" — a patch is an opinion, not what a service reports"));
            } else if !types.iter().any(|t| t == how) {
                report.errors.push(format!("{what}: how \"{how}\" — not one of the catalog's types"));
            }
        }
        if let Some(why) = link.get("why") {
            let tokens = why.as_array().map(|a| a.iter().map(|t| t.as_str().map(str::trim)).collect::<Vec<_>>());
            if tokens.map_or(true, |t| t.iter().any(|t| t.map_or(true, str::is_empty))) {
                report.errors.push(format!("{what}: why is a list of words, none empty"));
            }
        }
    }
    version
}

/// One discography file against 0027–0029. `mbid` is its card's, `None`
/// when no card goes by that slug.
pub fn check_discography(slug: &str, text: &str, mbid: Option<&str>, report: &mut Report) {
    let at = format!("discography/{slug}");
    let table: toml::Table = match toml::from_str(text) {
        Ok(table) => table,
        Err(e) => {
            report.errors.push(format!("{at}: unreadable TOML — {}", e.message()));
            return;
        }
    };
    let Some(mbid) = mbid else {
        report.errors.push(format!("{at}: no card cards/{slug}.toml — a discography belongs to a card"));
        return;
    };
    match table.get("format").and_then(|v| v.as_integer()) {
        Some(1) => {}
        Some(other) => report.errors.push(format!("{at}: format = {other}, expected 1")),
        None => report.errors.push(format!("{at}: no format")),
    }
    if let Some(artists) = table.get("artists") {
        let ids: Vec<&str> = artists.as_array().map(|a| a.iter().filter_map(|v| v.as_str()).collect()).unwrap_or_default();
        if ids.first() != Some(&mbid) {
            report.errors.push(format!("{at}: artists must start with the card's mbid {mbid}"));
        }
        if let Some(bad) = ids.iter().find(|id| !crate::generate::is_mbid(id)) {
            report.errors.push(format!("{at}: artist \"{bad}\" is not a MusicBrainz id"));
        }
    }
    let releases = table.get("release").and_then(|v| v.as_array()).map(Vec::as_slice).unwrap_or(&[]);
    let mut seen = std::collections::HashSet::new();
    for (i, release) in releases.iter().enumerate() {
        let field = |name: &str| release.get(name).and_then(|v| v.as_str()).unwrap_or("");
        let what = match field("title") {
            "" => format!("{at}: release {}", i + 1),
            title => format!("{at}: \"{title}\""),
        };
        if field("title").is_empty() {
            report.errors.push(format!("{what}: no title"));
        }
        if !crate::generate::is_mbid(field("mbid")) {
            report.errors.push(format!("{what}: mbid \"{}\" is not a MusicBrainz id", field("mbid")));
        } else if !seen.insert(field("mbid").to_string()) {
            report.errors.push(format!("{what}: release group {} twice", field("mbid")));
        }
        if !matches!(field("type"), "album" | "ep" | "single") {
            report.errors.push(format!("{what}: type \"{}\" — not one of album, ep, single", field("type")));
        }
        let tracks = release.get("tracks").and_then(|v| v.as_array()).map(Vec::as_slice).unwrap_or(&[]);
        for track in tracks {
            let n = track.get("n").and_then(|v| v.as_integer());
            let title = track.get("title").and_then(|v| v.as_str()).unwrap_or("");
            let recording = track.get("mbid").and_then(|v| v.as_str()).unwrap_or("");
            if n.is_none() || title.is_empty() || !crate::generate::is_mbid(recording) {
                report.errors.push(format!("{what}: a track needs n, a title and a recording mbid"));
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn types() -> Vec<String> {
        LINK_TYPES.iter().map(|t| t.to_string()).collect()
    }

    #[test]
    fn a_sound_card_passes() {
        let mut report = Report::default();
        let card = "format = 1\nname = \"The Cure\"\nmbid = \"69ee3720-a7cb-4402-b48d-a02c366f2bcf\"\n\nlinks = [\n  { to = \"siouxsie\", type = \"member\" },\n]\n";
        let mbid = check_card("the-cure", card, &types(), &mut report);
        assert!(report.ok(), "{:?}", report.errors);
        assert!(report.warnings.is_empty());
        assert_eq!(mbid.as_deref(), Some("69ee3720-a7cb-4402-b48d-a02c366f2bcf"));
    }

    #[test]
    fn every_rule_has_its_message() {
        let mut report = Report::default();
        let card = "format = 2\nname = \"Ye\"\nmbid = \"nope\"\n\nlinks = [\n  { to = \"Kid Cudi\", type = \"buddy\" },\n]\n";
        check_card("kanye-west", card, &types(), &mut report);
        let errors = report.errors.join("\n");
        assert!(errors.contains("format = 2"), "{errors}");
        assert!(errors.contains("not a MusicBrainz id"), "{errors}");
        assert!(errors.contains("the target is not a slug"), "{errors}");
        assert!(errors.contains("link type \"buddy\""), "{errors}");
        assert!(report.warnings.iter().any(|w| w.contains("named \"Ye\"")), "{:?}", report.warnings);
        let mut report = Report::default();
        check_card("Bad Slug", "name = \"x\"\n", &types(), &mut report);
        let errors = report.errors.join("\n");
        assert!(errors.contains("not a slug"), "{errors}");
        assert!(errors.contains("no format"), "{errors}");
        assert!(errors.contains("no mbid"), "{errors}");
        let mut report = Report::default();
        assert!(check_card("x", "name = [\n", &types(), &mut report).is_none());
        assert!(report.errors[0].contains("unreadable"));
    }

    /// The same artist twice, under two files: the error the reference's
    /// action is there to catch.
    #[test]
    fn the_same_mbid_twice_is_an_error() {
        let root = std::env::temp_dir().join(format!("forkstify-validate-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("cards")).unwrap();
        std::fs::write(root.join("catalog.toml"), "[proximity]\ncover = 2\n").unwrap();
        let card = |name: &str| format!("format = 1\nname = \"{name}\"\nmbid = \"164f0d73-1234-4e2c-8743-d77bf2191051\"\nlinks = [ {{ to = \"x\", type = \"cover\" }} ]\n");
        std::fs::write(root.join("cards/kanye-west.toml"), card("Ye")).unwrap();
        std::fs::write(root.join("cards/ye.toml"), card("Ye")).unwrap();
        let report = validate(&root, None);
        assert_eq!(report.cards, 2);
        assert_eq!(report.errors.len(), 1, "{:?}", report.errors);
        assert!(report.errors[0].contains("ye and kanye-west: the same mbid"), "{}", report.errors[0]);
        // a type declared in catalog.toml is accepted; the renamed card warns
        assert_eq!(report.warnings.len(), 1, "{:?}", report.warnings);
        let _ = std::fs::remove_dir_all(&root);
    }

    const CURE: &str = "69ee3720-a7cb-4402-b48d-a02c366f2bcf";

    #[test]
    fn a_harvested_discography_passes() {
        let discography = crate::releases::Discography {
            artists: vec![(CURE.into(), "The Cure".into()), ("164f0d73-1234-4e2c-8743-d77bf2191051".into(), "The Cure Duo".into())],
            releases: vec![crate::releases::Release {
                mbid: "a1b2c3d4-0000-4000-8000-000000000001".into(),
                title: "Seventeen Seconds".into(),
                kind: "album".into(),
                date: "1980-04-22".into(),
                spotify: None,
                by_hand: false,
                tracks: vec![crate::releases::Track { disc: None, n: 1, title: "A Reflection".into(), mbid: "a1b2c3d4-0000-4000-8000-000000000002".into() }],
            }],
        };
        let mut report = Report::default();
        check_discography("the-cure", &crate::releases::to_toml(&discography), Some(CURE), &mut report);
        assert!(report.ok(), "{:?}", report.errors);
    }

    #[test]
    fn a_discography_has_its_rules() {
        let text = "format = 1\nartists = [\"164f0d73-1234-4e2c-8743-d77bf2191051\"]\n\n[[release]]\nmbid = \"x\"\ntitle = \"Live\"\ntype = \"live\"\ntracks = [ { n = 1, title = \"\" } ]\n";
        let mut report = Report::default();
        check_discography("the-cure", text, Some(CURE), &mut report);
        let errors = report.errors.join("\n");
        assert!(errors.contains("artists must start with the card's mbid"), "{errors}");
        assert!(errors.contains("\"x\" is not a MusicBrainz id"), "{errors}");
        assert!(errors.contains("type \"live\""), "{errors}");
        assert!(errors.contains("a track needs"), "{errors}");
        let mut report = Report::default();
        check_discography("nobody", "format = 1\n", None, &mut report);
        assert!(report.errors[0].contains("no card"), "{:?}", report.errors);
    }

    const BEBEY: &str = "fab6adab-b46f-45f8-8700-bc44408ba583";

    fn cards() -> HashMap<String, String> {
        HashMap::from([("the-cure".to_string(), CURE.to_string()), ("francis-bebey".to_string(), BEBEY.to_string())])
    }

    const PATCH: &str = r#"format = 1
name = "A patch"
kind = "label"
by = "forkstify"
version = 2
description = "Two artists."

[artists]
the-cure = "69ee3720-a7cb-4402-b48d-a02c366f2bcf"
francis-bebey = "fab6adab-b46f-45f8-8700-bc44408ba583"

[[links]]
from = "the-cure"
to = "francis-bebey"
strength = 3
how = "influence"
why = ["late-night", "the voice"]
"#;

    #[test]
    fn a_sound_patch_passes() {
        let mut report = Report::default();
        assert_eq!(check_patch("a-patch", PATCH, &types(), &cards(), &mut report), Some(2));
        assert!(report.ok(), "{:?}", report.errors);
        let removed = PATCH.replace("strength = 3\nhow = \"influence\"\nwhy = [\"late-night\", \"the voice\"]\n", "removed = true\n");
        let mut report = Report::default();
        check_patch("a-patch", &removed, &types(), &cards(), &mut report);
        assert!(report.ok(), "{:?}", report.errors);
    }

    #[test]
    fn a_patch_has_its_rules() {
        let text = r#"format = 2
name = ""
kind = "person"
version = 0
cards = []
link = []

[artists]
the-cure = "164f0d73-1234-4e2c-8743-d77bf2191051"
nobody = "164f0d73-1234-4e2c-8743-d77bf2191052"

[[links]]
from = "the-cure"
to = "stranger"
strength = 6
how = "audience"
why = [""]
note = "x"

[[links]]
from = "stranger"
to = "the-cure"
removed = true
strength = 2

[[links]]
from = "nobody"
to = "nobody"
how = "buddy"
"#;
        let mut report = Report::default();
        check_patch("Bad Patch", text, &types(), &cards(), &mut report);
        let errors = report.errors.join("\n");
        for expected in [
            "not a slug",
            "carries no cards",
            "unknown key \"link\"",
            "format = 2",
            "no name",
            "no by",
            "no description",
            "kind \"person\"",
            "version must be",
            "but its card says",
            "nobody has no card",
            "\"stranger\" is not in [artists]",
            "strength must be 1 to 5",
            "a patch is an opinion",
            "why is a list of words",
            "unknown key \"note\"",
            "twice",
            "a removed link carries nothing else",
            "linked to itself",
            "how \"buddy\"",
        ] {
            assert!(errors.contains(expected), "missing \"{expected}\" in:\n{errors}");
        }
    }

    #[test]
    fn a_changed_patch_raises_its_version() {
        let mut report = Report::default();
        check_version_raised("a-patch", &PATCH.replace("version = 2", "version = 2\n# before"), 2, &mut report);
        assert!(report.errors[0].contains("raise it above 2"), "{:?}", report.errors);
        let mut report = Report::default();
        check_version_raised("a-patch", PATCH, 3, &mut report);
        assert!(report.ok(), "{:?}", report.errors);
    }

    /// In a repository: a patch changed since the base without its version
    /// raised fails; a new patch, or one raised, passes.
    #[test]
    fn since_a_revision_the_versions_are_compared() {
        let root = std::env::temp_dir().join(format!("forkstify-validate-patches-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("cards")).unwrap();
        std::fs::create_dir_all(root.join("patches")).unwrap();
        std::fs::write(root.join("catalog.toml"), "").unwrap();
        let card = |name: &str, mbid: &str| format!("format = 1\nname = \"{name}\"\nmbid = \"{mbid}\"\n");
        std::fs::write(root.join("cards/the-cure.toml"), card("The Cure", CURE)).unwrap();
        std::fs::write(root.join("cards/francis-bebey.toml"), card("Francis Bebey", BEBEY)).unwrap();
        std::fs::write(root.join("patches/a-patch.toml"), PATCH).unwrap();
        crate::git::init_repo(&root, false).unwrap();
        crate::git::commit_paths(&root, &["cards".into(), "patches".into(), "catalog.toml".into()], "base").unwrap();
        let base = crate::git::rev(&root, "HEAD").unwrap();

        std::fs::write(root.join("patches/a-patch.toml"), PATCH.replace("strength = 3", "strength = 4")).unwrap();
        let report = validate(&root, Some(&base));
        assert_eq!(report.patches, 1);
        assert!(report.errors.iter().any(|e| e.contains("raise it above 2")), "{:?}", report.errors);

        std::fs::write(root.join("patches/a-patch.toml"), PATCH.replace("strength = 3", "strength = 4").replace("version = 2", "version = 3")).unwrap();
        std::fs::write(root.join("patches/new-one.toml"), PATCH).unwrap();
        let report = validate(&root, Some(&base));
        assert!(report.ok(), "{:?}", report.errors);

        let report = validate(&root, Some("no-such-rev"));
        assert!(report.errors.iter().any(|e| e.contains("no such revision")), "{:?}", report.errors);
        let _ = std::fs::remove_dir_all(&root);
    }
}

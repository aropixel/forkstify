//! Patches (0067, 0069, 0070): a set of links over artists, laid over the
//! catalog by the listener's own gesture and taken off the same way.
//!
//! The official ones are the catalog's `patches/`, the reference's; any
//! other comes from its address. What I applied lives in `learned/patches/`,
//! one file per patch: the copy of the version applied, then its state —
//! its place among the others, followed or pinned, where it came from
//! (0070). The engine reads the copy, so a patch whose file disappears
//! stays as I have it.
//!
//! The layers, in order (0067, 6): the cards, then the patches in the
//! order applied, a later one winning, then my own layer, which always
//! wins — `Learned::weave_into` lays them.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Where an official patch comes from, in an applied file's state.
pub const REFERENCE: &str = "reference";

/// A link's type when the patch says none: what the reason shows.
pub const KIND: &str = "patch";

/// The state of an applied patch, written after its copy.
const STATE: &str = "[applied]";

#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
pub struct Link {
    pub from: String,
    pub to: String,
    pub strength: Option<u8>,
    pub how: Option<String>,
    #[serde(default)]
    pub why: Vec<String>,
    #[serde(default)]
    pub removed: bool,
}

/// A patch, as 0069 writes it.
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
pub struct Patch {
    pub name: String,
    pub kind: String,
    pub by: String,
    pub version: u32,
    #[serde(default)]
    pub description: String,
    /// slug = MusicBrainz id.
    pub artists: BTreeMap<String, String>,
    #[serde(default)]
    pub links: Vec<Link>,
}

/// Read a patch. Its links are kept only when they hold together: both
/// ends among its artists, a strength 1–5 unless removed, never
/// `audience` (0069, 4) — `forkstify validate` says why of the others.
pub fn parse(text: &str) -> Result<Patch, String> {
    let mut table: toml::Table = toml::from_str(text).map_err(|e| e.message().to_string())?;
    table.remove("applied");
    if table.get("format").and_then(|v| v.as_integer()) != Some(1) {
        return Err("not a patch of format 1".to_string());
    }
    let mut patch: Patch = toml::Value::Table(table).try_into().map_err(|e: toml::de::Error| e.message().to_string())?;
    let artists = patch.artists.clone();
    patch.links.retain(|l| {
        artists.contains_key(&l.from)
            && artists.contains_key(&l.to)
            && l.from != l.to
            && (l.removed || l.strength.is_some_and(|s| (1..=5).contains(&s)))
            && l.how.as_deref() != Some(crate::catalog::AUDIENCE)
    });
    Ok(patch)
}

/// A patch I applied: its copy, and its state.
#[derive(Debug, Clone, PartialEq)]
pub struct Applied {
    pub slug: String,
    pub patch: Patch,
    /// Its place among the applied ones: a higher one wins.
    pub order: u32,
    /// Following its updates (the default), or pinned to its version.
    pub follow: bool,
    /// `reference`, or the address it was taken from.
    pub source: String,
    /// The copy as it came, without its state.
    pub text: String,
}

impl Applied {
    pub fn official(&self) -> bool {
        self.source == REFERENCE
    }

    /// The file: the copy, then the state.
    pub fn to_file(&self) -> String {
        format!(
            "{}\n\n{STATE}\norder = {}\nfollow = {}\nsource = {}\n",
            self.text.trim_end(),
            self.order,
            self.follow,
            toml::Value::String(self.source.clone())
        )
    }

    pub fn from_file(slug: &str, file: &str) -> Result<Applied, String> {
        let text = match file.rfind(&format!("\n{STATE}\n")) {
            Some(at) => file[..at].trim_end().to_string() + "\n",
            None => file.to_string(),
        };
        let table: toml::Table = toml::from_str(file).map_err(|e| e.message().to_string())?;
        let state = table.get("applied").and_then(|v| v.as_table());
        let field = |key: &str| state.and_then(|s| s.get(key));
        Ok(Applied {
            slug: slug.to_string(),
            patch: parse(&text)?,
            order: field("order").and_then(|v| v.as_integer()).unwrap_or(0).max(0) as u32,
            follow: field("follow").and_then(|v| v.as_bool()).unwrap_or(true),
            source: field("source").and_then(|v| v.as_str()).unwrap_or(REFERENCE).to_string(),
            text,
        })
    }
}

fn folder(catalog_dir: &Path) -> PathBuf {
    catalog_dir.join("learned").join("patches")
}

/// What I applied, in order — the first laid first.
pub fn applied(catalog_dir: &Path) -> Vec<Applied> {
    let mut found = Vec::new();
    for (slug, path) in tomls(&folder(catalog_dir)) {
        match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| Applied::from_file(&slug, &t)) {
            Ok(applied) => found.push(applied),
            Err(why) => eprintln!("patch unreadable ({}): {why}", path.display()),
        }
    }
    found.sort_by(|a, b| a.order.cmp(&b.order).then(a.slug.cmp(&b.slug)));
    found
}

/// The catalog's own patches (`patches/`): the official ones, as the
/// reference last gave them — by slug, with their text.
pub fn official(catalog_dir: &Path) -> Vec<(String, Patch, String)> {
    tomls(&catalog_dir.join("patches"))
        .into_iter()
        .filter_map(|(slug, path)| {
            let text = std::fs::read_to_string(&path).ok()?;
            let patch = parse(&text).map_err(|why| eprintln!("patch unreadable ({}): {why}", path.display())).ok()?;
            Some((slug, patch, text))
        })
        .collect()
}

fn tomls(dir: &Path) -> Vec<(String, PathBuf)> {
    let mut found: Vec<(String, PathBuf)> = std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|e| e == "toml"))
                .filter_map(|p| Some((p.file_stem()?.to_str()?.to_string(), p)))
                .collect()
        })
        .unwrap_or_default();
    found.sort();
    found
}

/// Write an applied patch's file.
pub fn write(catalog_dir: &Path, applied: &Applied) -> Result<(), String> {
    let dir = folder(catalog_dir);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    std::fs::write(dir.join(format!("{}.toml", applied.slug)), applied.to_file()).map_err(|e| e.to_string())
}

/// Take a patch off: its file goes, the others keep their order.
pub fn remove(catalog_dir: &Path, slug: &str) -> Result<(), String> {
    let path = folder(catalog_dir).join(format!("{slug}.toml"));
    std::fs::remove_file(&path).map_err(|e| format!("{slug}: {e}"))?;
    renumber(catalog_dir, applied(catalog_dir))
}

/// Apply a patch, laid over the others (it wins over them), following
/// its updates.
pub fn apply(catalog_dir: &Path, slug: &str, text: &str, source: &str) -> Result<Applied, String> {
    let patch = parse(text)?;
    let all = applied(catalog_dir);
    if all.iter().any(|a| a.slug == slug) {
        return Err(format!("\"{}\" is already applied", patch.name));
    }
    let order = all.iter().map(|a| a.order).max().map_or(1, |o| o + 1);
    let applied = Applied { slug: slug.to_string(), patch, order, follow: true, source: source.to_string(), text: text.to_string() };
    write(catalog_dir, &applied)?;
    Ok(applied)
}

/// Move an applied patch `step` places — later wins. False when it
/// cannot move that way.
pub fn reorder(catalog_dir: &Path, slug: &str, step: isize) -> Result<bool, String> {
    let mut all = applied(catalog_dir);
    let Some(at) = all.iter().position(|a| a.slug == slug) else { return Err(format!("{slug} is not applied")) };
    let to = at as isize + step;
    if to < 0 || to as usize >= all.len() {
        return Ok(false);
    }
    let moved = all.remove(at);
    all.insert(to as usize, moved);
    renumber(catalog_dir, all)?;
    Ok(true)
}

/// Write each one's place again, 1 to n, where it changed.
fn renumber(catalog_dir: &Path, all: Vec<Applied>) -> Result<(), String> {
    for (i, mut applied) in all.into_iter().enumerate() {
        let order = i as u32 + 1;
        if applied.order != order {
            applied.order = order;
            write(catalog_dir, &applied)?;
        }
    }
    Ok(())
}

/// Follow a patch's updates, or pin it where it is.
pub fn set_follow(catalog_dir: &Path, slug: &str, follow: bool) -> Result<(), String> {
    let mut applied = applied(catalog_dir).into_iter().find(|a| a.slug == slug).ok_or_else(|| format!("{slug} is not applied"))?;
    applied.follow = follow;
    write(catalog_dir, &applied)
}

/// Take a newer version of an applied patch, its state kept.
pub fn take(catalog_dir: &Path, slug: &str, text: &str) -> Result<(), String> {
    let mut applied = applied(catalog_dir).into_iter().find(|a| a.slug == slug).ok_or_else(|| format!("{slug} is not applied"))?;
    applied.patch = parse(text)?;
    applied.text = text.to_string();
    write(catalog_dir, &applied)
}

/// The followed official patches take the version the catalog carries
/// when it is newer (0067, 8) — what an update of the reference brought.
/// The slugs that moved.
pub fn follow_official(catalog_dir: &Path) -> Vec<String> {
    let official = official(catalog_dir);
    let mut moved = Vec::new();
    for applied in applied(catalog_dir) {
        if !applied.follow || !applied.official() {
            continue;
        }
        if let Some((_, patch, text)) = official.iter().find(|(slug, ..)| *slug == applied.slug) {
            if patch.version > applied.patch.version && take(catalog_dir, &applied.slug, text).is_ok() {
                moved.push(applied.slug.clone());
            }
        }
    }
    moved
}

/// A patch at an address: its text, or why not.
pub fn fetch(address: &str) -> Result<String, String> {
    if !address.starts_with("https://") && !address.starts_with("http://") {
        return Err(format!("{address}: not a web address"));
    }
    let text = ureq::get(address)
        .set("User-Agent", crate::generate::AGENT)
        .call()
        .map_err(|e| match e {
            ureq::Error::Status(404, _) => format!("{address}: no patch there any more"),
            other => format!("{address}: {other}"),
        })?
        .into_string()
        .map_err(|e| format!("{address}: {e}"))?;
    parse(&text).map(|_| text)
}

/// The slug a patch at an address is kept under: its file's name, else
/// its own name's.
pub fn slug_of(address: &str, patch: &Patch) -> String {
    let file = address.split(['?', '#']).next().unwrap_or("").rsplit('/').next().unwrap_or("");
    let stem = file.strip_suffix(".toml").unwrap_or(file);
    let slug = crate::generate::slugify(stem);
    if slug.is_empty() { crate::generate::slugify(&patch.name) } else { slug }
}

/// Lay one patch over the catalog: each link replaces what the cards say
/// of the pair, or takes it away. A link to an artist with no card is
/// left aside (0070: an unofficial patch brings no cards yet).
pub fn weave(catalog: &mut crate::catalog::Catalog, patch: &Patch) {
    for link in &patch.links {
        if !catalog.cards.contains_key(&link.from) || !catalog.cards.contains_key(&link.to) {
            continue;
        }
        for (x, y) in [(&link.from, &link.to), (&link.to, &link.from)] {
            if let Some(card) = catalog.cards.get_mut(x) {
                card.links.retain(|l| l.to != *y);
            }
        }
        if link.removed {
            continue;
        }
        let Some(card) = catalog.cards.get_mut(&link.from) else { continue };
        card.links.push(crate::catalog::Link {
            to: link.to.clone(),
            kind: link.how.clone().unwrap_or_else(|| KIND.to_string()),
            note: (!link.why.is_empty()).then(|| link.why.join(" · ")),
            proximity: link.strength.map(|s| s.clamp(1, 5)),
            mine: false,
            patch: Some(patch.name.clone()),
        });
    }
}

/// Two computers changed the same applied patch: the newer version wins
/// whole, its state with it; at the same version, mine.
pub fn merge(ours: &str, theirs: &str) -> String {
    let version = |text: &str| parse(text).map(|p| p.version).unwrap_or(0);
    if version(theirs) > version(ours) { theirs.to_string() } else { ours.to_string() }
}

// --- looking inside, against my catalog (0067; the mockup "App · a patch,
// looked inside before applying") ---------------------------------------

/// An artist of a patch, against my catalog.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Standing {
    /// Part of my forkstify (0053).
    Added,
    /// A card nobody decided on yet: it comes in as such.
    ToDiscover,
    /// Out of my forkstify (0052): its links stay out of my journeys.
    Excluded,
    /// No card here: its links are left aside.
    NoCard,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct InsideArtist {
    pub slug: String,
    pub name: String,
    pub standing: Standing,
    /// A cover of theirs, standing in for a portrait on the patch's map.
    pub cover: Option<String>,
}

/// What a link of the patch does to my catalog.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Change {
    /// A link I do not have.
    Added,
    /// A link I have, at another strength: what it was.
    Strength { was: u8 },
    /// A link I have, taken away.
    Removed,
    /// A link I have as it says.
    Same,
    /// A link I wrote myself: the patch does not touch it.
    YoursStays,
    /// An end has no card here: left aside.
    Aside,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct InsideLink {
    pub from: String,
    pub to: String,
    pub from_name: String,
    pub to_name: String,
    pub strength: Option<u8>,
    pub how: Option<String>,
    pub why: Vec<String>,
    pub change: Change,
}

/// A patch looked inside, before or after applying it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Inside {
    pub slug: String,
    pub name: String,
    pub kind: String,
    pub by: String,
    pub version: u32,
    pub description: String,
    /// The address it comes from; `None`: the reference's own.
    pub address: Option<String>,
    /// Applied: followed (`true`) or pinned (`false`).
    pub applied: Option<bool>,
    /// A newer version than the one applied, when one is known.
    pub newer: Option<u32>,
    pub artists: Vec<InsideArtist>,
    pub links: Vec<InsideLink>,
}

/// Compare a patch with `catalog` — my catalog as it would be without it,
/// my own layer laid — and `learned`, for whose links are mine and which
/// artists are added.
pub fn inside(slug: &str, patch: &Patch, catalog: &crate::catalog::Catalog, learned: &crate::learned::Learned) -> Inside {
    let name_of = |slug: &str| catalog.cards.get(slug).map_or_else(|| crate::generate::pretty(slug), |c| c.name.clone());
    let mut artists: Vec<InsideArtist> = patch
        .artists
        .keys()
        .map(|slug| {
            let name = name_of(slug);
            let standing = if !catalog.cards.contains_key(slug) {
                Standing::NoCard
            } else if learned.is_excluded(slug) {
                Standing::Excluded
            } else if learned.is_added(slug, &name) {
                Standing::Added
            } else {
                Standing::ToDiscover
            };
            InsideArtist { slug: slug.clone(), name, standing, cover: None }
        })
        .collect();
    // the new ones first, then a to z (the mockup)
    artists.sort_by(|a, b| (a.standing == Standing::Added).cmp(&(b.standing == Standing::Added)).then(a.name.cmp(&b.name)));

    let links = patch
        .links
        .iter()
        .map(|link| {
            let change = if !catalog.cards.contains_key(&link.from) || !catalog.cards.contains_key(&link.to) {
                Change::Aside
            } else if learned.link_between(&link.from, &link.to).is_some() {
                Change::YoursStays
            } else {
                match strength_between(catalog, &link.from, &link.to) {
                    None if link.removed => Change::Same,
                    None => Change::Added,
                    Some(_) if link.removed => Change::Removed,
                    Some(was) if Some(was) == link.strength => Change::Same,
                    Some(was) => Change::Strength { was },
                }
            };
            InsideLink {
                from: link.from.clone(),
                to: link.to.clone(),
                from_name: name_of(&link.from),
                to_name: name_of(&link.to),
                strength: link.strength,
                how: link.how.clone(),
                why: link.why.clone(),
                change,
            }
        })
        .collect();

    Inside {
        slug: slug.to_string(),
        name: patch.name.clone(),
        kind: patch.kind.clone(),
        by: patch.by.clone(),
        version: patch.version,
        description: patch.description.clone(),
        address: None,
        applied: None,
        newer: None,
        artists,
        links,
    }
}

/// The strongest link the catalog holds between the two, either way.
fn strength_between(catalog: &crate::catalog::Catalog, a: &str, b: &str) -> Option<u8> {
    [(a, b), (b, a)]
        .iter()
        .filter_map(|(x, y)| catalog.cards.get(*x).map(|card| card.links.iter().filter(|l| l.to == *y).map(|l| catalog.proximity(l)).max()))
        .flatten()
        .max()
}

// --- the patches page, and the session's gestures ----------------------

/// A patch as the patches page lists it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct PatchRow {
    pub slug: String,
    pub name: String,
    pub kind: String,
    pub by: String,
    pub version: u32,
    pub description: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub artists: usize,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub links: usize,
    /// Its artists not yet part of my forkstify: to discover, or with no
    /// card.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub new_artists: usize,
    /// Applied: its place, followed or pinned, its address.
    pub applied: Option<AppliedRow>,
    /// The reference carries a newer version than the one applied.
    pub newer: Option<u32>,
    /// Applied from the reference, which no longer carries it: frozen as
    /// I have it (0067, 9).
    pub gone: bool,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AppliedRow {
    /// 1 is laid first; a higher one wins.
    pub order: u32,
    pub follow: bool,
    /// The address it was taken from; `None`: the reference's own.
    pub address: Option<String>,
}

/// The patches page: the official ones, then mine in their order.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Patches {
    /// The reference's patches, applied or not, by name.
    pub official: Vec<PatchRow>,
    /// The applied ones, the first laid first — the official ones among
    /// them too.
    pub applied: Vec<PatchRow>,
}

impl crate::session::Session {
    fn patch_row(&self, slug: &str, patch: &Patch, applied: Option<&Applied>, official: Option<&Patch>) -> PatchRow {
        let new_artists = patch
            .artists
            .keys()
            .filter(|slug| match self.catalog.cards.get(*slug) {
                Some(card) => !self.learned.is_added(slug, &card.name),
                None => true,
            })
            .count();
        PatchRow {
            slug: slug.to_string(),
            name: patch.name.clone(),
            kind: patch.kind.clone(),
            by: patch.by.clone(),
            version: patch.version,
            description: patch.description.clone(),
            artists: patch.artists.len(),
            links: patch.links.len(),
            new_artists,
            applied: applied.map(|a| AppliedRow { order: a.order, follow: a.follow, address: (!a.official()).then(|| a.source.clone()) }),
            newer: applied.zip(official).filter(|(a, o)| o.version > a.patch.version).map(|(_, o)| o.version),
            gone: applied.is_some_and(|a| a.official() && official.is_none()),
        }
    }

    /// `Question::Patches`.
    pub fn patches_page(&self) -> Patches {
        let official = official(&self.catalog_dir);
        let find = |slug: &str| self.learned.patches().iter().find(|a| a.slug == slug && a.official());
        let mut rows: Vec<PatchRow> = official.iter().map(|(slug, patch, _)| self.patch_row(slug, patch, find(slug), Some(patch))).collect();
        rows.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        let applied = self
            .learned
            .patches()
            .iter()
            .map(|a| {
                let fresh = a.official().then(|| official.iter().find(|(slug, ..)| *slug == a.slug).map(|(_, p, _)| p)).flatten();
                self.patch_row(&a.slug, &a.patch, Some(a), fresh)
            })
            .collect();
        Patches { official: rows, applied }
    }

    /// Its artists' covers, from their harvested tracks.
    fn with_covers(&self, mut inside: Inside) -> Inside {
        for artist in &mut inside.artists {
            artist.cover = self.artist_cover(&artist.slug);
        }
        inside
    }

    /// `Question::Patch`: an applied one, against my catalog without it;
    /// else an official one.
    pub fn patch_inside(&self, slug: &str) -> Option<Inside> {
        self.patch_inside_bare(slug).map(|inside| self.with_covers(inside))
    }

    fn patch_inside_bare(&self, slug: &str) -> Option<Inside> {
        let official = official(&self.catalog_dir).into_iter().find(|(s, ..)| s == slug).map(|(_, p, _)| p);
        if let Some(applied) = self.learned.patches().iter().find(|a| a.slug == slug) {
            let mut catalog = crate::catalog::Catalog::load(&self.catalog_dir).ok()?;
            self.learned.weave_except(&mut catalog, Some(slug));
            let mut inside = inside(slug, &applied.patch, &catalog, &self.learned);
            inside.address = (!applied.official()).then(|| applied.source.clone());
            inside.applied = Some(applied.follow);
            inside.newer = official.filter(|o| applied.official() && o.version > applied.patch.version).map(|o| o.version);
            return Some(inside);
        }
        official.map(|patch| inside(slug, &patch, &self.catalog, &self.learned))
    }

    /// `Question::PatchAt`.
    pub fn patch_at(&self, address: &str) -> crate::screens::Reply {
        use crate::screens::Reply;
        match self.patches_fetched.get(address) {
            None => Reply::NoPatch { why: None, loading: self.patches_fetching.contains(address) },
            Some(Err(why)) => Reply::NoPatch { why: Some(why.clone()), loading: false },
            Some(Ok(text)) => match parse(text) {
                Ok(patch) => {
                    let slug = slug_of(address, &patch);
                    let mut inside = inside(&slug, &patch, &self.catalog, &self.learned);
                    inside.address = Some(address.to_string());
                    Reply::Patch(self.with_covers(inside))
                }
                Err(why) => Reply::NoPatch { why: Some(why), loading: false },
            },
        }
    }

    fn fetch_patch(&mut self, address: String, take: Option<String>) {
        self.patches_fetching.insert(address.clone());
        let tx = self.jobs_tx.clone();
        tokio::task::spawn_local(async move {
            let asked = address.clone();
            let result = tokio::task::spawn_blocking(move || fetch(&asked)).await.unwrap_or_else(|e| Err(format!("interrupted ({e})")));
            let _ = tx.send(crate::session::Job::PatchFetched { address, take, result });
        });
    }

    /// `Command::LookAtPatch`.
    pub fn look_at_patch(&mut self, address: String) {
        let address = address.trim().to_string();
        if !self.patches_fetching.contains(&address) {
            self.fetch_patch(address, None);
        }
    }

    /// A fetch came back.
    pub fn patch_fetched(&mut self, address: String, update: Option<String>, result: Result<String, String>) -> Option<crate::session::Answer> {
        self.patches_fetching.remove(&address);
        if let Some(slug) = update {
            match result.and_then(|text| parse(&text).map(|p| (p, text))) {
                Ok((patch, text)) => {
                    let had = self.learned.patches().iter().find(|a| a.slug == slug).map_or(0, |a| a.patch.version);
                    if patch.version <= had {
                        self.tell(crate::notice::Notice::PatchLatest { name: patch.name });
                    } else if let Err(why) = take(&self.catalog_dir, &slug, &text) {
                        self.tell(crate::notice::Notice::Failed { why });
                    } else {
                        self.tell(crate::notice::Notice::PatchUpdated { name: patch.name, version: patch.version });
                        self.patches_changed();
                    }
                }
                Err(why) => self.tell(crate::notice::Notice::Failed { why }),
            }
            return Some(crate::session::Answer::Patches);
        }
        self.patches_fetched.insert(address.clone(), result);
        Some(crate::session::Answer::PatchFetched { address })
    }

    /// The applied patches moved on disk: read them again, and weave the
    /// catalog again.
    fn patches_changed(&mut self) {
        self.learned.reload_patches();
        if let Err(why) = self.reload_catalog() {
            self.tell(crate::notice::Notice::CatalogNotReloaded { why });
        }
    }

    fn applied_done(&mut self, applied: &Applied) {
        let aside = applied
            .patch
            .links
            .iter()
            .filter(|l| !self.catalog.cards.contains_key(&l.from) || !self.catalog.cards.contains_key(&l.to))
            .count();
        self.tell(crate::notice::Notice::PatchApplied { name: applied.patch.name.clone(), aside });
        self.patches_changed();
    }

    /// `Command::ApplyPatch`: an official one.
    pub fn apply_patch(&mut self, slug: &str) -> bool {
        let Some((_, _, text)) = official(&self.catalog_dir).into_iter().find(|(s, ..)| s == slug) else {
            self.tell(crate::notice::Notice::Failed { why: format!("no patch {slug} in the catalog") });
            return false;
        };
        match apply(&self.catalog_dir, slug, &text, REFERENCE) {
            Ok(applied) => {
                self.applied_done(&applied);
                true
            }
            Err(why) => {
                self.tell(crate::notice::Notice::Failed { why });
                false
            }
        }
    }

    /// `Command::ApplyPatchAt`: the one fetched, every artist of it with
    /// a card here (0070).
    pub fn apply_patch_at(&mut self, address: &str) -> bool {
        let Some(Ok(text)) = self.patches_fetched.get(address).cloned() else {
            self.tell(crate::notice::Notice::Failed { why: format!("{address}: not fetched yet — look inside first") });
            return false;
        };
        let patch = match parse(&text) {
            Ok(patch) => patch,
            Err(why) => {
                self.tell(crate::notice::Notice::Failed { why });
                return false;
            }
        };
        let missing: Vec<String> =
            patch.artists.keys().filter(|s| !self.catalog.cards.contains_key(*s)).map(|s| crate::generate::pretty(s)).collect();
        if !missing.is_empty() {
            self.tell(crate::notice::Notice::PatchMissingCards { name: patch.name, missing });
            return false;
        }
        let mut slug = slug_of(address, &patch);
        // an official patch of that slug keeps its name
        if official(&self.catalog_dir).iter().any(|(s, ..)| *s == slug) {
            slug = format!("{slug}-elsewhere");
        }
        match apply(&self.catalog_dir, &slug, &text, address) {
            Ok(applied) => {
                self.applied_done(&applied);
                true
            }
            Err(why) => {
                self.tell(crate::notice::Notice::Failed { why });
                false
            }
        }
    }

    fn applied_named(&self, slug: &str) -> Option<String> {
        self.learned.patches().iter().find(|a| a.slug == slug).map(|a| a.patch.name.clone())
    }

    /// `Command::RemovePatch`.
    pub fn remove_patch(&mut self, slug: &str) -> bool {
        let Some(name) = self.applied_named(slug) else { return false };
        match remove(&self.catalog_dir, slug) {
            Ok(()) => {
                self.tell(crate::notice::Notice::PatchRemoved { name });
                self.patches_changed();
                true
            }
            Err(why) => {
                self.tell(crate::notice::Notice::Failed { why });
                false
            }
        }
    }

    /// `Command::MovePatch`.
    pub fn move_patch(&mut self, slug: &str, step: isize) -> bool {
        match reorder(&self.catalog_dir, slug, step) {
            Ok(true) => {
                self.patches_changed();
                true
            }
            Ok(false) => false,
            Err(why) => {
                self.tell(crate::notice::Notice::Failed { why });
                false
            }
        }
    }

    /// `Command::FollowPatch`: pinned, it stays at its version; followed
    /// again, an official one takes the newer version at once.
    pub fn follow_patch(&mut self, slug: &str, follow: bool) -> bool {
        if let Err(why) = set_follow(&self.catalog_dir, slug, follow) {
            self.tell(crate::notice::Notice::Failed { why });
            return false;
        }
        if follow && !follow_official(&self.catalog_dir).is_empty() {
            self.patches_changed();
        } else {
            self.learned.reload_patches();
        }
        true
    }

    /// `Command::UpdatePatch`: to the latest version, pinned or not.
    pub fn update_patch(&mut self, slug: &str) -> bool {
        let Some(applied) = self.learned.patches().iter().find(|a| a.slug == slug).cloned() else { return false };
        if !applied.official() {
            self.fetch_patch(applied.source.clone(), Some(slug.to_string()));
            return true;
        }
        match official(&self.catalog_dir).into_iter().find(|(s, ..)| s == slug) {
            Some((_, patch, text)) if patch.version > applied.patch.version => match take(&self.catalog_dir, slug, &text) {
                Ok(()) => {
                    self.tell(crate::notice::Notice::PatchUpdated { name: patch.name, version: patch.version });
                    self.patches_changed();
                    true
                }
                Err(why) => {
                    self.tell(crate::notice::Notice::Failed { why });
                    false
                }
            },
            _ => {
                self.tell(crate::notice::Notice::PatchLatest { name: applied.patch.name });
                false
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub const PATCH: &str = r#"format = 1
name = "After Bristol"
kind = "style"
by = "forkstify"
version = 1
description = "Trip-hop."

[artists]
massive-attack = "10adbe5e-a2c0-4bf3-8249-2b4cbf6e6ca8"
portishead = "8f6bd1e4-fbe1-4f50-aa9b-94c450ec0f11"
tricky = "5bf64d94-efd9-4334-96fd-e6197b0b02b8"

[[links]]
from = "tricky"
to = "massive-attack"
strength = 5
how = "member"
why = ["Blue Lines, then his own way"]

[[links]]
from = "portishead"
to = "massive-attack"
removed = true

[[links]]
from = "tricky"
to = "nobody"
strength = 3
"#;

    fn dir(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("forkstify-patch-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        root
    }

    #[test]
    fn a_patch_reads_and_keeps_its_sound_links() {
        let patch = parse(PATCH).unwrap();
        assert_eq!(patch.version, 1);
        assert_eq!(patch.artists.len(), 3);
        // the link to an artist outside [artists] is left out
        assert_eq!(patch.links.len(), 2);
        assert!(patch.links[1].removed);
        assert!(parse("format = 2\n").is_err());
    }

    #[test]
    fn an_applied_file_keeps_its_copy_and_its_state() {
        let applied = Applied { slug: "after-bristol".into(), patch: parse(PATCH).unwrap(), order: 2, follow: false, source: REFERENCE.into(), text: PATCH.into() };
        let file = applied.to_file();
        assert!(file.ends_with("[applied]\norder = 2\nfollow = false\nsource = \"reference\"\n"), "{file}");
        let back = Applied::from_file("after-bristol", &file).unwrap();
        assert_eq!(back, applied);
    }

    #[test]
    fn apply_reorder_follow_and_remove() {
        let root = dir("apply");
        let second = PATCH.replace("After Bristol", "Second").replace("version = 1", "version = 4");
        apply(&root, "after-bristol", PATCH, REFERENCE).unwrap();
        apply(&root, "second", &second, "https://example.org/second.toml").unwrap();
        assert!(apply(&root, "second", &second, REFERENCE).is_err(), "applied twice");
        let order = |root: &Path| applied(root).iter().map(|a| a.slug.clone()).collect::<Vec<_>>();
        assert_eq!(order(&root), ["after-bristol", "second"]);
        assert!(reorder(&root, "second", -1).unwrap());
        assert_eq!(order(&root), ["second", "after-bristol"]);
        assert!(!reorder(&root, "second", -1).unwrap(), "already first");
        set_follow(&root, "second", false).unwrap();
        let second = applied(&root).into_iter().find(|a| a.slug == "second").unwrap();
        assert!(!second.follow);
        assert_eq!(second.source, "https://example.org/second.toml");
        remove(&root, "second").unwrap();
        let left = applied(&root);
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].order, 1);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_followed_official_patch_takes_the_newer_version() {
        let root = dir("follow");
        apply(&root, "after-bristol", PATCH, REFERENCE).unwrap();
        std::fs::create_dir_all(root.join("patches")).unwrap();
        std::fs::write(root.join("patches/after-bristol.toml"), PATCH.replace("version = 1", "version = 2")).unwrap();
        assert_eq!(follow_official(&root), ["after-bristol"]);
        assert_eq!(applied(&root)[0].patch.version, 2);
        // pinned, it stays
        set_follow(&root, "after-bristol", false).unwrap();
        std::fs::write(root.join("patches/after-bristol.toml"), PATCH.replace("version = 1", "version = 3")).unwrap();
        assert!(follow_official(&root).is_empty());
        assert_eq!(applied(&root)[0].patch.version, 2);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_newer_version_wins_between_computers() {
        let newer = PATCH.replace("version = 1", "version = 2");
        assert_eq!(merge(PATCH, &newer), newer);
        assert_eq!(merge(&newer, PATCH), newer);
        assert_eq!(merge(PATCH, &PATCH.replace("Trip-hop.", "Other.")), PATCH, "same version: mine");
    }

    #[test]
    fn an_address_names_the_slug() {
        let patch = parse(PATCH).unwrap();
        assert_eq!(slug_of("https://example.org/p/my-patch.toml?raw=1", &patch), "my-patch");
        assert_eq!(slug_of("https://example.org/", &patch), "after-bristol");
    }
}

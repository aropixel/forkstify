//! **`forkstify qualify`** (0086): the agent that qualifies the reference's
//! cards — genres, top tracks, links — by a pull request the maintainer
//! reviews.
//!
//! Claude Code is asked with no tool (`suggest::ask_claude`), five cards at a
//! time: MusicBrainz's facts of each card, its records and track titles,
//! and MusicBrainz's genre vocabulary (CC0). **Nothing from Deezer** — its
//! terms forbid feeding its content to an AI (0085) — **and no list of the
//! catalog's artists**: the links are named freely, so they are not drawn
//! towards the maintainer's own cards and taste (Joel, 2026-12-22).
//!
//! Every answer is checked by code before a line is written: a genre
//! outside the vocabulary, a top outside the card's titles, a malformed
//! link are dropped, and said in the pull request. A link's artist is
//! resolved to a card by its name; one without a card is written at once
//! under the slug it will have (0086 §6) and goes to the widening list.
//!
//! The cards are read from the reference's branch and committed in memory
//! on a branch of their own (`git::commit_files_on`): the working tree,
//! and what is mine in it, are never touched.

use crate::catalog::{genre_tags, Card};
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

/// Cards per call: measured on 2026-12-22, five keep the agent's attention
/// on each (ten made it cautious), the vocabulary paid once per five.
pub const BATCH: usize = 5;

/// Cards per pass, when not said: one pull request a reviewer reads at once.
pub const PASS: usize = 25;

/// The model: Sonnet invented tops and broke the rules in the trials.
const MODEL: &str = "opus";

/// What the agent may call a link: a reading, never a fact.
const KINDS: [&str; 3] = ["similar", "scene", "influence"];

/// MusicBrainz's relations (`generate::relation_kind`): facts, kept as
/// they are, never the agent's.
const FACTS: [&str; 3] = ["member", "collab", "family"];

/// At most so many titles of a discography go into the prompt.
const TITLES: usize = 200;

/// At most so many records listed.
const RECORDS: usize = 80;

pub struct Options {
    /// Every card, not only the raw ones — the first pass (0086 §2).
    pub all: bool,
    /// These cards only, whatever their state.
    pub only: Vec<String>,
    pub limit: usize,
    /// Passes of `limit` cards run one after the other on one branch:
    /// one pull request, one comment a pass (Joel, 2026-12-22 — separate
    /// pull requests would clash in `vectors.jsonl`).
    pub passes: usize,
    /// Asked and checked, a report written, nothing committed nor sent.
    pub dry_run: bool,
}

const INSTRUCTIONS: &str = "You qualify artist cards of forkstify's reference catalog, a public-domain (CC0) music catalog. Give one answer per ARTIST below, with its slug.

Answer from what you know about each artist. If you do not know one, say so (known = \"no\") and leave its lists empty: an empty field is better than a guess.

For each artist give:
- genres: 1 to 4 names chosen ONLY from the GENRES list, spelled exactly as there, most characteristic first.
- tops: 5 to 10 of the artist's best-known songs, chosen ONLY from that artist's TITLES, spelled exactly as there. None if its list is empty. Prefer the original songs; say in the note when a top is a cover.
- links: up to 8 artists, from anywhere in music, the closest to this one first — the artists a knowledgeable listener would name, whoever they are. name: the artist's name as MusicBrainz would spell it; country: its ISO 3166 code, to tell homonyms apart. Aim for 3 to 6 when the artist has clear kin, but never pad the list: a weak link is worse than none. type: similar (same kind of music), scene (same country or city and same era, a shared scene), or influence (one shaped the other). strength: 3 (a family or a scene) to 5 (almost the same universe); nothing weaker. why: one short sentence a listener would understand.
- relations: the artists bound to this one by a fact rather than by music — a member, the artist's own band or project, a family tie — with how, in a few words. They are not links: never put them in links. Do not repeat the MusicBrainz relations already listed.
- note: one sentence on anything doubtful, or empty.";

const SCHEMA: &str = r#"{"type":"object","additionalProperties":false,"required":["cards"],"properties":{"cards":{"type":"array","items":{"type":"object","additionalProperties":false,"required":["slug","known","genres","tops","links","relations","note"],"properties":{"slug":{"type":"string"},"known":{"enum":["well","somewhat","barely","no"]},"genres":{"type":"array","maxItems":4,"items":{"type":"string"}},"tops":{"type":"array","maxItems":10,"items":{"type":"string"}},"links":{"type":"array","maxItems":8,"items":{"type":"object","additionalProperties":false,"required":["name","country","type","strength","why"],"properties":{"name":{"type":"string"},"country":{"type":"string"},"type":{"enum":["similar","scene","influence"]},"strength":{"type":"integer","minimum":3,"maximum":5},"why":{"type":"string"}}}},"relations":{"type":"array","items":{"type":"object","additionalProperties":false,"required":["name","how"],"properties":{"name":{"type":"string"},"how":{"type":"string"}}}},"note":{"type":"string"}}}}}}"#;

#[derive(Deserialize)]
struct Answer {
    cards: Vec<CardAnswer>,
}

#[derive(Deserialize, Clone)]
struct CardAnswer {
    slug: String,
    known: String,
    #[serde(default)]
    genres: Vec<String>,
    #[serde(default)]
    tops: Vec<String>,
    #[serde(default)]
    links: Vec<LinkAnswer>,
    #[serde(default)]
    relations: Vec<RelationAnswer>,
    #[serde(default)]
    note: String,
}

#[derive(Deserialize, Clone)]
struct LinkAnswer {
    name: String,
    #[serde(default)]
    country: String,
    #[serde(rename = "type")]
    kind: String,
    strength: u8,
    #[serde(default)]
    why: String,
}

#[derive(Deserialize, Clone)]
struct RelationAnswer {
    name: String,
    #[serde(default)]
    how: String,
}

/// A link that passed the check: towards `to`, a card or the slug its
/// card will have.
#[derive(Debug, Clone, PartialEq)]
struct Checked {
    name: String,
    country: String,
    kind: String,
    strength: u8,
    why: String,
    to: String,
    has_card: bool,
}

/// One card's answer, checked, and the card it makes.
struct Qualified {
    slug: String,
    name: String,
    known: String,
    genres: Vec<String>,
    tops: Vec<String>,
    links: Vec<Checked>,
    relations: Vec<String>,
    dropped: Vec<String>,
    note: String,
    /// The card's new text.
    text: String,
}

// --- the vocabulary ---

fn vocabulary_path() -> PathBuf {
    crate::profile::shared_cache().join("musicbrainz-genres.txt")
}

/// MusicBrainz's genre names (CC0, `genre/all`), kept a month in the
/// shared cache.
fn vocabulary() -> Result<Vec<String>, String> {
    let path = vocabulary_path();
    let fresh = std::fs::metadata(&path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|at| at.elapsed().ok())
        .is_some_and(|age| age.as_secs() < 30 * 86_400);
    if !fresh {
        match fetch_vocabulary() {
            Ok(text) => {
                let _ = std::fs::write(&path, &text);
            }
            // an old list serves better than none
            Err(why) if !path.exists() => return Err(why),
            Err(_) => {}
        }
    }
    let text = std::fs::read_to_string(&path).map_err(|e| format!("the genre list does not read ({e})"))?;
    Ok(text.lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect())
}

fn fetch_vocabulary() -> Result<String, String> {
    for attempt in 1..=6u64 {
        match ureq::get("https://musicbrainz.org/ws/2/genre/all?fmt=txt").set("User-Agent", crate::generate::AGENT).call() {
            Ok(response) => {
                let text = response.into_string().map_err(|e| e.to_string())?;
                if text.lines().count() > 100 {
                    return Ok(text);
                }
                return Err("MusicBrainz's genre list came back nearly empty".to_string());
            }
            Err(ureq::Error::Status(503 | 429, _)) => std::thread::sleep(std::time::Duration::from_secs(5 * attempt)),
            Err(e) => return Err(format!("MusicBrainz's genre list could not be read ({e})")),
        }
    }
    Err("MusicBrainz is busy — try again in a moment".to_string())
}

// --- which cards ---

/// A card born raw (0085): no genre, or no top, or no link but
/// MusicBrainz's relations.
fn is_raw(card: &Card) -> bool {
    genre_tags(&card.tags).next().is_none() || card.tops.is_empty() || card.links.iter().all(|l| FACTS.contains(&l.kind.as_str()))
}

fn done_path() -> PathBuf {
    crate::config::state_dir().join("qualified.json")
}

/// The cards qualified on this machine, and when: a pass over `--all`
/// takes the next ones while the last pull request waits.
fn done() -> BTreeMap<String, String> {
    std::fs::read_to_string(done_path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn save_done(done: &BTreeMap<String, String>) {
    if let Ok(text) = serde_json::to_string_pretty(done) {
        let _ = std::fs::write(done_path(), text);
    }
}

fn choose(cards: &BTreeMap<String, (Card, String)>, options: &Options, done: &BTreeMap<String, String>) -> Vec<String> {
    let chosen: Vec<String> = if !options.only.is_empty() {
        options.only.iter().filter(|s| cards.contains_key(*s)).cloned().collect()
    } else {
        cards
            .iter()
            .filter(|(slug, (card, _))| !done.contains_key(*slug) && (options.all || is_raw(card)))
            .map(|(slug, _)| slug.clone())
            .collect()
    };
    chosen.into_iter().take(options.limit * options.passes.max(1)).collect()
}

// --- what is sent ---

fn fold(text: &str) -> String {
    crate::generate::fold_text(text)
}

/// The titles of a discography, the songs found on several records first
/// (a single and its album), then in order; each song once.
fn titles_of(releases: &[crate::releases::Release]) -> Vec<String> {
    let mut count: HashMap<String, (usize, usize, String)> = HashMap::new();
    let mut order = 0;
    for release in releases {
        for track in &release.tracks {
            let entry = count.entry(fold(&track.title)).or_insert_with(|| {
                order += 1;
                (0, order, track.title.clone())
            });
            entry.0 += 1;
        }
    }
    let mut titles: Vec<(usize, usize, String)> = count.into_values().collect();
    titles.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    titles.into_iter().take(TITLES).map(|(_, _, t)| t).collect()
}

/// One artist's part of the prompt: MusicBrainz's facts, nothing else.
fn section(slug: &str, card: &Card, cards: &BTreeMap<String, (Card, String)>, releases: &[crate::releases::Release], titles: &[String]) -> String {
    let mut lines = vec![format!("=== ARTIST slug={slug}: {}", card.name)];
    if let Some(mbid) = &card.mbid {
        lines.push(format!("MusicBrainz id: {mbid}"));
    }
    for (key, value) in [("begin", &card.begin), ("end", &card.end), ("origin", &card.origin)] {
        if let Some(value) = value {
            lines.push(format!("{key}: {value}"));
        }
    }
    let facts: Vec<String> = card
        .links
        .iter()
        .filter(|l| FACTS.contains(&l.kind.as_str()))
        .map(|l| {
            let name = cards.get(&l.to).map_or_else(|| crate::generate::pretty(&l.to), |(c, _)| c.name.clone());
            match &l.note {
                Some(note) => format!("- {} of {name} ({note})", l.kind),
                None => format!("- {} of {name}", l.kind),
            }
        })
        .collect();
    if !facts.is_empty() {
        lines.push("MusicBrainz relations:".to_string());
        lines.extend(facts);
    }
    lines.push("RECORDS:".to_string());
    if releases.is_empty() {
        lines.push("(none harvested)".to_string());
    }
    lines.extend(releases.iter().take(RECORDS).map(|r| format!("{} {}: {}", r.date.get(..4).unwrap_or("????"), r.kind, r.title)));
    lines.push("TITLES:".to_string());
    if titles.is_empty() {
        lines.push("(none)".to_string());
    }
    lines.extend(titles.iter().cloned());
    lines.join("\n")
}

fn prompt(vocabulary: &[String], sections: &[String]) -> String {
    format!(
        "GENRES (MusicBrainz's vocabulary): {}\n\n{INSTRUCTIONS}\n\n{}",
        vocabulary.join(", "),
        sections.join("\n\n")
    )
}

// --- the check ---

/// The catalog's artists by name: a card's name, folded, and its slug.
struct Names(HashMap<String, String>);

impl Names {
    fn of(cards: &BTreeMap<String, (Card, String)>) -> Names {
        let mut names = HashMap::new();
        for (slug, (card, _)) in cards {
            names.insert(fold(&card.name), slug.clone());
            names.entry(fold(&card.name).trim_start_matches("the ").to_string()).or_insert_with(|| slug.clone());
            names.entry(slug.replace('-', " ")).or_insert_with(|| slug.clone());
        }
        Names(names)
    }

    fn slug_of(&self, name: &str) -> Option<&String> {
        let key = fold(name);
        self.0.get(&key).or_else(|| self.0.get(key.trim_start_matches("the ")))
    }
}

/// What holds of an answer: its genres, tops, links and relations, and
/// what the check dropped, said for the reviewer.
type Kept = (Vec<String>, Vec<String>, Vec<Checked>, Vec<String>, Vec<String>);

fn check(answer: &CardAnswer, card: &Card, titles: &[String], vocabulary: &HashMap<String, String>, names: &Names) -> Kept {
    let mut dropped = Vec::new();
    let mut genres = Vec::new();
    for genre in &answer.genres {
        match vocabulary.get(&fold(genre)) {
            Some(name) if !genres.contains(name) => genres.push(name.clone()),
            Some(_) => {}
            None => dropped.push(format!("genre \"{genre}\": not in MusicBrainz's vocabulary")),
        }
    }
    let by_title: HashMap<String, &String> = titles.iter().map(|t| (fold(t), t)).collect();
    let mut tops: Vec<String> = Vec::new();
    for top in &answer.tops {
        match by_title.get(&fold(top)) {
            Some(title) if !tops.contains(title) => tops.push((*title).clone()),
            Some(_) => {}
            None => dropped.push(format!("top \"{top}\": not among the discography's titles")),
        }
    }
    let own = names.slug_of(&card.name).cloned();
    let mut links: Vec<Checked> = Vec::new();
    for link in &answer.links {
        let name = link.name.trim();
        if name.is_empty() || !KINDS.contains(&link.kind.as_str()) || !(3..=5).contains(&link.strength) {
            dropped.push(format!("link \"{name}\": malformed"));
            continue;
        }
        let found = names.slug_of(name).cloned();
        let to = found.clone().unwrap_or_else(|| crate::generate::slugify(name));
        if to.is_empty() || Some(&to) == own.as_ref() || links.iter().any(|l| l.to == to) {
            continue;
        }
        if card.links.iter().any(|l| l.to == to && FACTS.contains(&l.kind.as_str())) {
            dropped.push(format!("link \"{name}\": already a MusicBrainz relation"));
            continue;
        }
        links.push(Checked {
            name: name.to_string(),
            country: link.country.trim().to_uppercase(),
            kind: link.kind.clone(),
            strength: link.strength,
            why: link.why.trim().to_string(),
            to,
            has_card: found.is_some(),
        });
    }
    let relations = answer.relations.iter().map(|r| if r.how.is_empty() { r.name.clone() } else { format!("{} ({})", r.name, r.how) }).collect();
    (genres, tops, links, relations, dropped)
}

/// A link's artist the card names do not find, looked for on MusicBrainz:
/// its name, its sort name or an alias spelled as the agent wrote it, and
/// one of the MBIDs found is a card's — "Kanye West" is the card "Ye".
/// The answers are kept in the shared cache, a name asked once.
struct ByMbid {
    cards: HashMap<String, String>,
    asked: BTreeMap<String, Vec<String>>,
}

impl ByMbid {
    fn path() -> PathBuf {
        crate::profile::shared_cache().join("qualify-names.json")
    }

    fn of(cards: &BTreeMap<String, (Card, String)>) -> ByMbid {
        let asked = std::fs::read_to_string(Self::path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        let cards = cards.iter().filter_map(|(slug, (card, _))| card.mbid.clone().map(|m| (m, slug.clone()))).collect();
        ByMbid { cards, asked }
    }

    /// The card this name is, by MusicBrainz — `None` when none is, or
    /// MusicBrainz would not say (asked again next time).
    fn card_of(&mut self, name: &str) -> Option<String> {
        let key = fold(name);
        if !self.asked.contains_key(&key) {
            let found = crate::generate::mbids_among(name).ok()?;
            self.asked.insert(key.clone(), found);
            if let Ok(text) = serde_json::to_string_pretty(&self.asked) {
                let _ = std::fs::write(Self::path(), text);
            }
        }
        self.asked[&key].iter().find_map(|mbid| self.cards.get(mbid).cloned())
    }

    fn resolve(&mut self, links: &mut Vec<Checked>, own: &str) {
        for link in links.iter_mut().filter(|l| !l.has_card) {
            if let Some(slug) = self.card_of(&link.name) {
                link.to = slug;
                link.has_card = true;
            }
        }
        // two names for one card, or the card itself: once, and never itself
        let mut seen: Vec<String> = Vec::new();
        links.retain(|l| {
            let keep = l.to != own && !seen.contains(&l.to);
            seen.push(l.to.clone());
            keep
        });
    }
}

// --- the card written ---

fn quoted(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

/// The card's text with the array `key` replaced by `block` — one line
/// (`tags = [...]`) or several (`tops = [` … `]`) —, or `block` added at
/// the end when the card has none. An empty `block` takes the array out.
fn set_array(text: &str, key: &str, block: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let head = format!("{key} = [");
    let Some(start) = lines.iter().position(|l| l.starts_with(&head)) else {
        if block.is_empty() {
            return text.to_string();
        }
        return format!("{}\n\n{block}\n", text.trim_end());
    };
    let end = if lines[start].trim_end().ends_with(']') {
        start
    } else {
        (start + 1..lines.len()).find(|&i| lines[i].trim() == "]").unwrap_or(start)
    };
    let mut out: Vec<String> = lines[..start].iter().map(|l| l.to_string()).collect();
    if block.is_empty() {
        // the blank line before an array goes with it
        if out.last().is_some_and(|l| l.trim().is_empty()) {
            out.pop();
        }
    } else {
        out.extend(block.lines().map(String::from));
    }
    out.extend(lines[end + 1..].iter().map(|l| l.to_string()));
    let mut joined = out.join("\n");
    joined.push('\n');
    joined
}

fn tags_block(tags: &[String]) -> String {
    let quoted: Vec<String> = tags.iter().map(|t| quoted(t)).collect();
    format!("tags = [{}]", quoted.join(", "))
}

fn list_block(key: &str, lines: &[String]) -> String {
    if lines.is_empty() {
        return String::new();
    }
    format!("{key} = [\n{}\n]", lines.iter().map(|l| format!("  {l}")).collect::<Vec<_>>().join("\n"))
}

/// The card qualified: the agent's genres before its country and decade;
/// its tops when it gave some, the card's kept otherwise; its links in
/// place of the services' (0085) — MusicBrainz's relations and the links
/// a person wrote, with a note, are kept.
fn rewrite(text: &str, card: &Card, genres: &[String], tops: &[String], links: &[Checked]) -> String {
    let genres_before: Vec<&str> = genre_tags(&card.tags).collect();
    let context: Vec<String> = card.tags.iter().filter(|t| !genres_before.contains(&t.as_str())).cloned().collect();
    let mut tags: Vec<String> = genres.iter().map(|g| crate::generate::slugify(g)).collect();
    tags.extend(context);
    let mut text = set_array(text, "tags", &tags_block(&tags));
    if !tops.is_empty() {
        let lines: Vec<String> = tops.iter().map(|t| format!("{},", quoted(t))).collect();
        text = set_array(&text, "tops", &list_block("tops", &lines));
    }
    let mut lines: Vec<String> = card
        .links
        .iter()
        .filter(|l| FACTS.contains(&l.kind.as_str()) || l.note.is_some())
        .filter(|l| !links.iter().any(|n| n.to == l.to))
        .map(|l| crate::edit::link_line(&l.to, &l.kind, l.proximity, l.note.as_deref().unwrap_or("")))
        .collect();
    lines.extend(links.iter().map(|l| crate::edit::link_line(&l.to, &l.kind, Some(l.strength), &l.why)));
    set_array(&text, "links", &list_block("links", &lines))
}

// --- the report ---

fn report(q: &Qualified, card: &Card) -> String {
    let mut out = vec![format!("### {} (`{}`)", q.name, q.slug), String::new()];
    out.push(format!("Known: **{}**", q.known));
    out.push(String::new());
    let old_genres: Vec<&str> = genre_tags(&card.tags).collect();
    out.push(format!("- **Genres**: {} _(was: {})_", q.genres.join(", "), if old_genres.is_empty() { "none".to_string() } else { old_genres.join(", ") }));
    if q.tops.is_empty() {
        out.push("- **Tops**: kept as they were — no discography to choose from".to_string());
    } else {
        out.push(format!("- **Tops**: {}", q.tops.join(" · ")));
    }
    if q.links.is_empty() {
        out.push("- **Links**: none proposed".to_string());
    } else {
        out.push("- **Links**:".to_string());
        for l in &q.links {
            let card = if l.has_card { String::new() } else { " — _no card yet_".to_string() };
            out.push(format!("  - {} {} → **{}** ({}){card} — {}", l.kind, l.strength, l.name, l.country, l.why));
        }
    }
    let gone: Vec<&str> = card
        .links
        .iter()
        .filter(|l| !FACTS.contains(&l.kind.as_str()) && l.note.is_none() && !q.links.iter().any(|n| n.to == l.to))
        .map(|l| l.to.as_str())
        .collect();
    if !gone.is_empty() {
        out.push(format!("- **The services' links removed** (0085): {}", gone.join(", ")));
    }
    if !q.relations.is_empty() {
        out.push(format!("- **Relations seen** (not written — MusicBrainz's to give): {}", q.relations.join("; ")));
    }
    if !q.dropped.is_empty() {
        out.push(format!("- **Dropped by the check**: {}", q.dropped.join("; ")));
    }
    if !q.note.is_empty() {
        out.push(format!("- _Note_: {}", q.note));
    }
    out.join("\n")
}

/// The artists linked without a card, by how many cards name them.
fn widening(all: &[Qualified]) -> String {
    let mut named: BTreeMap<String, (String, String, Vec<String>)> = BTreeMap::new();
    for q in all {
        for l in q.links.iter().filter(|l| !l.has_card) {
            let entry = named.entry(l.to.clone()).or_insert_with(|| (l.name.clone(), l.country.clone(), Vec::new()));
            entry.2.push(q.name.clone());
        }
    }
    let mut rows: Vec<(String, (String, String, Vec<String>))> = named.into_iter().collect();
    rows.sort_by(|a, b| b.1 .2.len().cmp(&a.1 .2.len()).then(a.0.cmp(&b.0)));
    let mut out = vec!["| Artist | Country | Slug | Named by |".to_string(), "|---|---|---|---|".to_string()];
    out.extend(rows.into_iter().map(|(slug, (name, country, by))| format!("| {name} | {country} | `{slug}` | {} ({}) |", by.join(", "), by.len())));
    out.join("\n")
}

// --- the pass ---

/// `forkstify qualify [catalog] [--all] [--artist <slug>]… [--limit <n>]
/// [--dry-run]`: one pass, one pull request.
pub fn run(dir: &Path, options: &Options) -> Result<(), String> {
    crate::fork::fetch_reference(dir)?;
    let base = crate::fork::reference_base(dir)?;
    let mut cards: BTreeMap<String, (Card, String)> = BTreeMap::new();
    for path in crate::git::list(dir, &base, "cards") {
        let Some(slug) = path.strip_prefix("cards/").and_then(|p| p.strip_suffix(".toml")) else { continue };
        let Some(text) = crate::git::show(dir, &base, &path) else { continue };
        match toml::from_str::<Card>(&text) {
            Ok(card) => {
                cards.insert(slug.to_string(), (card, text));
            }
            Err(e) => println!("  ~ {slug}: does not read ({e})"),
        }
    }
    let mut done = done();
    let chosen = choose(&cards, options, &done);
    for wanted in &options.only {
        if !cards.contains_key(wanted) {
            println!("  ⏹ {wanted}: no such card in the reference");
        }
    }
    if chosen.is_empty() {
        println!("Nothing to qualify.");
        return Ok(());
    }
    println!("{} card(s) to qualify, {} at a time, with Claude ({MODEL})", chosen.len(), BATCH);
    let vocabulary = vocabulary()?;
    let by_fold: HashMap<String, String> = vocabulary.iter().map(|g| (fold(g), g.clone())).collect();
    let names = Names::of(&cards);
    let mut by_mbid = ByMbid::of(&cards);
    let stamp = chrono_stamp();
    let branch = format!("qualify/{stamp}");
    let mut tip = base.clone();
    let mut index = crate::git::show(dir, &base, "vectors/vectors.jsonl").unwrap_or_default();
    // every card as the branch has it: a card's vector text carries the
    // links of the cards pointing to it, so a qualified card's neighbours
    // move too
    let mut woven: HashMap<String, Card> = cards.iter().filter_map(|(s, (_, t))| toml::from_str(t).ok().map(|c| (s.clone(), c))).collect();
    let mut all: Vec<Qualified> = Vec::new();
    let mut stopped = None;
    let mut unknown: Vec<(String, String, String)> = Vec::new();

    for batch in chosen.chunks(BATCH) {
        let mut sections = Vec::new();
        let mut titles: HashMap<String, Vec<String>> = HashMap::new();
        for slug in batch {
            let releases = crate::git::show(dir, &base, &format!("discography/{slug}.toml")).and_then(|t| crate::releases::parse(&t)).unwrap_or_default();
            let t = titles_of(&releases);
            sections.push(section(slug, &cards[slug].0, &cards, &releases, &t));
            titles.insert(slug.clone(), t);
        }
        print!("  … {}", batch.join(", "));
        let answer = crate::suggest::ask_claude(&prompt(&vocabulary, &sections), SCHEMA, Some(MODEL))
            .and_then(|v| serde_json::from_value::<Answer>(v).map_err(|e| format!("the answer does not read ({e})")));
        let answer = match answer {
            Ok(a) => a,
            Err(why) => {
                println!();
                stopped = Some(why);
                break;
            }
        };
        println!();
        let mut batch_done = Vec::new();
        for slug in batch {
            let (card, text) = &cards[slug];
            let Some(a) = answer.cards.iter().find(|a| &a.slug == slug) else {
                println!("    ~ {slug}: no answer");
                continue;
            };
            if a.known == "no" {
                // an artist the agent does not know keeps its card as it is,
                // flagged for a person (Joel, 2026-12-22)
                println!("    ? {slug}: unknown to the agent — left as it was");
                unknown.push((slug.clone(), card.name.clone(), a.note.trim().to_string()));
                if !options.dry_run {
                    done.insert(slug.clone(), crate::learned::today_iso());
                }
                continue;
            }
            let (genres, tops, mut links, relations, dropped) = check(a, card, &titles[slug], &by_fold, &names);
            by_mbid.resolve(&mut links, slug);
            let new_text = rewrite(text, card, &genres, &tops, &links);
            if toml::from_str::<Card>(&new_text).is_err() {
                println!("    ⏹ {slug}: the card written does not read back — left out");
                continue;
            }
            println!(
                "    ✓ {slug}: {} genre(s), {} top(s), {} link(s) ({} without a card){}",
                genres.len(),
                tops.len(),
                links.len(),
                links.iter().filter(|l| !l.has_card).count(),
                if dropped.is_empty() { String::new() } else { format!(", {} dropped", dropped.len()) }
            );
            batch_done.push(Qualified {
                slug: slug.clone(),
                name: card.name.clone(),
                known: a.known.clone(),
                genres,
                tops,
                links,
                relations,
                dropped,
                note: a.note.trim().to_string(),
                text: new_text,
            });
        }
        if batch_done.is_empty() {
            save_done(&done);
            continue;
        }
        if !options.dry_run {
            // the vectors moved by the batch, from the cards' new texts (0019)
            for q in &batch_done {
                if let Ok(card) = toml::from_str::<Card>(&q.text) {
                    woven.insert(q.slug.clone(), card);
                }
            }
            let mut files: Vec<(String, Option<String>)> = batch_done.iter().map(|q| (format!("cards/{}.toml", q.slug), Some(q.text.clone()))).collect();
            match crate::embed::refreshed(&index, &woven) {
                Ok(updated) => {
                    index = updated;
                    files.push(("vectors/vectors.jsonl".to_string(), Some(index.clone())));
                }
                Err(why) => println!("    ~ no vectors ({why}): `forkstify vectors` will catch up"),
            }
            let names: Vec<&str> = batch_done.iter().map(|q| q.name.as_str()).collect();
            let subject = format!("Qualify {}", names.join(", "));
            let body: Vec<String> = batch_done
                .iter()
                .map(|q| format!("- {}: {} · {} top(s) · {} link(s)", q.slug, q.genres.join(", "), q.tops.len(), q.links.len()))
                .collect();
            let message = crate::git::message(&subject, Some(&body.join("\n")), &crate::sync::trailer("qualify"));
            if crate::git::commit_files_on(dir, &tip, &files, &message, &branch)?.is_some() {
                tip = branch.clone();
            }
            for q in &batch_done {
                done.insert(q.slug.clone(), crate::learned::today_iso());
            }
            save_done(&done);
        }
        all.extend(batch_done);
    }

    if all.is_empty() && unknown.is_empty() {
        return Err(stopped.unwrap_or_else(|| "nothing was qualified".to_string()));
    }
    let intro = format!(
        "Qualified by `forkstify qualify` (0086): genres from MusicBrainz's vocabulary, tops from each discography's titles, links named by Claude ({MODEL}) and checked by code. Nothing from Deezer was sent; the services' links are replaced. A card the agent does not know is left as it was."
    );
    // the reports by pass, in the order the cards were chosen
    let per_pass = options.limit.max(1);
    let pass_of = |slug: &str| chosen.iter().position(|c| c == slug).unwrap_or(0) / per_pass;
    let passes = chosen.len().div_ceil(per_pass);
    let pass_texts: Vec<String> = (0..passes)
        .map(|n| {
            let mine: Vec<&Qualified> = all.iter().filter(|q| pass_of(&q.slug) == n).collect();
            let first = chosen.get(n * per_pass).map_or("", |s| s.as_str());
            let last = chosen.get(((n + 1) * per_pass).min(chosen.len()) - 1).map_or("", |s| s.as_str());
            let mut text = format!("## Pass {} — `{first}` to `{last}`\n\n", n + 1);
            text.push_str(&mine.iter().map(|q| report(q, &cards[&q.slug].0)).collect::<Vec<_>>().join("\n\n"));
            text
        })
        .collect();
    let unknown_text = if unknown.is_empty() {
        String::new()
    } else {
        let rows: Vec<String> = unknown.iter().map(|(slug, name, note)| format!("- **{name}** (`{slug}`) — {note}")).collect();
        format!("## Unknown to the agent — left as they were, for a person\n\n{}\n\n", rows.join("\n"))
    };
    let tail = format!("{unknown_text}## Linked, without a card yet\n\n{}\n", widening(&all));
    let whole = format!("{intro}\n\n{}\n\n{tail}", pass_texts.join("\n\n"));
    let path = crate::config::state_dir().join(format!("qualify-{stamp}.md"));
    std::fs::write(&path, &whole).map_err(|e| format!("the report was not written ({e})"))?;
    println!("✓ {} card(s) qualified, {} left as they were — report: {}", all.len(), unknown.len(), path.display());
    if let Some(why) = &stopped {
        println!("  ⏹ stopped — {why}; run it again to go on");
    }
    if options.dry_run {
        println!("  (dry run: nothing committed, nothing sent)");
        return Ok(());
    }
    if tip == base {
        return Ok(());
    }
    // one pass: the report is the body; several: a summary, then one
    // comment a pass — GitHub refuses a text over 65,536 characters
    let (body, comments) = if passes <= 1 {
        (whole.clone(), Vec::new())
    } else {
        let summary: Vec<String> = (0..passes)
            .map(|n| {
                let names: Vec<&str> = all.iter().filter(|q| pass_of(&q.slug) == n).map(|q| q.name.as_str()).collect();
                format!("- **Pass {}** ({} cards, in the comments): {}", n + 1, names.len(), names.join(", "))
            })
            .collect();
        (format!("{intro}\n\n{}\n\n{tail}", summary.join("\n")), pass_texts)
    };
    let title = format!("Qualify {} card(s)", all.len());
    let url = match crate::fork::send_branch(dir, title, cut(body), all.len(), &branch)? {
        (proposal, _) if proposal.existing.is_some() => {
            let url = proposal.existing.unwrap_or_default();
            println!("✓ pull request updated: {url}");
            Some(url)
        }
        (_, Some(Ok(url))) => {
            println!("✓ pull request opened: {url}");
            Some(url)
        }
        (_, Some(Err(why))) => {
            println!("⏹ the branch is pushed, the pull request was not opened: {why}");
            None
        }
        (proposal, None) => {
            println!("✓ branch {} pushed — the comparison page is open in the browser", proposal.head);
            None
        }
    };
    if let Some(url) = url {
        for (n, text) in comments.into_iter().enumerate() {
            if let Err(why) = crate::fork::comment_pull_request(&url, &cut(text)) {
                println!("  ~ pass {}'s report not posted ({why}): it is in {}", n + 1, path.display());
            }
        }
    }
    Ok(())
}

/// A text GitHub takes: under 65,536 characters, the whole report kept
/// with the maintainer.
fn cut(mut text: String) -> String {
    if text.len() > 60_000 {
        let mut at = 60_000;
        while !text.is_char_boundary(at) {
            at -= 1;
        }
        text.truncate(at);
        text.push_str("\n\n… (cut: the whole report is with the maintainer)\n");
    }
    text
}

/// `2026-12-22-1530`, local time: the branch and the report's name.
fn chrono_stamp() -> String {
    let today = crate::learned::today_iso();
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    format!("{today}-{:02}{:02}", secs / 3600 % 24, secs / 60 % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(text: &str) -> Card {
        toml::from_str(text).expect("card")
    }

    const RAW: &str = "format = 1\nname = \"Peter Kernel\"\nmbid = \"x\"\n\ntags = [\"ch\", \"2000s\"]\n\ntops = [\n  \"Heartbreak\",\n]\n\nlinks = [\n  { to = \"bodega\", type = \"audience\" },\n  { to = \"lugano-band\", type = \"member\", note = \"member (2005–…)\" },\n  { to = \"hand-written\", type = \"similar\", note = \"written by a person\" },\n]\n";

    #[test]
    fn a_card_is_raw_until_it_has_genres_tops_and_links() {
        assert!(is_raw(&card(RAW)), "no genre");
        let qualified = card("name = \"x\"\ntags = [\"noise-rock\", \"ch\"]\ntops = [\"a\"]\nlinks = [{ to = \"y\", type = \"similar\" }]\n");
        assert!(!is_raw(&qualified));
        let facts_only = card("name = \"x\"\ntags = [\"noise-rock\"]\ntops = [\"a\"]\nlinks = [{ to = \"y\", type = \"member\" }]\n");
        assert!(is_raw(&facts_only), "MusicBrainz's relations only");
    }

    #[test]
    fn the_rewrite_keeps_the_facts_and_replaces_the_services() {
        let c = card(RAW);
        let links = vec![Checked {
            name: "Sonic Youth".into(),
            country: "US".into(),
            kind: "influence".into(),
            strength: 4,
            why: "Noisy guitars, \"traded\" vocals.".into(),
            to: "sonic-youth".into(),
            has_card: true,
        }];
        let text = rewrite(RAW, &c, &["art punk".into(), "noise rock".into()], &["High Fever".into(), "Panico!".into()], &links);
        let after = card(&text);
        assert_eq!(after.tags, vec!["art-punk", "noise-rock", "ch", "2000s"]);
        assert_eq!(after.tops, vec!["High Fever", "Panico!"]);
        let to: Vec<&str> = after.links.iter().map(|l| l.to.as_str()).collect();
        assert_eq!(to, vec!["lugano-band", "hand-written", "sonic-youth"], "{text}");
        assert_eq!(after.links[2].proximity, Some(4));
        assert!(!text.contains("bodega"), "the service's link goes");
        assert!(text.starts_with("format = 1\nname = \"Peter Kernel\""));
    }

    #[test]
    fn no_top_given_keeps_the_card_s() {
        let c = card(RAW);
        let text = rewrite(RAW, &c, &["noise rock".into()], &[], &[]);
        assert_eq!(card(&text).tops, vec!["Heartbreak"]);
    }

    #[test]
    fn a_card_without_links_gets_its_array() {
        let bare = "name = \"x\"\n\ntags = [\"fr\"]\n";
        let c = card(bare);
        let links = vec![Checked { name: "Y".into(), country: "FR".into(), kind: "scene".into(), strength: 3, why: "Same scene.".into(), to: "y".into(), has_card: false }];
        let text = rewrite(bare, &c, &[], &[], &links);
        assert_eq!(card(&text).links.len(), 1, "{text}");
    }

    #[test]
    fn the_check_keeps_what_holds_only() {
        let c = card(RAW);
        let mut cards = BTreeMap::new();
        cards.insert("peter-kernel".to_string(), (card(RAW), RAW.to_string()));
        cards.insert("sonic-youth".to_string(), (card("name = \"Sonic Youth\"\n"), String::new()));
        cards.insert("lugano-band".to_string(), (card("name = \"Lugano Band\"\n"), String::new()));
        let names = Names::of(&cards);
        let vocabulary: HashMap<String, String> = ["noise rock", "art punk"].iter().map(|g| (fold(g), g.to_string())).collect();
        let link = |name: &str, kind: &str, strength: u8| LinkAnswer { name: name.into(), country: "us".into(), kind: kind.into(), strength, why: "w".into() };
        let answer = CardAnswer {
            slug: "peter-kernel".into(),
            known: "somewhat".into(),
            genres: vec!["Noise Rock".into(), "world music".into()],
            tops: vec!["High Fever".into(), "Invented Song".into()],
            links: vec![
                link("Sonic Youth", "influence", 4),
                link("Blonde Redhead", "similar", 4),
                link("Peter Kernel", "similar", 5),
                link("Lugano Band", "scene", 3),
                link("Weak", "similar", 2),
            ],
            relations: vec![],
            note: String::new(),
        };
        let (genres, tops, links, _, dropped) = check(&answer, &c, &["High Fever".to_string()], &vocabulary, &names);
        assert_eq!(genres, vec!["noise rock"]);
        assert_eq!(tops, vec!["High Fever"]);
        let to: Vec<(&str, bool)> = links.iter().map(|l| (l.to.as_str(), l.has_card)).collect();
        assert_eq!(to, vec![("sonic-youth", true), ("blonde-redhead", false)]);
        assert_eq!(links[0].country, "US");
        assert_eq!(dropped.len(), 4, "{dropped:?}");
    }

    #[test]
    fn the_titles_found_twice_come_first() {
        let release = |titles: &[&str]| crate::releases::Release {
            mbid: String::new(),
            title: String::new(),
            kind: "album".into(),
            date: String::new(),
            spotify: None,
            tracks: titles.iter().enumerate().map(|(n, t)| crate::releases::Track { disc: None, n: n as u32 + 1, title: t.to_string(), mbid: String::new() }).collect(),
        };
        let titles = titles_of(&[release(&["Intro", "Hit"]), release(&["Hit", "Other"])]);
        assert_eq!(titles, vec!["Hit", "Intro", "Other"]);
    }

    #[test]
    fn the_widening_list_counts_who_names_an_artist() {
        let q = |name: &str, to: &[&str]| Qualified {
            slug: fold(name),
            name: name.into(),
            known: "well".into(),
            genres: vec![],
            tops: vec![],
            links: to.iter().map(|t| Checked { name: t.to_string(), country: "CA".into(), kind: "scene".into(), strength: 3, why: String::new(), to: crate::generate::slugify(t), has_card: false }).collect(),
            relations: vec![],
            dropped: vec![],
            note: String::new(),
            text: String::new(),
        };
        let list = widening(&[q("A", &["Jean Leloup", "Karkwa"]), q("B", &["Jean Leloup"])]);
        let first = list.lines().nth(2).unwrap_or("");
        assert!(first.starts_with("| Jean Leloup |") && first.ends_with("A, B (2) |"), "{list}");
    }

    #[test]
    fn the_schema_and_the_prompt_hold() {
        let schema: serde_json::Value = serde_json::from_str(SCHEMA).expect("the schema is JSON");
        assert!(schema["properties"]["cards"].is_object());
        let p = prompt(&["rock".to_string()], &["=== ARTIST slug=x: X".to_string()]);
        assert!(p.starts_with("GENRES (MusicBrainz's vocabulary): rock"));
        assert!(!p.to_lowercase().contains("deezer"));
    }
}

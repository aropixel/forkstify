//! Reads the active catalog: artist cards (TOML), proximity grid, vectors.

use anyhow::Context;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;

/// The kind of a link the listener drew themselves (`ac`, 2026-09-23).
/// No card ever carries it: it is woven into the catalog in memory from
/// `learned/`, so the engine walks it while `cards/` stays untouched.
pub const MINE: &str = "mine";

/// What a service reported and nothing in the catalog confirmed (0026):
/// Deezer's related artists, when the two cards shared no genre tag. No new
/// card gets one since 0085; the reference's go with `forkstify qualify`.
pub const AUDIENCE: &str = "audience";

/// Genre tags only: countries (2 letters) and decades ("80s", "2010s")
/// are context, not kinship.
pub fn genre_tags(tags: &[String]) -> impl Iterator<Item = &str> {
    tags.iter().map(String::as_str).filter(|t| {
        let decade = t.ends_with('s') && t[..t.len() - 1].chars().all(|c| c.is_ascii_digit());
        let country = t.len() == 2 && t.chars().all(|c| c.is_ascii_alphabetic());
        !decade && !country
    })
}

/// 0026's rule, in one sentence: a service's neighbour is `similar` when
/// the two cards share a genre tag, `audience` otherwise — and `audience`
/// too when the neighbour has no card yet to compare with.
pub fn neighbour_kind(tags: &[String], neighbour: Option<&[String]>) -> &'static str {
    let shared = neighbour.is_some_and(|other| {
        let theirs: Vec<&str> = genre_tags(other).collect();
        genre_tags(tags).any(|t| theirs.contains(&t))
    });
    if shared { "similar" } else { AUDIENCE }
}

#[derive(Deserialize)]
pub struct Link {
    pub to: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub note: Option<String>,
    pub proximity: Option<u8>,
    /// Mine (0055): laid over the cards from `learned/`, never on disk.
    #[serde(skip)]
    pub mine: bool,
    /// From a patch I applied (0067): its name. Laid over the cards from
    /// `learned/patches/`, never on disk.
    #[serde(skip)]
    pub patch: Option<String>,
}

/// A door (0011): one track singled out as the way *out* of an artist
/// towards a direction. `to` points at tags, never at artists. It is an
/// additional criterion, never the main one.
#[derive(Deserialize, PartialEq)]
pub struct Door {
    pub track: String,
    #[serde(default)]
    pub to: Vec<String>,
    pub note: Option<String>,
}

#[derive(Deserialize)]
pub struct Card {
    pub name: String,
    /// The name in Latin script, for a `name` written in another one
    /// (0090): "Mulatu Astatke" for ሙላቱ አስታጥቄ. Laid over `name` when
    /// the card is read (`Card::read`), the original kept in `original`.
    pub latin: Option<String>,
    /// The card's own `name`, when `latin` is shown in its place (0090):
    /// never on disk, set by `Card::read`.
    #[serde(skip)]
    pub original: Option<String>,
    /// The artist's identity (0009) — required by the format, checked by
    /// `validate`; what the discography is harvested by (0027).
    pub mbid: Option<String>,
    /// The artist's Spotify id, when the card carries one (212 of 214) —
    /// the way in to the long tail.
    pub spotify: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub tops: Vec<String>,
    #[serde(default)]
    pub doors: Vec<Door>,
    #[serde(default)]
    pub links: Vec<Link>,
    /// Dates and origin as MusicBrainz gives them, and the human prose —
    /// what the vector's text is composed from (embed.rs), nothing else
    /// reads them.
    pub begin: Option<String>,
    pub end: Option<String>,
    pub origin: Option<String>,
    pub description: Option<String>,
}

impl Card {
    /// A card as the interfaces show it (0090): its Latin name in place of
    /// a name in another script, every interface language being written
    /// in Latin script (English and French). Cards are never written back
    /// from this struct — edits work on the text — so `name` may be the
    /// shown one.
    pub fn read(text: &str) -> Result<Card, toml::de::Error> {
        let mut card: Card = toml::from_str(text)?;
        if let Some(latin) = card.latin.clone().filter(|l| !l.trim().is_empty() && *l != card.name) {
            card.original = Some(std::mem::replace(&mut card.name, latin));
        }
        Ok(card)
    }
}

pub struct Catalog {
    pub cards: HashMap<String, Card>,
    pub proximities: HashMap<String, u8>,
    pub vectors: HashMap<String, Vec<f32>>,
    /// The pairs whose cards held a link that one of mine replaced or
    /// removed (0055): what "back to the shared catalog's" can bring back.
    pub replaced: std::collections::HashSet<(String, String)>,
    /// The horizon (0087): every card within two links of an added artist
    /// or the journey's start, by its distance. Computed by the session;
    /// `None` — a bare catalog — leaves every card to discover as before.
    pub horizon: Option<HashMap<String, u8>>,
}

/// A pair of artists, in one order whichever way it was asked.
pub fn pair(a: &str, b: &str) -> (String, String) {
    if a <= b { (a.to_string(), b.to_string()) } else { (b.to_string(), a.to_string()) }
}

// Built-in defaults, identical to the reference catalog's grid.
const DEFAULT_PROXIMITIES: [(&str, u8); 7] = [
    ("member", 5),
    ("collab", 4),
    ("similar", 4),
    ("family", 3),
    ("scene", 3),
    ("influence", 2),
    (AUDIENCE, 2),
];

#[derive(Deserialize)]
struct Settings {
    #[serde(default)]
    proximity: HashMap<String, u8>,
}

#[derive(Deserialize)]
struct VectorLine {
    slug: String,
    v: Vec<f32>,
}

impl Catalog {
    /// The card of this artist, whatever its spelling.
    pub fn slug_of_mbid(&self, mbid: &str) -> Option<&str> {
        self.cards.iter().find(|(_, card)| card.mbid.as_deref() == Some(mbid)).map(|(slug, _)| slug.as_str())
    }

    pub fn load(path: &Path) -> anyhow::Result<Catalog> {
        let mut cards = HashMap::new();
        let dir = path.join("cards");
        for entry in std::fs::read_dir(&dir)
            .with_context(|| format!("no cards/ folder in {}", path.display()))?
        {
            let file = entry?.path();
            if file.extension().is_some_and(|e| e == "toml") {
                let slug = file.file_stem().unwrap().to_string_lossy().to_string();
                let card = Card::read(&std::fs::read_to_string(&file)?)
                    .with_context(|| format!("card unreadable: {}", file.display()))?;
                cards.insert(slug, card);
            }
        }

        let mut proximities: HashMap<String, u8> = DEFAULT_PROXIMITIES
            .iter()
            .map(|(kind, value)| (kind.to_string(), *value))
            .collect();
        if let Ok(text) = std::fs::read_to_string(path.join("catalog.toml")) {
            let settings: Settings = toml::from_str(&text).context("catalog.toml unreadable")?;
            proximities.extend(settings.proximity);
        }

        let mut vectors = HashMap::new();
        if let Ok(text) = std::fs::read_to_string(path.join("vectors/vectors.jsonl")) {
            for line in text.lines() {
                let parsed: VectorLine =
                    serde_json::from_str(line).context("vectors.jsonl unreadable")?;
                vectors.insert(parsed.slug, parsed.v);
            }
        } else {
            eprintln!("(no vectors/vectors.jsonl: navigating on the graph alone)");
        }

        Ok(Catalog { cards, proximities, vectors, replaced: Default::default(), horizon: None })
    }

    /// Slugs matching the query, **folded**: accents down to ASCII, case
    /// and punctuation gone (`generate::fold_text`), against the card's
    /// name *and* its slug — the name of its TOML file. So `rosalia`
    /// finds ROSALÍA and `the cure` finds `the-cure` (Joel, 2026-09-29).
    /// An exact match comes first, then the shorter names, then
    /// alphabetical.
    pub fn search_names(&self, query: &str, limit: usize) -> Vec<String> {
        let needle = crate::generate::fold_text(query);
        if needle.is_empty() {
            return Vec::new();
        }
        let mut hits: Vec<(&String, &String, bool)> = self
            .cards
            .iter()
            .filter_map(|(slug, card)| {
                let name = crate::generate::fold_text(&card.name);
                let file = crate::generate::fold_text(slug);
                // the name in its own script too (0090): Молчат Дома
                let original = card.original.as_deref().map(crate::generate::fold_text).unwrap_or_default();
                let exact = name == needle || file == needle || original == needle;
                (exact || name.contains(&needle) || file.contains(&needle) || (!original.is_empty() && original.contains(&needle)))
                    .then_some((slug, &card.name, exact))
            })
            .collect();
        hits.sort_by(|a, b| b.2.cmp(&a.2).then(a.1.len().cmp(&b.1.len())).then(a.0.cmp(b.0)));
        hits.into_iter().take(limit).map(|(slug, ..)| slug.clone()).collect()
    }

    /// A link's proximity, resolved in cascade: the link itself, the
    /// catalog's grid, the built-in defaults (decision 0010).
    pub fn proximity(&self, link: &Link) -> u8 {
        link.proximity
            .or_else(|| self.proximities.get(&link.kind).copied())
            .unwrap_or(3)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog(names: &[(&str, &str)]) -> Catalog {
        let cards = names
            .iter()
            .map(|(slug, name)| {
                let text = format!("format = 1\nname = \"{name}\"\nmbid = \"x\"\n");
                (slug.to_string(), toml::from_str::<Card>(&text).expect("card"))
            })
            .collect();
        Catalog { cards, proximities: HashMap::new(), vectors: HashMap::new(), replaced: Default::default(), horizon: None }
    }

    /// 0026's rule on the two cases that brought it (2026-10-06): Nina
    /// Simone and Ray Charles share a genre, Expérience has none; a country
    /// or a decade in common is not kinship, and no card is no verdict.
    #[test]
    fn a_neighbour_is_similar_only_where_a_genre_confirms_it() {
        let tags = |list: &[&str]| list.iter().map(|t| t.to_string()).collect::<Vec<_>>();
        let nina = tags(&["jazz", "soul", "us"]);
        assert_eq!(neighbour_kind(&nina, Some(&tags(&["soul", "rhythm-and-blues", "us"]))), "similar");
        let experience = tags(&["fr", "90s"]);
        assert_eq!(neighbour_kind(&experience, Some(&tags(&["rock", "fr", "90s"]))), AUDIENCE);
        assert_eq!(neighbour_kind(&tags(&["noise-rock", "fr"]), Some(&tags(&["ska", "fr"]))), AUDIENCE);
        assert_eq!(neighbour_kind(&nina, None), AUDIENCE);
    }

    /// `fw rosalia` found nothing: the card is spelled ROSALÍA, and the
    /// search compared the accent (Joel, 2026-09-29). Folded, it matches —
    /// and so does the name of the TOML file.
    #[test]
    fn the_search_folds_accents_case_and_punctuation() {
        let catalog = catalog(&[
            ("rosalia", "ROSALÍA"),
            ("the-cure", "The Cure"),
            ("motorhead", "Motörhead"),
            ("cat-power", "Cat Power"),
        ]);
        let one = |query: &str| catalog.search_names(query, 1).into_iter().next();
        assert_eq!(one("rosalia").as_deref(), Some("rosalia"));
        assert_eq!(one("ROSALÍA").as_deref(), Some("rosalia"));
        assert_eq!(one("motorhead").as_deref(), Some("motorhead"));
        // the slug is searched too: the name of the file works as typed
        assert_eq!(one("the-cure").as_deref(), Some("the-cure"));
        // punctuation and spaces are out on both sides
        assert_eq!(one("catpower").as_deref(), Some("cat-power"));
        assert_eq!(one("zzz"), None);
    }

    /// An exact name wins over a longer one that merely contains it: `fw`
    /// takes the first hit, and it has to be the obvious one.
    #[test]
    fn an_exact_name_comes_first() {
        let catalog = catalog(&[("boo", "Boo!"), ("the-boo-radleys", "The Boo Radleys")]);
        assert_eq!(catalog.search_names("boo", 2), vec!["boo", "the-boo-radleys"]);
    }
}

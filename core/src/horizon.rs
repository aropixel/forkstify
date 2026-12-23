//! The horizon (0087): an artist to discover is a card within two links
//! of an artist I added — or of the journey's start. Beyond it a card is
//! never proposed (no door, branch head, next hop, leap nor far wander,
//! not in the catalog list's "to discover"), but it is still found,
//! played and added.

use std::collections::{HashMap, HashSet};

use crate::catalog::Catalog;

/// How far the horizon reaches, in links.
pub const REACH: u8 = 2;

/// Every card within `REACH` links of the sources, by its distance — the
/// sources at 0. The links are the catalog's as woven, mine laid over
/// (0055), both ways; the walk never goes through an excluded artist.
pub fn of<'a>(catalog: &Catalog, sources: impl IntoIterator<Item = &'a str>, excluded: &HashSet<String>) -> HashMap<String, u8> {
    let mut around: HashMap<&str, Vec<&str>> = HashMap::new();
    for (slug, card) in &catalog.cards {
        for link in &card.links {
            if link.to != *slug && catalog.cards.contains_key(&link.to) {
                around.entry(slug.as_str()).or_default().push(link.to.as_str());
                around.entry(link.to.as_str()).or_default().push(slug.as_str());
            }
        }
    }
    let mut distance: HashMap<String, u8> = HashMap::new();
    let mut ring: Vec<&str> = Vec::new();
    for source in sources {
        if catalog.cards.contains_key(source) && !excluded.contains(source) && !distance.contains_key(source) {
            distance.insert(source.to_string(), 0);
            ring.push(source);
        }
    }
    for step in 1..=REACH {
        let mut next = Vec::new();
        for slug in ring {
            for to in around.get(slug).into_iter().flatten() {
                if !excluded.contains(*to) && !distance.contains_key(*to) {
                    distance.insert(to.to_string(), step);
                    next.push(*to);
                }
            }
        }
        ring = next;
    }
    distance
}

/// What the horizon does to an artist to discover in a draw, on top of
/// 0054's multiplier: ×1 one link away, ×0.5 two links away, 0 beyond.
/// With no horizon computed (a bare catalog, the tests), nothing changes.
pub fn weight(catalog: &Catalog, slug: &str) -> f32 {
    match &catalog.horizon {
        None => 1.0,
        Some(horizon) => match horizon.get(slug) {
            Some(0) | Some(1) => 1.0,
            Some(_) => 0.5,
            None => 0.0,
        },
    }
}

/// Whether a card lies beyond the horizon — never when none is computed.
pub fn beyond(catalog: &Catalog, slug: &str) -> bool {
    catalog.horizon.as_ref().is_some_and(|h| !h.contains_key(slug))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog(links: &[(&str, &str)], alone: &[&str]) -> Catalog {
        let mut text: HashMap<String, Vec<String>> = HashMap::new();
        for (from, to) in links {
            text.entry(from.to_string()).or_default().push(format!("{{ to = \"{to}\", type = \"similar\" }}"));
            text.entry(to.to_string()).or_default();
        }
        for slug in alone {
            text.entry(slug.to_string()).or_default();
        }
        let cards = text
            .into_iter()
            .map(|(slug, links)| {
                let toml = format!("format = 1\nname = \"{slug}\"\nmbid = \"x\"\nlinks = [{}]\n", links.join(", "));
                (slug, toml::from_str(&toml).unwrap())
            })
            .collect();
        Catalog { cards, proximities: HashMap::new(), vectors: HashMap::new(), replaced: Default::default(), horizon: None }
    }

    #[test]
    fn two_links_both_ways_and_no_further() {
        // a → b ← c → d → e: from a, b at 1, c at 2, d beyond
        let catalog = catalog(&[("a", "b"), ("c", "b"), ("c", "d"), ("d", "e")], &["z"]);
        let horizon = of(&catalog, ["a"], &HashSet::new());
        assert_eq!(horizon.get("a"), Some(&0));
        assert_eq!(horizon.get("b"), Some(&1));
        assert_eq!(horizon.get("c"), Some(&2));
        assert!(!horizon.contains_key("d") && !horizon.contains_key("z"));
    }

    #[test]
    fn never_through_an_excluded_artist() {
        let catalog = catalog(&[("a", "b"), ("b", "c")], &[]);
        let horizon = of(&catalog, ["a"], &HashSet::from(["b".to_string()]));
        assert!(!horizon.contains_key("b") && !horizon.contains_key("c"));
    }

    #[test]
    fn the_weight_halves_at_two_links_and_is_nothing_beyond() {
        let mut catalog = catalog(&[("a", "b"), ("b", "c"), ("c", "d")], &[]);
        assert_eq!(weight(&catalog, "d"), 1.0, "no horizon computed: no change");
        catalog.horizon = Some(of(&catalog, ["a"], &HashSet::new()));
        assert_eq!((weight(&catalog, "b"), weight(&catalog, "c"), weight(&catalog, "d")), (1.0, 0.5, 0.0));
        assert!(beyond(&catalog, "d") && !beyond(&catalog, "c"));
    }
}

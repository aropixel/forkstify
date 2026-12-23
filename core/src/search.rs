//! The search (0033, slice 5): what the catalog knows of a query, at every
//! keystroke, and what Spotify answers behind. Results are values — what
//! was found and what is known of it; each interface shows them its way.
use crate::catalog::Catalog;
use crate::learned::Learned;

/// What a search found: a catalog artist to branch from, or a track to
/// play (with its artist's slug when that artist has a card).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Hit {
    Artist(String),
    /// `spotify`: the artist's id when the hit came from Spotify — what a
    /// card generated from it is identified by (23/09/2026).
    Track { title: String, artist: String, uri: String, slug: Option<String>, spotify: Option<String> },
}

/// What is known of a result.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Note {
    /// A card: how many links, how many tops.
    Card { links: usize, tops: usize },
    /// A title a card knows — a top, or a liked one — and how often it
    /// played (`None`: never).
    Known {
        liked: bool,
        #[cfg_attr(feature = "ts", ts(type = "number | null"))]
        plays: Option<u64>,
    },
    /// A Spotify track: album, year and length first — what tells a live
    /// take from the studio one — and whether its artist has a card (the
    /// branches follow) or not (enter makes it).
    Spotify {
        album: String,
        year: String,
        #[cfg_attr(feature = "ts", ts(type = "number"))]
        duration_ms: u64,
        carded: bool,
    },
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Found {
    pub hit: Hit,
    pub note: Note,
}

/// What the catalog knows of a query: artists first — a card is where a
/// branch can start — unless `artists` is false (`ti` wants tracks), then
/// the titles the cards know, the liked and the played first.
pub fn catalog(catalog: &Catalog, learned: &Learned, query: &str, artists: bool) -> Vec<Found> {
    let query = query.trim();
    let mut found = Vec::new();
    if query.is_empty() {
        return found;
    }
    let needle = crate::generate::fold_text(query);
    if artists {
        // an excluded artist is not found (0052)
        for slug in catalog.search_names(query, 8).into_iter().filter(|s| !learned.is_excluded(s)).take(4) {
            let card = &catalog.cards[&slug];
            found.push(Found { hit: Hit::Artist(slug), note: Note::Card { links: card.links.len(), tops: card.tops.len() } });
        }
    }
    let mut titles: Vec<(String, Found)> = Vec::new();
    for (slug, card) in &catalog.cards {
        if learned.is_excluded(slug) {
            continue;
        }
        let liked = learned.liked_tracks(slug);
        for title in card.tops.iter().chain(liked.iter().copied()) {
            let seen = titles.iter().any(|(_, f)| {
                matches!(&f.hit, Hit::Track { title: t, slug: Some(s), .. } if t == title && s == slug)
            });
            if seen || !crate::generate::fold_text(title).contains(&needle) {
                continue;
            }
            let is_liked = liked.contains(&title);
            let plays = match learned.track_stats(slug, title) {
                Some((plays, _, _)) if plays >= 0.5 => Some(plays.round() as u64),
                _ => None,
            };
            // the order the terminal always had: its note's, liked first
            let key = match (is_liked, plays) {
                (true, Some(n)) => format!("♥ liked · {n} play"),
                (true, None) => "♥ liked · never played".to_string(),
                (false, Some(n)) => format!("{n} play"),
                (false, None) => "never played".to_string(),
            };
            titles.push((
                key,
                Found {
                    hit: Hit::Track {
                        title: title.clone(),
                        artist: card.name.clone(),
                        uri: String::new(),
                        slug: Some(slug.clone()),
                        spotify: None,
                    },
                    note: Note::Known { liked: is_liked, plays },
                },
            ));
        }
    }
    titles.sort_by(|a, b| a.0.cmp(&b.0));
    titles.truncate(8);
    found.extend(titles.into_iter().map(|(_, f)| f));
    found
}

/// Spotify's answer, its artists matched against the cards; an excluded
/// artist's tracks are left out (0052).
pub fn spotify(catalog: &Catalog, learned: &Learned, hits: Vec<crate::spotify::SearchHit>) -> Vec<Found> {
    hits.into_iter()
        .filter(|hit| {
            let slug = catalog.search_names(&hit.artist, 1).into_iter().next();
            !learned.is_excluded(&slug.unwrap_or_else(|| crate::generate::slugify(&hit.artist)))
        })
        .map(|hit| {
            let slug = catalog.search_names(&hit.artist, 1).into_iter().next();
            let spotify = (!hit.artist_id.is_empty()).then(|| hit.artist_id.clone());
            let note = Note::Spotify { album: hit.album, year: hit.year, duration_ms: hit.duration_ms, carded: slug.is_some() };
            Found { hit: Hit::Track { title: hit.title, artist: hit.artist, uri: hit.uri, slug, spotify }, note }
        })
        .collect()
}

/// A found track turned into a stop of the axis, holding the very
/// recording the search showed when it gave its uri. `None` for an artist:
/// there is no one track behind it.
pub fn stop_of(hit: &Hit, catalog: &Catalog, learned: &Learned) -> Option<crate::engine::Stop> {
    match hit {
        Hit::Track { title, artist, uri, slug, .. } => {
            // the like first (0018), then the card
            let liked = slug.as_ref().is_some_and(|s| learned.track_liked(s, title));
            let source = match slug.as_ref().map(|s| &catalog.cards[s]) {
                Some(_) if liked => crate::engine::Source::Liked,
                Some(card) if card.tops.contains(title) => crate::engine::Source::Top,
                Some(_) => crate::engine::Source::Outside,
                None => crate::engine::Source::Offmap,
            };
            Some(crate::engine::Stop {
                slug: slug.clone().unwrap_or_default(),
                artist: artist.clone(),
                title: title.clone(),
                source,
                head: None,
                encore: false,
                uri: (!uri.is_empty()).then(|| uri.clone()),
            })
        }
        Hit::Artist(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::Card;
    use std::collections::HashMap;

    fn card(name: &str, tops: &[&str]) -> Card {
        Card {
            name: name.into(),
            latin: None,
            original: None,
            mbid: None,
            spotify: None,
            tags: Vec::new(),
            tops: tops.iter().map(|t| t.to_string()).collect(),
            doors: Vec::new(),
            links: Vec::new(),
            begin: None,
            end: None,
            origin: None,
            description: None,
        }
    }

    /// Artists first, then the titles the cards know; `ti` wants tracks
    /// only; the search is folded (ROSALÍA for `rosalia`).
    #[test]
    fn the_catalog_answers_artists_then_titles() {
        let cards = Catalog {
            cards: HashMap::from([
                ("the-cure".to_string(), card("The Cure", &["A Forest", "Cure for the Itch"])),
                ("rosalia".to_string(), card("ROSALÍA", &["Malamente"])),
            ]),
            proximities: HashMap::new(),
            vectors: HashMap::new(),
            replaced: Default::default(),
            horizon: None,
        };
        let learned = Learned::blank();
        let found = super::catalog(&cards, &learned, "cure", true);
        assert!(matches!(&found[0].hit, Hit::Artist(slug) if slug == "the-cure"), "{found:?}");
        assert!(found.iter().any(|f| matches!(&f.hit, Hit::Track { title, .. } if title == "Cure for the Itch")));
        let tracks = super::catalog(&cards, &learned, "cure", false);
        assert!(tracks.iter().all(|f| matches!(f.hit, Hit::Track { .. })), "{tracks:?}");
        assert!(matches!(&super::catalog(&cards, &learned, "rosalia", true)[0].hit, Hit::Artist(slug) if slug == "rosalia"));
        assert!(super::catalog(&cards, &learned, "  ", true).is_empty());
    }
}

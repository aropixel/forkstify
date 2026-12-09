//! The home's doors in (0033, slice 5): the seeds the home offers and why
//! — the regulars, the never played or the neglected, a track — in the
//! order comfort decides, and the weighted draw of "choose for me".
//! Values: each interface words the blocks and the reasons.
use crate::catalog::Catalog;
use crate::engine::Comfort;
use crate::journey::Seed;
use crate::learned::Learned;
use rand::distributions::WeightedIndex;
use rand::prelude::*;

/// A block of doors on the home.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Block {
    /// The most familiar, drawn once per launch.
    Regulars,
    /// Cards nothing has ever touched — what the neglected are on day one.
    NeverPlayed,
    /// A familiarity that was high and has faded: a reminder, not a
    /// discovery.
    Neglected,
}

/// Why a door is there.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Why {
    /// A regular, at this familiarity (0–1).
    Familiarity(f32),
    /// A track, not an artist: it plays, then the branches fork from its
    /// artist.
    TrackSeed { artist: String },
    /// In the catalog, never played.
    NeverPlayed,
    /// Last played this many months ago.
    Neglected {
        #[cfg_attr(feature = "ts", ts(type = "number"))]
        months: i64,
    },
}

/// A door in: a seed, and why it is there.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Door {
    pub seed: Seed,
    pub label: String,
    /// Filled only when the seed is a **track**: the title goes first, the
    /// artist behind.
    pub artist: Option<String>,
    pub why: Why,
    pub preview: Vec<(String, String)>,
}

/// One door among all of them, drawn by weight: what the dial makes of
/// the artist's familiarity (0001). Never a zero weight — a door is
/// discouraged, never shut.
pub fn draw<'a>(
    doors: &[&'a Door],
    catalog: &Catalog,
    learned: &Learned,
    comfort: Comfort,
    rng: &mut impl Rng,
) -> Option<&'a Door> {
    let weights: Vec<f32> = doors
        .iter()
        .map(|entry| {
            let slug = entry.seed.slug();
            let name = catalog.cards.get(slug).map(|c| c.name.as_str()).unwrap_or(slug);
            comfort.favours(learned.familiarity01(slug, name))
        })
        .collect();
    let dist = WeightedIndex::new(&weights).ok()?;
    doors.get(dist.sample(rng)).copied()
}

/// Which two artists "your regulars" offers, and which liked track sits
/// under them — **drawn once per launch**, then held. They were the two
/// most familiar and the first liked track, so the home opened on the
/// same three lines for ever (Joel, 2026-09-30: "j'ai toujours Odezenne
/// et Calexico").
///
/// The draw is over the `tuning().regulars_pool` most familiar artists,
/// weighted by familiarity: the closest still come up most often, so the
/// promise holds, and the pool is wide enough that the pair changes. It
/// is **decided once** and kept: the home redraws at every tick while a
/// session plays underneath, and a page that reshuffles under the fingers
/// would make `1` and `2` untrustworthy.
#[derive(Default)]
pub struct Regulars {
    pub artists: Vec<String>,
    pub track: Option<(String, String)>,
}

/// The regulars of this launch, drawn over the catalog as it stands.
pub fn regulars_of(catalog: &Catalog, learned: &Learned) -> Regulars {
    let mut familiar: Vec<(&String, f32)> = catalog
        .cards
        .iter()
        .filter(|(slug, _)| !learned.is_excluded(slug))
        .map(|(slug, card)| (slug, learned.familiarity01(slug, &card.name)))
        .collect();
    familiar.sort_by(|a, b| b.1.total_cmp(&a.1));
    draw_regulars(catalog, learned, &familiar)
}

pub fn draw_regulars(catalog: &Catalog, learned: &Learned, familiar: &[(&String, f32)]) -> Regulars {
    let mut rng = rand::thread_rng();
    let pool_size = crate::config::tuning().regulars_pool.max(2.0) as usize;
    let mut pool: Vec<(String, f32)> = familiar
        .iter()
        .filter(|(_, f)| *f > 0.0)
        .take(pool_size)
        .map(|(slug, f)| ((*slug).clone(), *f))
        .collect();
    let mut artists = Vec::new();
    while artists.len() < 2 && !pool.is_empty() {
        let weights = pool.iter().map(|(_, f)| f.max(0.01));
        let Ok(dist) = WeightedIndex::new(weights) else { break };
        artists.push(pool.swap_remove(dist.sample(&mut rng)).0);
    }
    // the track door: one of the liked, drawn too — it was always the
    // first one the learned layer listed
    let mut liked = learned.liked_anywhere();
    let track = if liked.is_empty() {
        familiar.first().and_then(|(slug, _)| {
            catalog.cards[*slug].tops.first().map(|t| ((*slug).clone(), t.clone()))
        })
    } else {
        Some(liked.swap_remove(rng.gen_range(0..liked.len())))
    };
    Regulars { artists, track }
}

/// The home doors, in the order comfort decides. `regulars` is what the
/// launch drew: the same two artists and the same track for as long as
/// the home is up, so a digit always picks what is on screen.
pub fn doors(
    catalog: &Catalog,
    learned: &Learned,
    comfort: Comfort,
    regulars: &Regulars,
) -> Vec<(Block, Vec<Door>)> {
    let mut familiar: Vec<(&String, f32)> = catalog
        .cards
        .iter()
        .filter(|(slug, _)| !learned.is_excluded(slug))
        .map(|(slug, card)| (slug, learned.familiarity01(slug, &card.name)))
        .collect();
    familiar.sort_by(|a, b| b.1.total_cmp(&a.1));

    let mut habitues: Vec<Door> = regulars
        .artists
        .iter()
        .filter(|slug| !learned.is_excluded(slug))
        .filter_map(|slug| catalog.cards.get(slug).map(|card| (slug, card)))
        .map(|(slug, card)| {
            let f = learned.familiarity01(slug, &card.name);
            Door {
                seed: Seed::Artist(slug.clone()),
                label: card.name.clone(),
                artist: None,
                why: Why::Familiarity(f),
                preview: card
                    .tops
                    .iter()
                    .take(2)
                    .map(|top| (top.clone(), card.name.clone()))
                    .collect(),
            }
        })
        .collect();

    // a seed that is a track, not an artist — one of the liked, drawn with
    // the two above; a top of the most familiar artist when none is liked
    let track = regulars.track.clone();
    if let Some((slug, title)) = track {
        if let Some(card) = catalog.cards.get(&slug) {
            habitues.push(Door {
                seed: Seed::Track { slug: slug.clone(), title: title.clone(), uri: None },
                label: title.clone(),
                artist: Some(card.name.clone()),
                why: Why::TrackSeed { artist: card.name.clone() },
                preview: Vec::new(),
            });
        }
    }

    // the neglected only exist with usage; on day one, they are the cards
    // nothing has ever touched
    let neglected = learned.neglected(3.0, 90);
    let (second_title, second) = if neglected.is_empty() {
        let jamais: Vec<Door> = familiar
            .iter()
            .rev()
            .filter(|(_, f)| *f == 0.0)
            .take(2)
            .map(|(slug, _)| {
                let card = &catalog.cards[*slug];
                Door {
                    seed: Seed::Artist((*slug).clone()),
                    label: card.name.clone(),
                    artist: None,
                    why: Why::NeverPlayed,
                    preview: card
                        .tops
                        .iter()
                        .take(1)
                        .map(|top| (top.clone(), card.name.clone()))
                        .collect(),
                }
            })
            .collect();
        (Block::NeverPlayed, jamais)
    } else {
        let delaisses: Vec<Door> = neglected
            .iter()
            .filter_map(|(slug, months)| {
                let card = catalog.cards.get(slug)?;
                Some(Door {
                    seed: Seed::Artist(slug.clone()),
                    label: card.name.clone(),
                    artist: None,
                    why: Why::Neglected { months: *months },
                    preview: card
                        .tops
                        .iter()
                        .take(1)
                        .map(|top| (top.clone(), card.name.clone()))
                        .collect(),
                })
            })
            .take(2)
            .collect();
        (Block::Neglected, delaisses)
    };

    let habitues_bloc = (Block::Regulars, habitues);
    let second_bloc = (second_title, second);

    // 0012 §4: comfort decides, there is no other setting — the regulars
    // first in the cocoon, the neglected first when opening up. The test
    // was left over from the old polarity (5 = cocoon since 06/09/2026):
    // it put the never-played on top of a cocoon (Joel, 11/09/2026)
    if comfort.value() <= 1 {
        vec![second_bloc, habitues_bloc]
    } else {
        vec![habitues_bloc, second_bloc]
    }
}

/// How the collection is ordered: what is known best, alphabetical, what
/// has not been played for a long time.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Order {
    Familiarity,
    Alphabetical,
    LastPlayed,
}

/// An artist of the collection.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Artist {
    /// `None` without a card: listed, but no seed — branches come from the
    /// card, and saying so beats hiding it.
    pub slug: Option<String>,
    /// Its slug, or the one its card would have: where its preview opens.
    pub key: String,
    pub name: String,
    /// Familiarity on the 0–5 scale.
    pub familiarity: u8,
    /// Days since it last played, if it ever did.
    #[cfg_attr(feature = "ts", ts(type = "number | null"))]
    pub days: Option<i64>,
}

/// The whole collection: the catalog **and** the ranking, together —
/// ordered, the liked only if asked, filtered by a folded text (`rosalia`
/// finds ROSALÍA, Joel, 2026-09-29).
pub fn collection(catalog: &Catalog, learned: &Learned, order: Order, liked_only: bool, filter: &str) -> Vec<Artist> {
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut rows: Vec<Artist> = Vec::new();
    for (slug, card) in &catalog.cards {
        seen.insert(card.name.to_lowercase());
        seen.insert(slug.clone());
        rows.push(Artist {
            slug: Some(slug.clone()),
            key: slug.clone(),
            name: card.name.clone(),
            familiarity: (learned.familiarity01(slug, &card.name) * 5.0).round() as u8,
            days: learned.days_since(slug),
        });
    }
    for name in learned.ranked_names() {
        // by name, or by slug: Spotify still says "Kanye West" where the
        // card, at `kanye-west`, is named "Ye" — one row, not two (Joel,
        // 10/09/2026)
        if seen.contains(&name.to_lowercase()) || seen.contains(&crate::generate::slugify(name)) {
            continue;
        }
        rows.push(Artist {
            slug: None,
            key: crate::generate::slugify(name),
            name: name.clone(),
            familiarity: (learned.familiarity01("", name) * 5.0).round() as u8,
            days: None,
        });
    }
    // an excluded artist is out of my forkstify (0052), card or not
    rows.retain(|row| !learned.is_excluded(&row.key));
    match order {
        Order::Familiarity => {
            rows.sort_by(|a, b| b.familiarity.cmp(&a.familiarity).then_with(|| a.name.cmp(&b.name)))
        }
        Order::Alphabetical => rows.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase())),
        // most recently played first; those that never played close the
        // line, since they have no last play
        Order::LastPlayed => rows.sort_by(|a, b| {
            match (a.days, b.days) {
                (Some(x), Some(y)) => x.cmp(&y),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => std::cmp::Ordering::Equal,
            }
            .then_with(|| a.name.cmp(&b.name))
        }),
    }
    if liked_only {
        // an artist without a card is written under the slug of its name —
        // the same one the gestures use
        rows.retain(|artist| {
            let slug = artist.slug.clone().unwrap_or_else(|| crate::generate::slugify(&artist.name));
            learned.liked(&slug, &artist.name)
        });
    }
    if !filter.is_empty() {
        let needle = crate::generate::fold_text(filter);
        rows.retain(|artist| crate::generate::fold_text(&artist.name).contains(&needle));
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::Card;
    use std::collections::HashMap;

    fn card_of(name: &str) -> Card {
        Card {
            name: name.into(),
            mbid: None,
            spotify: None,
            tags: Vec::new(),
            tops: vec![format!("{name} — one")],
            doors: Vec::new(),
            links: Vec::new(),
            begin: None,
            end: None,
            origin: None,
            description: None,
        }
    }

    fn catalog() -> Catalog {
        let card = |name: &str| Card {
            name: name.into(),
            mbid: None,
            spotify: None,
            tags: Vec::new(),
            tops: vec![format!("{name} — one")],
            doors: Vec::new(),
            links: Vec::new(),
            begin: None,
            end: None,
            origin: None,
            description: None,
        };
        Catalog {
            cards: HashMap::from([("air".to_string(), card("Air")), ("idles".to_string(), card("IDLES"))]),
            proximities: HashMap::new(),
            vectors: HashMap::new(),
            replaced: Default::default(),
        }
    }

    /// 2026-09-30: the two regulars are drawn among the most familiar
    /// rather than being the top two, so the home does not open on the
    /// same pair for ever — and a pool of one gives that one every time.
    #[test]
    fn the_regulars_are_drawn_among_the_most_familiar() {
        let catalog = Catalog {
            cards: HashMap::from([
                ("the-cure".to_string(), card_of("The Cure")),
                ("siouxsie".to_string(), card_of("Siouxsie")),
                ("joy-division".to_string(), card_of("Joy Division")),
                ("nobody".to_string(), card_of("Nobody")),
            ]),
            proximities: HashMap::new(),
            vectors: HashMap::new(),
            replaced: Default::default(),
        };
        let mut learned = Learned::blank();
        for (slug, plays) in [("the-cure", 20), ("siouxsie", 12), ("joy-division", 6)] {
            for _ in 0..plays {
                learned.played(slug, "a track");
            }
        }
        let familiar = |learned: &Learned| {
            let mut all: Vec<(&String, f32)> = catalog
                .cards
                .iter()
                .map(|(slug, card)| (slug, learned.familiarity01(slug, &card.name)))
                .collect();
            all.sort_by(|a, b| b.1.total_cmp(&a.1));
            all
        };
        // over many draws the three come up, so the pair is not fixed…
        let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
        for _ in 0..200 {
            let drawn = draw_regulars(&catalog, &learned, &familiar(&learned));
            assert_eq!(drawn.artists.len(), 2, "two doors, always");
            assert_ne!(drawn.artists[0], drawn.artists[1], "never the same one twice");
            seen.extend(drawn.artists.iter().cloned());
        }
        assert!(seen.len() >= 3, "only {seen:?} ever came up");
        // …and every one of them is someone actually played: an artist
        // with no plays is not a regular
        assert!(!seen.contains("nobody"), "{seen:?}");
    }

    /// ecran-d-accueil.md: the cocoon puts the regulars first, the
    /// exploration the neglected — it was the other way round.
    #[test]
    fn the_cocoon_puts_the_regulars_first() {
        let learned = Learned::blank();
        let titles = |comfort: u8| -> Vec<Block> {
            doors(&catalog(), &learned, Comfort::new(comfort), &Regulars::default())
                .into_iter()
                .map(|(t, _)| t)
                .collect()
        };
        assert_eq!(titles(5)[0], Block::Regulars);
        assert_eq!(titles(3)[0], Block::Regulars);
        assert_eq!(titles(1)[0], Block::NeverPlayed);
        assert_eq!(titles(0)[0], Block::NeverPlayed);
    }
}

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
    /// Little known, `hops` links from `from`, an artist known well — the
    /// app's "far from your habits" (0061).
    Far { hops: u8, from: String },
    /// Added to my forkstify this many days ago — "new in my catalog"
    /// (0061).
    Added {
        #[cfg_attr(feature = "ts", ts(type = "number"))]
        days: i64,
    },
    /// A card nobody decided on yet (0053) — "to discover" (0061).
    ToDiscover,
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

/// The kinds of the app's five doors (0061), the closest first: the
/// order they come in from comfort 3 up; below 3, the other way round.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    Regular,
    Neglected,
    New,
    Far,
    Discover,
}

const CLOSE_FIRST: [Kind; 5] = [Kind::Regular, Kind::Neglected, Kind::New, Kind::Far, Kind::Discover];

/// The app's home (0061): five doors, a kind each, in the order the dial
/// decides (0012 §4). A kind with no one to offer gives its place to the
/// next ones in that order, so there are five as long as the catalog
/// holds five artists. `draw` makes the choice inside each kind: the same
/// draw gives the same doors, so `1`…`5` pick what is on screen, and
/// "other doors" is a new draw. `leave_out` is the artist of the journey
/// to resume, offered above the doors already.
pub fn five(catalog: &Catalog, learned: &Learned, comfort: Comfort, draw: u64, leave_out: Option<&str>) -> Vec<Door> {
    let t = crate::config::tuning();
    let mut rng = StdRng::seed_from_u64(draw);
    let open: Vec<(&String, &crate::catalog::Card, f32)> = catalog
        .cards
        .iter()
        .filter(|(slug, _)| !learned.is_excluded(slug) && Some(slug.as_str()) != leave_out)
        .map(|(slug, card)| (slug, card, learned.familiarity01(slug, &card.name)))
        .collect();
    let door = |slug: &str, why: Why| -> Door {
        let card = &catalog.cards[slug];
        Door {
            seed: Seed::Artist(slug.to_string()),
            label: card.name.clone(),
            artist: None,
            why,
            preview: card.tops.iter().take(1).map(|top| (top.clone(), card.name.clone())).collect(),
        }
    };

    // a regular: drawn among the most familiar, by familiarity
    let mut familiar: Vec<(&String, f32)> = open.iter().filter(|(_, _, f)| *f > 0.0).map(|(s, _, f)| (*s, *f)).collect();
    familiar.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    familiar.truncate(t.regulars_pool.max(2.0) as usize);
    let regular: Vec<Door> =
        drawn(familiar, &mut rng).into_iter().map(|slug| door(slug, Why::Familiarity(learned.familiarity01(slug, &catalog.cards[slug].name)))).collect();

    // not played for a while
    let mut neglected: Vec<(String, i64)> = learned
        .neglected(3.0, 90)
        .into_iter()
        .filter(|(slug, _)| catalog.cards.contains_key(slug) && !learned.is_excluded(slug) && Some(slug.as_str()) != leave_out)
        .collect();
    neglected.sort();
    let neglected: Vec<Door> =
        drawn(neglected.into_iter().map(|n| (n, 1.0)).collect(), &mut rng).into_iter().map(|(slug, months)| door(&slug, Why::Neglected { months })).collect();

    // new in my catalog: the latest added first
    let mut new: Vec<(&String, i64)> = open
        .iter()
        .filter_map(|(slug, _, _)| learned.added_days(slug).filter(|d| (*d as f32) <= t.new_days).map(|d| (*slug, d)))
        .collect();
    new.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(b.0)));
    let new: Vec<Door> = new.into_iter().map(|(slug, days)| door(slug, Why::Added { days })).collect();

    // far from your habits: little known, a few links from one known well
    let far: Vec<Door> = drawn(
        far_from_habits(catalog, learned, &open, t.far_known, t.far_little, t.far_hops as u8)
            .into_iter()
            .filter(|(slug, ..)| !crate::horizon::beyond(catalog, slug) || learned.is_added(slug, &catalog.cards[slug].name))
            .map(|f| (f, 1.0))
            .collect(),
        &mut rng,
    )
        .into_iter()
        .map(|(slug, hops, from)| door(&slug, Why::Far { hops, from: catalog.cards[&from].name.clone() }))
        .collect();

    // to discover: what nobody decided on, within the horizon (0087)
    let mut discover: Vec<(&String, f32)> = open
        .iter()
        .filter(|(slug, card, _)| !learned.is_added(slug, &card.name) && !crate::horizon::beyond(catalog, slug))
        .map(|(s, _, _)| (*s, 1.0))
        .collect();
    discover.sort_by(|a, b| a.0.cmp(b.0));
    let discover: Vec<Door> = drawn(discover, &mut rng).into_iter().map(|slug| door(slug, Why::ToDiscover)).collect();

    let order: Vec<Kind> = if comfort.value() >= 3 { CLOSE_FIRST.to_vec() } else { CLOSE_FIRST.iter().rev().copied().collect() };
    let mut lists: Vec<(Kind, std::collections::VecDeque<Door>)> = order
        .iter()
        .map(|kind| {
            let list = match kind {
                Kind::Regular => &regular,
                Kind::Neglected => &neglected,
                Kind::New => &new,
                Kind::Far => &far,
                Kind::Discover => &discover,
            };
            (*kind, list.iter().cloned().collect())
        })
        .collect();
    // one of each kind in turn, then again for the kinds that have more,
    // never the same artist twice
    let mut picked: Vec<(usize, Door)> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    while picked.len() < 5 {
        let before = picked.len();
        for (rank, (_, list)) in lists.iter_mut().enumerate() {
            while let Some(candidate) = list.pop_front() {
                if seen.insert(candidate.seed.slug().to_string()) {
                    picked.push((rank, candidate));
                    break;
                }
            }
            if picked.len() == 5 {
                break;
            }
        }
        if picked.len() == before {
            break;
        }
    }
    // a kind's second door sits beside its first
    picked.sort_by_key(|(rank, _)| *rank);
    picked.into_iter().map(|(_, door)| door).collect()
}

/// The little-known artists a few links from one known well, with how
/// many links and from whom — the nearest known one, ties by name. The
/// catalog's links, mine laid over (0055), both ways; `audience` is what
/// a service reports, not a tie (0026), and stays out.
fn far_from_habits(
    catalog: &Catalog,
    learned: &Learned,
    open: &[(&String, &crate::catalog::Card, f32)],
    known: f32,
    little: f32,
    hops: u8,
) -> Vec<(String, u8, String)> {
    let mut around: std::collections::HashMap<&str, Vec<&str>> = std::collections::HashMap::new();
    for (slug, card) in &catalog.cards {
        for link in card.links.iter().filter(|l| l.kind != crate::catalog::AUDIENCE && l.to != *slug && catalog.cards.contains_key(&l.to)) {
            around.entry(slug.as_str()).or_default().push(link.to.as_str());
            around.entry(link.to.as_str()).or_default().push(slug.as_str());
        }
    }
    for next in around.values_mut() {
        next.sort();
        next.dedup();
    }
    // from every artist known well at once, the nearest first
    let mut sources: Vec<&str> = catalog
        .cards
        .iter()
        .filter(|(slug, card)| !learned.is_excluded(slug) && learned.familiarity01(slug, &card.name) >= known)
        .map(|(slug, _)| slug.as_str())
        .collect();
    sources.sort();
    let mut reached: std::collections::HashMap<&str, (u8, &str)> = sources.iter().map(|s| (*s, (0, *s))).collect();
    let mut wave: Vec<&str> = sources;
    for depth in 1..=hops {
        let mut next_wave = Vec::new();
        for slug in &wave {
            let from = reached[slug].1;
            for next in around.get(slug).map(Vec::as_slice).unwrap_or(&[]) {
                if !reached.contains_key(next) {
                    reached.insert(next, (depth, from));
                    next_wave.push(*next);
                }
            }
        }
        next_wave.sort();
        wave = next_wave;
    }
    let mut far: Vec<(String, u8, String)> = open
        .iter()
        .filter(|(slug, card, f)| *f < little && learned.is_added(slug, &card.name))
        .filter_map(|(slug, _, _)| reached.get(slug.as_str()).filter(|(d, _)| *d > 0).map(|(d, from)| ((*slug).clone(), *d, from.to_string())))
        .collect();
    far.sort();
    far
}

/// Every item, drawn one after another by weight: the heaviest tend to
/// come first, none is ever left out.
fn drawn<T>(mut items: Vec<(T, f32)>, rng: &mut impl Rng) -> Vec<T> {
    let mut out = Vec::with_capacity(items.len());
    while !items.is_empty() {
        let pick = WeightedIndex::new(items.iter().map(|(_, w)| w.max(0.01))).map_or(0, |dist| dist.sample(rng));
        out.push(items.swap_remove(pick).0);
    }
    out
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
    /// In my forkstify (0053): the search offers to add it when it is not.
    pub added: bool,
    /// An artist of the names index without a card (0088): its MBID —
    /// what its card is made from — and what tells it from a homonym.
    pub mbid: Option<String>,
    pub about: Option<String>,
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
            added: learned.is_added(slug, &card.name),
            mbid: None,
            about: None,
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
            added: learned.is_added("", name),
            mbid: None,
            about: None,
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
            latin: None,
            original: None,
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
            latin: None,
            original: None,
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
            horizon: None,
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
            horizon: None,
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

    fn linked(name: &str, links: &[(&str, &str)]) -> Card {
        let mut card = card_of(name);
        card.links = links
            .iter()
            .map(|(to, kind)| crate::catalog::Link { to: to.to_string(), kind: kind.to_string(), note: None, proximity: None, mine: false, patch: None })
            .collect();
        card
    }

    /// The Cure known well, Siouxsie one link away and Bauhaus two, both
    /// barely heard; Drake tied only by `audience`; Joy Division neglected;
    /// Lamb added today; Mount Kimbie nobody decided on.
    fn home() -> (Catalog, Learned) {
        let catalog = Catalog {
            cards: HashMap::from([
                ("the-cure".to_string(), linked("The Cure", &[("siouxsie", "similar"), ("drake", "audience")])),
                ("siouxsie".to_string(), linked("Siouxsie", &[("bauhaus", "scene")])),
                ("bauhaus".to_string(), card_of("Bauhaus")),
                ("drake".to_string(), card_of("Drake")),
                ("joy-division".to_string(), card_of("Joy Division")),
                ("lamb".to_string(), card_of("Lamb")),
                ("mount-kimbie".to_string(), card_of("Mount Kimbie")),
            ]),
            proximities: HashMap::new(),
            vectors: HashMap::new(),
            replaced: Default::default(),
            horizon: None,
        };
        let mut learned = Learned::blank().with_library(&[("the-cure", 100.0), ("siouxsie", 10.0), ("bauhaus", 5.0), ("drake", 1.0)]);
        learned.add_artist("joy-division");
        for _ in 0..6 {
            learned.played("joy-division", "Atmosphere");
        }
        learned.age(200);
        learned.add_artist("lamb");
        (catalog, learned)
    }

    /// 0061: little known, counted in links from the nearest artist known
    /// well, both ways; an `audience` tie is no tie (0026).
    #[test]
    fn far_from_habits_counts_links_from_the_known() {
        let (catalog, learned) = home();
        let open: Vec<(&String, &Card, f32)> =
            catalog.cards.iter().map(|(slug, card)| (slug, card, learned.familiarity01(slug, &card.name))).collect();
        let far = far_from_habits(&catalog, &learned, &open, 0.6, 0.2, 3);
        assert_eq!(
            far,
            vec![("bauhaus".to_string(), 2, "the-cure".to_string()), ("siouxsie".to_string(), 1, "the-cure".to_string())]
        );
        assert_eq!(far_from_habits(&catalog, &learned, &open, 0.6, 0.2, 1).len(), 1, "one link at most");
    }

    /// 0061: five doors, never the same artist twice, the close kinds first
    /// in the cocoon and the far ones first wide open; the same draw gives
    /// the same doors; the journey to resume is left out.
    #[test]
    fn five_doors_in_the_order_the_dial_decides() {
        let (catalog, learned) = home();
        let kind = |door: &Door| match door.why {
            Why::Familiarity(_) => "regular",
            Why::Neglected { .. } => "neglected",
            Why::Added { .. } => "new",
            Why::Far { .. } => "far",
            Why::ToDiscover => "discover",
            _ => "other",
        };
        for draw in 0..40 {
            for comfort in [5, 3, 0] {
                let doors = five(&catalog, &learned, Comfort::new(comfort), draw, None);
                assert_eq!(doors.len(), 5, "{comfort}");
                let slugs: std::collections::HashSet<&str> = doors.iter().map(|d| d.seed.slug()).collect();
                assert_eq!(slugs.len(), 5, "no artist twice");
                assert!(!slugs.contains("drake") || kind(doors.iter().find(|d| d.seed.slug() == "drake").unwrap()) == "regular");
                let (first, last) = (kind(&doors[0]), kind(&doors[4]));
                if comfort >= 3 {
                    assert_eq!((first, last), ("regular", "discover"));
                } else {
                    assert_eq!((first, last), ("discover", "regular"));
                }
            }
            assert_eq!(
                five(&catalog, &learned, Comfort::new(5), draw, None),
                five(&catalog, &learned, Comfort::new(5), draw, None),
                "the same draw, the same doors"
            );
        }
        let new = five(&catalog, &learned, Comfort::new(5), 7, None);
        assert!(new.iter().any(|d| d.seed.slug() == "lamb" && d.why == Why::Added { days: 0 }));
        assert!(new.iter().any(|d| d.seed.slug() == "mount-kimbie" && d.why == Why::ToDiscover));
        let resumed = five(&catalog, &learned, Comfort::new(5), 7, Some("lamb"));
        assert!(resumed.iter().all(|d| d.seed.slug() != "lamb"), "the journey to resume is not a door");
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

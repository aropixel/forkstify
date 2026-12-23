//! The journey by album (0063): a whole album in its order, then a fork of
//! three albums — the other albums of the artist that plays, and those of
//! the artists tied to it — each with its reason, weighed by the comfort
//! dial on how familiar the album is.
use crate::catalog::{Catalog, AUDIENCE};
use crate::discography::{Tail, TailTrack};
use crate::engine::{Branch, Comfort, Stop};
use crate::learned::Learned;
use crate::reason::Reason;
use rand::distributions::WeightedIndex;
use rand::prelude::*;
use std::collections::HashSet;

/// How many albums the fork offers.
pub const BRANCHES: usize = 3;

/// Under this many tracks a release is a single, not an EP: it stays out.
const EP_TRACKS: usize = 4;

/// One album of an artist's discography, its tracks in the record's order.
pub struct Album {
    pub title: String,
    pub tracks: Vec<TailTrack>,
}

/// The albums and EPs of an artist's harvested discography, the singles
/// left out, newest first.
pub fn of(tail: &Tail, slug: &str) -> Vec<Album> {
    let mut albums: Vec<Album> = Vec::new();
    for track in tail.of(slug) {
        match albums.iter_mut().find(|a| a.title == track.album) {
            Some(album) => album.tracks.push(track.clone()),
            None => albums.push(Album { title: track.album.clone(), tracks: vec![track.clone()] }),
        }
    }
    for album in &mut albums {
        album.tracks.sort_by_key(|t| (t.disc, t.number));
        // the same song twice on one record is a harvest's double
        let mut seen = HashSet::new();
        album.tracks.retain(|t| seen.insert(t.uri.clone()));
    }
    albums.retain(|a| !a.title.is_empty() && (!a.tracks[0].single || a.tracks.len() >= EP_TRACKS));
    albums.sort_by(|a, b| b.tracks[0].released.cmp(&a.tracks[0].released).then(a.title.cmp(&b.title)));
    albums
}

/// How many times a record was heard whole, read from its tracks' plays:
/// the plays of the track at the share `album_heard_share` — 60% of a ten
/// track album heard 4 times or more is heard whole 4 times. What the
/// "albums" entry offers before any album is liked, and shows beside the
/// album's own count, which only a journey by album makes.
pub fn whole(mut plays: Vec<f64>, share: f32) -> f64 {
    if plays.is_empty() {
        return 0.0;
    }
    plays.sort_by(|a, b| b.total_cmp(a));
    let at = ((share as f64 * plays.len() as f64 - 1e-6).ceil() as usize).clamp(1, plays.len()) - 1;
    plays[at]
}

/// The artists tied to `slug` by a link either way, but `audience` (0026),
/// with the link's type and strength.
pub fn tied(catalog: &Catalog, slug: &str) -> Vec<(String, String, u8)> {
    let strength = |link: &crate::catalog::Link| {
        link.proximity.or_else(|| catalog.proximities.get(&link.kind).copied()).unwrap_or(3).clamp(1, 5)
    };
    let mut out: Vec<(String, String, u8)> = Vec::new();
    if let Some(card) = catalog.cards.get(slug) {
        for link in card.links.iter().filter(|l| l.kind != AUDIENCE && l.to != slug && catalog.cards.contains_key(&l.to)) {
            out.push((link.to.clone(), link.kind.clone(), strength(link)));
        }
    }
    for (other, card) in &catalog.cards {
        if other == slug || out.iter().any(|(s, ..)| s == other) {
            continue;
        }
        if let Some(link) = card.links.iter().find(|l| l.to == slug && l.kind != AUDIENCE) {
            out.push((other.clone(), link.kind.clone(), strength(link)));
        }
    }
    out.sort();
    out
}

/// The tracks of an album as stops, its recordings named.
pub fn stops(catalog: &Catalog, tail: &Tail, learned: &Learned, slug: &str, name: &str, album: &Album) -> Vec<Stop> {
    album
        .tracks
        .iter()
        .map(|t| Stop {
            slug: slug.to_string(),
            artist: name.to_string(),
            title: t.title.clone(),
            source: crate::engine::source_of(catalog, tail, learned, slug, &t.title),
            head: None,
            encore: false,
            uri: Some(t.uri.clone()),
        })
        .collect()
}

/// The fork of a journey by album: up to three albums after `from`'s, one
/// per artist, drawn by weight without replacement. `heard` holds the
/// albums this journey already played, by artist and title.
pub fn propose(
    catalog: &Catalog,
    tail: &Tail,
    learned: &Learned,
    comfort: Comfort,
    from: &str,
    heard: &HashSet<(String, String)>,
    rng: &mut impl Rng,
) -> Vec<Branch> {
    let mut candidates = candidates(catalog, tail, learned, comfort, from, heard);
    let mut out: Vec<Branch> = Vec::new();
    while out.len() < BRANCHES && !candidates.is_empty() {
        let weights: Vec<f32> = candidates.iter().map(|b| b.weight.max(1e-4)).collect();
        let Ok(index) = WeightedIndex::new(&weights) else { break };
        let branch = candidates.swap_remove(index.sample(rng));
        // one album per artist among the three
        candidates.retain(|b| b.artists != branch.artists);
        out.push(branch);
    }
    out
}

/// Every album the fork may offer, weighed, in a stable order.
fn candidates(
    catalog: &Catalog,
    tail: &Tail,
    learned: &Learned,
    comfort: Comfort,
    from: &str,
    heard: &HashSet<(String, String)>,
) -> Vec<Branch> {
    let t = crate::config::tuning();
    // the artist that plays, as strong as a link can be, then its ties
    let mut artists: Vec<(String, Option<(String, String)>, u8)> = vec![(from.to_string(), None, 5)];
    let from_name = catalog.cards.get(from).map(|c| c.name.clone()).unwrap_or_default();
    for (slug, kind, strength) in tied(catalog, from) {
        artists.push((slug, Some((from_name.clone(), kind)), strength));
    }
    let mut candidates: Vec<Branch> = Vec::new();
    for (slug, tie, strength) in artists {
        if learned.is_excluded(&slug) {
            continue;
        }
        let Some(card) = catalog.cards.get(&slug) else { continue };
        for album in of(tail, &slug) {
            if heard.contains(&(slug.clone(), album.title.clone())) {
                continue;
            }
            let liked = learned.album_liked(&slug, &album.title);
            let (_, days) = learned.album_stats(&slug, &album.title);
            let familiarity = learned.album_familiarity01(&slug, &card.name, &album.title);
            let mut weight = strength as f32 * comfort.favours(familiarity) * learned.album_freshness(&slug, &album.title);
            if liked {
                weight *= t.album_liked_weight;
            }
            let (from, kind) = match &tie {
                Some((from, kind)) => (Some(from.clone()), Some(kind.clone())),
                None => (None, None),
            };
            candidates.push(Branch {
                label: album.title.clone(),
                reason: Reason::Album { from, kind, days, liked },
                artists: vec![slug.clone()],
                stops: stops(catalog, tail, learned, &slug, &card.name, &album),
                weight,
            });
        }
    }
    // a stable order before the draw: the same state draws the same way
    candidates.sort_by(|a, b| a.artists.cmp(&b.artists).then(a.label.cmp(&b.label)));
    candidates
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{Card, Link};
    use std::collections::HashMap;

    fn card(name: &str, links: &[(&str, &str)]) -> Card {
        let mut card: Card = toml::from_str(&format!("format = 1\nname = \"{name}\"\nmbid = \"x\"\n")).unwrap();
        card.links = links
            .iter()
            .map(|(to, kind)| Link { to: to.to_string(), kind: kind.to_string(), note: None, proximity: Some(4), mine: false, patch: None })
            .collect();
        card
    }

    fn track(album: &str, title: &str, number: u32, released: &str, single: bool) -> TailTrack {
        TailTrack {
            title: title.into(),
            uri: format!("spotify:track:{album}-{title}"),
            album: album.into(),
            released: released.into(),
            number,
            duration_ms: 1,
            single,
            disc: 1,
            cover: None,
        }
    }

    fn world() -> (Catalog, Tail, Learned) {
        let catalog = Catalog {
            cards: HashMap::from([
                ("stupeflip".to_string(), card("Stupeflip", &[("odezenne", "scene"), ("drake", "audience")])),
                ("odezenne".to_string(), card("Odezenne", &[])),
                ("drake".to_string(), card("Drake", &[])),
            ]),
            proximities: HashMap::new(),
            vectors: HashMap::new(),
            replaced: Default::default(),
            horizon: None,
        };
        let mut tail = Tail::blank();
        tail.put(
            "stupeflip",
            vec![
                track("Hypnoflip Invasion", "Stupeflip Vite", 2, "2011", false),
                track("Hypnoflip Invasion", "The Antidote", 1, "2011", false),
                track("Terrora", "Terrora", 1, "2022", false),
                track("Terrora", "Stup Religion", 2, "2022", false),
                track("Stup Forever", "Stup Forever", 1, "2020", true),
            ],
        );
        tail.put("odezenne", vec![track("Au baccara", "Bleu fuchsia", 1, "2018", false)]);
        tail.put("drake", vec![track("Views", "Hotline Bling", 1, "2016", false)]);
        (catalog, tail, Learned::blank())
    }

    /// An album in its order, the singles out, the newest first.
    #[test]
    fn an_artists_albums_in_their_order() {
        let (_, tail, _) = world();
        let albums = of(&tail, "stupeflip");
        assert_eq!(albums.iter().map(|a| a.title.as_str()).collect::<Vec<_>>(), vec!["Terrora", "Hypnoflip Invasion"]);
        assert_eq!(albums[1].tracks[0].title, "The Antidote");
    }

    /// The fork: the artist's other albums and its tied artists', never
    /// `audience`, never an album heard in this journey, one per artist.
    #[test]
    fn the_fork_offers_the_artists_and_its_ties_albums() {
        let (catalog, tail, learned) = world();
        let heard = HashSet::from([("stupeflip".to_string(), "Terrora".to_string())]);
        let mut rng = StdRng::seed_from_u64(1);
        let branches = propose(&catalog, &tail, &learned, Comfort::new(3), "stupeflip", &heard, &mut rng);
        let mut got: Vec<(&str, &str)> = branches.iter().map(|b| (b.artists[0].as_str(), b.label.as_str())).collect();
        got.sort();
        assert_eq!(got, vec![("odezenne", "Au baccara"), ("stupeflip", "Hypnoflip Invasion")]);
        let odezenne = branches.iter().find(|b| b.artists[0] == "odezenne").unwrap();
        assert_eq!(odezenne.reason, Reason::Album { from: Some("Stupeflip".into()), kind: Some("scene".into()), days: None, liked: false });
        assert_eq!(odezenne.stops[0].uri.as_deref(), Some("spotify:track:Au baccara-Bleu fuchsia"));
    }

    /// The dial weighs the albums: in the cocoon the liked record far
    /// above the one never heard, wide open much less so.
    #[test]
    fn the_dial_weighs_the_albums() {
        let (catalog, tail, mut learned) = world();
        learned.like_album("stupeflip", "Terrora");
        let heard = HashSet::new();
        let ratio = |comfort: u8| {
            let all = candidates(&catalog, &tail, &learned, Comfort::new(comfort), "stupeflip", &heard);
            let w = |title: &str| all.iter().find(|b| b.label == title).unwrap().weight;
            w("Terrora") / w("Hypnoflip Invasion")
        };
        assert!(ratio(5) > 2.0, "cocoon: {}", ratio(5));
        assert!(ratio(0) < ratio(5), "open: {} vs {}", ratio(0), ratio(5));
    }

    /// An album counts listened once most of it played, once (0063).
    #[test]
    fn an_album_counts_heard_past_the_share() {
        let mut album = crate::session::AlbumHeard {
            slug: "stupeflip".into(),
            title: "Terrora".into(),
            tracks: (1..=10).map(|n| format!("t{n}")).collect(),
            played: 0,
            counted: false,
        };
        let crossed: Vec<bool> = (0..10).map(|_| album.track_played(0.6)).collect();
        assert_eq!(crossed.iter().position(|c| *c), Some(5), "the sixth track of ten");
        assert_eq!(crossed.iter().filter(|c| **c).count(), 1, "counted once");
    }

    /// The fork draws only among what it shows, by weight, and every
    /// album on show can be drawn: the end of an album with nothing
    /// chosen takes one of them (`auto_advance`).
    #[test]
    fn the_end_of_an_album_draws_among_the_three() {
        let (catalog, tail, learned) = world();
        let heard = HashSet::new();
        let branches = propose(&catalog, &tail, &learned, Comfort::new(3), "stupeflip", &heard, &mut StdRng::seed_from_u64(3));
        assert!(!branches.is_empty() && branches.len() <= BRANCHES);
        assert!(branches.iter().all(|b| b.weight > 0.0 && !b.stops.is_empty()));
    }

    /// Heard whole from its tracks: the plays where the share is reached.
    #[test]
    fn a_record_heard_whole_from_its_tracks() {
        let plays = vec![5.0, 4.0, 4.0, 3.0, 2.0, 0.0, 0.0, 6.0, 4.0, 1.0];
        assert_eq!(whole(plays, 0.6), 3.0, "the sixth most played of ten");
        assert_eq!(whole(vec![2.0], 0.6), 2.0);
        assert_eq!(whole(Vec::new(), 0.6), 0.0);
    }

    /// Heard lately, an album steps back (0012 §2).
    #[test]
    fn an_album_heard_lately_steps_back() {
        let (catalog, tail, mut learned) = world();
        let heard = HashSet::new();
        let before = candidates(&catalog, &tail, &learned, Comfort::new(3), "stupeflip", &heard);
        learned.album_listened("stupeflip", "Terrora");
        let after = candidates(&catalog, &tail, &learned, Comfort::new(3), "stupeflip", &heard);
        let w = |all: &[Branch]| all.iter().find(|b| b.label == "Terrora").unwrap().weight;
        assert!(w(&after) < w(&before) * 0.2, "{} vs {}", w(&after), w(&before));
    }
}

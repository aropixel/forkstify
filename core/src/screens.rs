//! What a screen asks the core (0033 §3, "replies for what is asked"): the
//! home, an artist's card, an album. A question is read-only and answered
//! at once from what the session holds; a discography still being
//! harvested says so, and its arrival is an answer the interface hears
//! (`Answer::Discography`), after which it asks again.

use crate::discography::{find, TailTrack};
use crate::doors::{self, Block, Door};
use crate::engine::Stop;
use crate::session::Session;

/// What a screen asks.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Question {
    Home,
    /// The collection, filtered by a folded text ("" for all of it).
    Collection { filter: String },
    Artist { slug: String },
    Album { slug: String, title: String },
}

/// What the core answers.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum Reply {
    Home(Home),
    Collection(Vec<doors::Artist>),
    Artist(ArtistCard),
    Album(AlbumCard),
    /// No such card, or no such album.
    Unknown,
}

/// The home: the journey to resume, the doors in, the collection.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Home {
    pub resume: Option<Resume>,
    /// In the order comfort decides (0012 §4).
    pub blocks: Vec<DoorBlock>,
    /// The liked artists, by familiarity — the first of them.
    pub collection: Vec<doors::Artist>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct DoorBlock {
    pub block: Block,
    pub doors: Vec<Door>,
}

/// The saved journey, as the home offers it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Resume {
    pub artist: String,
    pub title: String,
    /// Where it stopped: the number of the track, from 1.
    pub at: usize,
    pub total: usize,
    /// What it stopped on, and what came next.
    pub stops: Vec<Stop>,
}

/// An artist's card, as the card "C" shows it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ArtistCard {
    pub slug: String,
    pub name: String,
    pub tags: Vec<String>,
    pub description: Option<String>,
    pub begin: Option<String>,
    pub origin: Option<String>,
    pub liked: bool,
    pub banned: bool,
    /// Familiarity, 0–5.
    pub familiarity: u8,
    pub tops: Vec<Top>,
    /// The typed links of the card — shared with everyone.
    pub links: Vec<LinkRow>,
    /// The connections that are yours only (`mine`).
    pub connections: Vec<LinkRow>,
    /// The releases, newest first.
    pub releases: Vec<Release>,
    /// The discography is still being harvested.
    pub loading: bool,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Top {
    pub title: String,
    pub album: Option<String>,
    pub cover: Option<String>,
    pub uri: Option<String>,
    pub liked: bool,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct LinkRow {
    pub kind: String,
    /// The other artist's slug, and their name when they have a card.
    pub to: String,
    pub name: String,
    pub carded: bool,
    pub proximity: u8,
    pub note: Option<String>,
}

/// One release, as a tile.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Release {
    pub title: String,
    pub year: Option<u16>,
    pub single: bool,
    pub cover: Option<String>,
    pub tracks: usize,
    pub tops: usize,
    pub liked: usize,
    pub plays: u32,
}

/// An album, as the album card shows it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AlbumCard {
    pub slug: String,
    pub artist: String,
    pub release: Release,
    pub tracks: Vec<AlbumTrack>,
    /// The artist's other releases, newest first.
    pub others: Vec<Release>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct AlbumTrack {
    pub title: String,
    /// The exact string of the card when this track is a top there — the
    /// one a removal targets.
    pub card_top: Option<String>,
    pub disc: u32,
    pub number: u32,
    pub duration_ms: u32,
    pub uri: Option<String>,
    pub liked: bool,
    pub banned: bool,
    pub plays: u32,
}

impl Session {
    /// Answer a screen's question (0033 §3).
    pub fn ask(&mut self, question: Question) -> Reply {
        match question {
            Question::Home => Reply::Home(self.home()),
            Question::Collection { filter } => {
                Reply::Collection(doors::collection(&self.catalog, &self.learned, doors::Order::Familiarity, false, &filter))
            }
            Question::Artist { slug } => self.artist_card(&slug).map_or(Reply::Unknown, Reply::Artist),
            Question::Album { slug, title } => self.album_card(&slug, &title).map_or(Reply::Unknown, Reply::Album),
        }
    }

    fn regulars(&mut self) -> &doors::Regulars {
        if self.regulars.is_none() {
            self.regulars = Some(doors::regulars_of(&self.catalog, &self.learned));
        }
        self.regulars.as_ref().unwrap()
    }

    /// The home's doors, flat — what "start at random" draws among.
    pub fn home_doors(&mut self) -> Vec<(Block, Vec<Door>)> {
        self.regulars();
        doors::doors(&self.catalog, &self.learned, self.comfort, self.regulars.as_ref().unwrap())
    }

    fn home(&mut self) -> Home {
        let resume = crate::journey::recall().and_then(|saved| {
            let current = saved.current.clone()?;
            let mut stops = vec![current];
            stops.extend(saved.queue.iter().take(3).cloned());
            Some(Resume {
                artist: saved.name.clone(),
                title: saved.title.clone(),
                at: saved.past.len() + 1,
                total: saved.past.len() + 1 + saved.queue.len(),
                stops,
            })
        });
        let blocks = self.home_doors().into_iter().map(|(block, doors)| DoorBlock { block, doors }).collect();
        let mut collection = doors::collection(&self.catalog, &self.learned, doors::Order::Familiarity, true, "");
        collection.truncate(8);
        Home { resume, blocks, collection }
    }

    /// The tail of a card, harvested if it is not there yet: the card
    /// opens on what is known, the discography comes behind.
    fn tail_for(&mut self, slug: &str) -> bool {
        if self.tail.has(slug) && !self.tail.dated(slug) {
            self.forget_tail(slug);
        }
        if self.tail.has(slug) && self.tail.fresh(slug) {
            return false;
        }
        match self.harvest(slug, true) {
            Ok(known) => !known,
            Err(_) => self.releasing.contains(slug),
        }
    }

    fn releases_of(&self, slug: &str) -> Vec<Release> {
        let card = &self.catalog.cards[slug];
        let screen = crate::explore::Explore::open(slug, card, self.tail.of(slug), &self.learned, None);
        let tail = self.tail.of(slug);
        let mut releases: Vec<Release> = screen
            .albums
            .iter()
            .filter(|album| !album.orphan)
            .map(|album| Release {
                title: album.title.clone(),
                year: album.year,
                single: album.single,
                cover: tail.iter().find(|t| t.album == album.title).and_then(|t| t.cover.clone()),
                tracks: album.tracks.len(),
                tops: album.tops(),
                liked: album.liked(),
                plays: album.plays().round() as u32,
            })
            .collect();
        // newest first, albums ahead of singles of the same year
        releases.sort_by(|a, b| b.year.cmp(&a.year).then(a.single.cmp(&b.single)));
        releases
    }

    fn artist_card(&mut self, slug: &str) -> Option<ArtistCard> {
        self.catalog.cards.get(slug)?;
        let loading = self.tail_for(slug);
        let card = &self.catalog.cards[slug];
        let wanted = card.tops.iter().map(|t| (slug.to_string(), t.clone(), card.name.clone(), None)).collect();
        self.want_art(wanted);
        let card = &self.catalog.cards[slug];
        let tail: &[TailTrack] = self.tail.of(slug);
        let tops = card
            .tops
            .iter()
            .map(|title| {
                let found = find(tail, title);
                let uri = found.map(|t| t.uri.clone());
                let art = self.art_of(title, &card.name, uri.as_ref());
                Top {
                    title: title.clone(),
                    album: found.map(|t| t.album.clone()).or_else(|| art.map(|a| a.album.clone())),
                    cover: found.and_then(|t| t.cover.clone()).or_else(|| art.and_then(|a| a.cover.clone())),
                    uri: uri.or_else(|| self.known.get(&(title.clone(), card.name.clone())).cloned()),
                    liked: self.learned.track_liked(slug, title),
                }
            })
            .collect();
        let row = |link: &crate::catalog::Link| LinkRow {
            kind: link.kind.clone(),
            to: link.to.clone(),
            name: self.catalog.cards.get(&link.to).map_or(link.to.clone(), |c| c.name.clone()),
            carded: self.catalog.cards.contains_key(&link.to),
            proximity: self.catalog.proximity(link),
            note: link.note.clone(),
        };
        let mine = |link: &&crate::catalog::Link| link.kind == crate::catalog::MINE;
        Some(ArtistCard {
            slug: slug.to_string(),
            name: card.name.clone(),
            tags: card.tags.clone(),
            description: card.description.clone(),
            begin: card.begin.clone(),
            origin: card.origin.clone(),
            liked: self.learned.liked(slug, &card.name),
            banned: self.learned.artist_is_banned(slug),
            familiarity: (self.learned.familiarity01(slug, &card.name) * 5.0).round() as u8,
            tops,
            links: card.links.iter().filter(|l| !mine(l)).map(row).collect(),
            connections: card.links.iter().filter(mine).map(row).collect(),
            releases: self.releases_of(slug),
            loading,
        })
    }

    fn album_card(&mut self, slug: &str, title: &str) -> Option<AlbumCard> {
        self.catalog.cards.get(slug)?;
        self.tail_for(slug);
        let card = &self.catalog.cards[slug];
        let screen = crate::explore::Explore::open(slug, card, self.tail.of(slug), &self.learned, None);
        let album = screen.albums.iter().find(|a| a.title == title && !a.orphan)?;
        let mut tracks: Vec<AlbumTrack> = album
            .tracks
            .iter()
            .map(|t| AlbumTrack {
                title: t.title.clone(),
                card_top: t.card_top.clone(),
                disc: t.disc,
                number: t.number,
                duration_ms: t.duration_ms,
                uri: t.uri.clone(),
                liked: t.liked,
                banned: t.banned,
                plays: t.plays.round() as u32,
            })
            .collect();
        tracks.sort_by_key(|t| (t.disc, t.number));
        let releases = self.releases_of(slug);
        let release = releases.iter().find(|r| r.title == title)?.clone();
        Some(AlbumCard {
            slug: slug.to_string(),
            artist: card.name.clone(),
            release,
            tracks,
            others: releases.into_iter().filter(|r| r.title != title).collect(),
        })
    }
}

//! The **discography** screen (`ad`, `:discography`) — mockup 1a of
//! `Discographie.dc.html`, decided by Joel on 07/09/2026.
//!
//! It comes from an observation: edits (0013) only apply to the track that
//! is playing, so straightening an artist's tops would mean sanding it down
//! in full. Here everything is seen at once — and above all **which album
//! carries the plays**, the real question when you only like one record
//! out of twelve.
//!
//! Three choices of form, which explain the code:
//!
//! * **Albums are folded.** A hundred and eighty-seven tracks become twelve
//!   lines, and only the album under the cursor opens. A discography is not
//!   read, it is skimmed.
//! * **Edits accumulate and leave in a single commit** (⏎). Five in a row
//!   happen: five commits for a single thought do not read well. It is the
//!   opposite of a measure (`tl`, `tb`), which is silent, immediate, and
//!   swept up by 0017 on its own.
//! * **Nothing is rewritten here**: the screen prepares, `Session::set_tops`
//!   writes. The module knows neither the disk nor git.

use crate::catalog::Card;
use crate::discography::{clean_title, normalize, TailTrack};
use crate::learned::Learned;

/// The album order. Chronological is the order of memory; the other answers
/// "where do my plays go", which is the question we came to ask.
#[derive(Clone, Copy, PartialEq)]
pub enum Sort {
    Chrono,
    Plays,
}

/// The provenance filter — one key, not a menu: correcting the tops happens
/// on nine lines, not a hundred and eighty-seven.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Filter {
    All,
    Tops,
    Liked,
    Banned,
}

impl Filter {
    pub fn next(self) -> Filter {
        match self {
            Filter::All => Filter::Tops,
            Filter::Tops => Filter::Liked,
            Filter::Liked => Filter::Banned,
            Filter::Banned => Filter::All,
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Filter::All => "all",
            Filter::Tops => "♪ tops",
            Filter::Liked => "♥ liked",
            Filter::Banned => "⊘ banned",
        }
    }
}

pub struct Track {
    /// The readable title — Spotify's, or the card's for a top the
    /// discography does not return.
    pub title: String,
    /// The **exact** string of the card when this track is a top there. It
    /// is not always Spotify's, and it is the one a removal must target —
    /// otherwise `remove_top` finds nothing while the ♪ shows.
    pub card_top: Option<String>,
    /// The disc, on a release of several: the record's order is (disc,
    /// number), the number restarting on each disc.
    pub disc: u32,
    pub number: u32,
    pub duration_ms: u32,
    /// The recording this row plays — the queue takes it as is, so `e` on
    /// a live album plays the live take. None for a top the discography
    /// does not return.
    pub uri: Option<String>,
    pub liked: bool,
    pub banned: bool,
    pub plays: f64,
    pub days: Option<i64>,
}

impl Track {
    pub fn is_top(&self) -> bool {
        self.card_top.is_some()
    }
}

pub struct Album {
    pub title: String,
    pub year: Option<u16>,
    pub single: bool,
    /// A top of the card the discography does not contain: typo, live
    /// version, compilation title. This is the "audit" half of the screen.
    pub orphan: bool,
    pub tracks: Vec<Track>,
}

impl Album {
    pub fn plays(&self) -> f64 {
        self.tracks.iter().map(|t| t.plays).sum()
    }

    pub fn tops(&self) -> usize {
        self.tracks.iter().filter(|t| t.is_top()).count()
    }

    pub fn liked(&self) -> usize {
        self.tracks.iter().filter(|t| t.liked).count()
    }

    pub fn banned(&self) -> usize {
        self.tracks.iter().filter(|t| t.banned).count()
    }
}

/// A prepared edit, not yet written.
pub struct Pending {
    pub add: bool,
    /// The string to write in the card, or to remove from it.
    pub title: String,
    /// What justifies it, in three words — shown next to it.
    pub why: String,
}

/// Where we are. An **identity**, not a line number: folding an album
/// changes the number of lines above, and an index would not survive it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cursor {
    pub album: usize,
    pub track: Option<usize>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Row {
    Album(usize),
    Track(usize, usize),
}

pub struct Summary {
    pub albums: usize,
    pub titles: usize,
    pub tops: usize,
    pub liked: usize,
    pub banned: usize,
    pub tail: usize,
    pub plays: f64,
    /// How many albums carry the majority of plays, and what share.
    pub carrying: usize,
    pub carrying_pct: u32,
    pub never: usize,
}

pub struct Explore {
    pub slug: String,
    pub name: String,
    /// The raw material, kept to rebuild everything after a write or a
    /// measure: the in-memory catalog, for its part, does not move.
    raw: Vec<TailTrack>,
    tops: Vec<String>,
    stats: Vec<(String, f64, Option<i64>, bool, bool, Vec<String>)>,
    playing: Option<String>,
    pub albums: Vec<Album>,
    pub sort: Sort,
    pub filter: Filter,
    pub query: String,
    pub cursor: Cursor,
    /// The album under the cursor is open, unless everything was folded (`h`).
    pub folded: bool,
    pub pending: Vec<Pending>,
    /// What the screen just said — the notice line, at the bottom.
    pub notice: String,
    /// A first esc with pending edits does not close: it warns. That is the
    /// safeguard 1a has to have.
    pub confirm_close: bool,
    /// The discography is coming: the screen opened on the tops, the rest
    /// loads behind (Joel, 08/09/2026).
    pub loading: bool,
    /// One Spotify album alone, which the discography does not hold — what
    /// `tA` opens when the track's album is not there (Joel, 2026-11-17).
    /// No orphan tops, and a harvest does not replace it.
    pub lone: bool,
    /// The track to open on — its uri, its title — until the album that
    /// holds it is on screen: the match may still be coming.
    wanted: Option<(Option<String>, String)>,
}

impl Explore {
    pub fn open(
        slug: &str,
        card: &Card,
        tail: &[TailTrack],
        learned: &Learned,
        playing: Option<&str>,
    ) -> Explore {
        let mut screen = Explore {
            slug: slug.to_string(),
            name: card.name.clone(),
            raw: tail.to_vec(),
            tops: card.tops.clone(),
            stats: learned.track_table(slug),
            playing: playing.map(normalize),
            albums: Vec::new(),
            sort: Sort::Chrono,
            filter: Filter::All,
            query: String::new(),
            cursor: Cursor { album: 0, track: None },
            folded: false,
            pending: Vec::new(),
            notice: String::new(),
            confirm_close: false,
            loading: false,
            lone: false,
            wanted: None,
        };
        screen.build();
        screen
    }

    /// One Spotify album, alone: the screen `tA` opens when the
    /// discography does not hold the track's album.
    pub fn alone(
        slug: &str,
        name: &str,
        tops: &[String],
        tracks: &[TailTrack],
        learned: &Learned,
        playing: Option<&str>,
    ) -> Explore {
        let mut screen = Explore {
            slug: slug.to_string(),
            name: name.to_string(),
            raw: tracks.to_vec(),
            tops: tops.to_vec(),
            stats: learned.track_table(slug),
            playing: playing.map(normalize),
            albums: Vec::new(),
            sort: Sort::Chrono,
            filter: Filter::All,
            query: String::new(),
            cursor: Cursor { album: 0, track: None },
            folded: false,
            pending: Vec::new(),
            notice: "not in the discography — the album as Spotify has it".to_string(),
            confirm_close: false,
            loading: false,
            lone: true,
            wanted: None,
        };
        screen.build();
        screen
    }

    /// Open on a track's own album, the cursor on the track: its recording
    /// when the uri is known, else the copy of its title the player would
    /// take (`discography::find`). Kept until the album shows, if the
    /// match is still coming. Says whether it landed.
    pub fn aim(&mut self, uri: Option<&str>, title: &str) -> bool {
        self.wanted = Some((uri.map(String::from), title.to_string()));
        self.land()
    }

    fn land(&mut self) -> bool {
        let Some((uri, title)) = self.wanted.clone() else { return false };
        let copy = uri
            .as_deref()
            .and_then(|uri| self.raw.iter().find(|t| t.uri == uri))
            .or_else(|| crate::discography::find(&self.raw, &title));
        let Some(copy) = copy else { return false };
        let (album, uri) = (copy.album.clone(), copy.uri.clone());
        let Some(a) = self.albums.iter().position(|x| x.title == album) else { return false };
        let Some(t) = self.albums[a].tracks.iter().position(|x| x.uri.as_deref() == Some(uri.as_str())) else {
            return false;
        };
        self.wanted = None;
        // the filter and the search could hide it: the aim wins
        self.filter = Filter::All;
        self.query.clear();
        self.folded = false;
        self.cursor = Cursor { album: a, track: Some(t) };
        true
    }

    /// The discography has arrived: rebuild on the new material without
    /// losing what the user already did here (sort, filter, pending edits,
    /// cursor — bounded by `build`).
    pub fn reload(&mut self, tail: &[TailTrack], learned: &Learned) {
        self.raw = tail.to_vec();
        self.stats = learned.track_table(&self.slug);
        self.loading = false;
        self.notice = format!("✓ discography loaded — {} tracks", tail.len());
        self.build();
        self.land();
    }

    /// Rebuild the albums from the raw material. Called on opening, after a
    /// measure, and after a write.
    fn build(&mut self) {
        // every record whole, singles included: a song on three records
        // shows three times (Joel, 2026-10-20 — Beatles VI showed 5 of its
        // 11 songs, the others filed under Beatles for Sale, and `a` would
        // have played five). It was one line per song while the tail was
        // Spotify's own albums, five copies of each; the releases come from
        // MusicBrainz now, one per record. The plays and the ♥ are the
        // song's, shared by its copies; the header counts songs.
        let kept: Vec<&TailTrack> = self.raw.iter().collect();

        // every spelling of the song counts: the first one alone hid a like
        // written under the album's title when the song had been heard as
        // another ("Metal Heart" liked, "METAL HEART" played)
        // and the ♥ is the album's when the like names albums (0062): a
        // track outside every album (an orphan top) takes any like
        let stat = |title: &str, album: Option<&str>, stats: &[(String, f64, Option<i64>, bool, bool, Vec<String>)]| {
            let key = normalize(title);
            stats.iter().filter(|(name, ..)| normalize(name) == key).fold(
                (0.0, None, false, false),
                |(plays, days, liked, banned): (f64, Option<i64>, bool, bool), (_, p, d, l, b, albums)| {
                    let days = match (days, *d) {
                        (Some(a), Some(b)) => Some(a.min(b)),
                        (a, b) => a.or(b),
                    };
                    let here = *l && album.is_none_or(|album| albums.is_empty() || albums.iter().any(|a| a == album));
                    (plays + p, days, liked || here, banned || *b)
                },
            )
        };

        let mut albums: Vec<Album> = Vec::new();
        let mut claimed: Vec<String> = Vec::new();
        for track in kept {
            let key = normalize(&track.title);
            let card_top = self
                .tops
                .iter()
                .find(|top| normalize(top) == key)
                .map(|top| {
                    claimed.push(top.clone());
                    top.clone()
                });
            let (plays, days, liked, banned) = stat(&track.title, Some(&track.album), &self.stats);
            let row = Track {
                title: track.title.clone(),
                card_top,
                disc: track.disc,
                number: track.number,
                duration_ms: track.duration_ms,
                uri: Some(track.uri.clone()),
                liked,
                banned,
                plays,
                days,
            };
            match albums.iter_mut().find(|a| a.title == track.album) {
                Some(album) => album.tracks.push(row),
                None => albums.push(Album {
                    title: track.album.clone(),
                    year: track.year(),
                    single: track.single,
                    orphan: false,
                    tracks: vec![row],
                }),
            }
        }

        // the tops the discography does not return: they fall at the end of
        // the list rather than vanish — that is where typos show
        let orphans: Vec<&String> = if self.lone {
            Vec::new()
        } else {
            self.tops.iter().filter(|top| !claimed.contains(top)).collect()
        };
        if !orphans.is_empty() {
            let tracks = orphans
                .into_iter()
                .map(|top| {
                    let (plays, days, liked, banned) = stat(top, None, &self.stats);
                    Track {
                        title: top.clone(),
                        card_top: Some(top.clone()),
                        disc: 1,
                        number: 0,
                        duration_ms: 0,
                        uri: None,
                        liked,
                        banned,
                        plays,
                        days,
                    }
                })
                .collect();
            albums.push(Album {
                title: "tops outside the discography".into(),
                year: None,
                single: false,
                orphan: true,
                tracks,
            });
        }

        self.albums = albums;
        self.clamp();
    }

    /// Pick up what the learned knows, after a measure made here.
    pub fn refresh(&mut self, learned: &Learned) {
        self.stats = learned.track_table(&self.slug);
        self.build();
    }

    /// What is playing has changed.
    pub fn now_playing(&mut self, title: Option<&str>) {
        self.playing = title.map(normalize);
    }

    pub fn is_playing(&self, track: &Track) -> bool {
        self.playing.as_deref() == Some(normalize(&track.title).as_str())
    }

    // --- what is shown ------------------------------------------------------

    fn visible_track(&self, track: &Track) -> bool {
        let passes = match self.filter {
            Filter::All => true,
            Filter::Tops => track.is_top(),
            Filter::Liked => track.liked,
            Filter::Banned => track.banned,
        };
        passes && (self.query.is_empty() || contains(&track.title, &self.query))
    }

    fn visible_album(&self, index: usize) -> bool {
        let album = &self.albums[index];
        // an album whose name matches the search opens in full
        if !self.query.is_empty() && contains(&album.title, &self.query) {
            return album.tracks.iter().any(|t| match self.filter {
                Filter::All => true,
                Filter::Tops => t.is_top(),
                Filter::Liked => t.liked,
                Filter::Banned => t.banned,
            });
        }
        album.tracks.iter().any(|t| self.visible_track(t))
    }

    /// The indices of an album's shown tracks, in the current order.
    pub fn tracks_of(&self, index: usize) -> Vec<usize> {
        let album = &self.albums[index];
        let named = !self.query.is_empty() && contains(&album.title, &self.query);
        let mut rows: Vec<usize> = (0..album.tracks.len())
            .filter(|i| {
                let track = &album.tracks[*i];
                if named {
                    match self.filter {
                        Filter::All => true,
                        Filter::Tops => track.is_top(),
                        Filter::Liked => track.liked,
                        Filter::Banned => track.banned,
                    }
                } else {
                    self.visible_track(track)
                }
            })
            .collect();
        match self.sort {
            Sort::Chrono => rows.sort_by_key(|i| (album.tracks[*i].disc, album.tracks[*i].number, i.to_owned())),
            Sort::Plays => rows.sort_by(|a, b| {
                album.tracks[*b]
                    .plays
                    .total_cmp(&album.tracks[*a].plays)
                    .then((album.tracks[*a].disc, album.tracks[*a].number).cmp(&(album.tracks[*b].disc, album.tracks[*b].number)))
            }),
        }
        rows
    }

    /// The album order: chronological, or by plays. Singles and orphans
    /// close the line in both cases.
    pub fn order(&self) -> Vec<usize> {
        let mut order: Vec<usize> = (0..self.albums.len()).filter(|i| self.visible_album(*i)).collect();
        match self.sort {
            Sort::Chrono => order.sort_by_key(|i| {
                let album = &self.albums[*i];
                (album.orphan, album.single, album.year.unwrap_or(u16::MAX), album.title.clone())
            }),
            Sort::Plays => order.sort_by(|a, b| {
                let (x, y) = (&self.albums[*a], &self.albums[*b]);
                (x.orphan, x.single)
                    .cmp(&(y.orphan, y.single))
                    .then(y.plays().total_cmp(&x.plays()))
                    .then(x.year.cmp(&y.year))
            }),
        }
        order
    }

    /// The screen lines, in order: the albums, and the tracks of the open
    /// one.
    pub fn rows(&self) -> Vec<Row> {
        let mut rows = Vec::new();
        for index in self.order() {
            rows.push(Row::Album(index));
            if !self.folded && self.cursor.album == index {
                for track in self.tracks_of(index) {
                    rows.push(Row::Track(index, track));
                }
            }
        }
        rows
    }

    pub fn at(&self, row: Row) -> bool {
        match row {
            Row::Album(a) => self.cursor.album == a && self.cursor.track.is_none(),
            Row::Track(a, t) => self.cursor.album == a && self.cursor.track == Some(t),
        }
    }

    fn position(&self) -> usize {
        self.rows().iter().position(|row| self.at(*row)).unwrap_or(0)
    }

    fn adopt(&mut self, row: Row) {
        self.cursor = match row {
            Row::Album(a) => Cursor { album: a, track: None },
            Row::Track(a, t) => Cursor { album: a, track: Some(t) },
        };
    }

    /// The cursor stays on something that exists — after a filter, a sort,
    /// a rebuild.
    fn clamp(&mut self) {
        let rows = self.rows();
        if rows.is_empty() {
            self.cursor = Cursor { album: 0, track: None };
            return;
        }
        if !rows.iter().any(|row| self.at(*row)) {
            let fallback = self
                .order()
                .first()
                .copied()
                .unwrap_or(0);
            self.cursor = Cursor { album: fallback, track: None };
        }
    }

    pub fn move_by(&mut self, step: isize) {
        let rows = self.rows();
        if rows.is_empty() {
            return;
        }
        let here = self.position() as isize;
        let next = (here + step).clamp(0, rows.len() as isize - 1) as usize;
        self.adopt(rows[next]);
        // moving down onto an album opens it: that is what makes twelve
        // lines browsable instead of two hundred
        self.clamp();
    }

    /// `J` / `K`, page down / up: the next or the previous album, its
    /// header line — open, unless everything is folded.
    pub fn album_by(&mut self, step: isize) {
        let order = self.order();
        if order.is_empty() {
            return;
        }
        let here = order.iter().position(|a| *a == self.cursor.album).unwrap_or(0) as isize;
        let next = (here + step).clamp(0, order.len() as isize - 1) as usize;
        self.cursor = Cursor { album: order[next], track: None };
    }

    pub fn go_top(&mut self) {
        if let Some(first) = self.rows().first() {
            self.adopt(*first);
        }
    }

    pub fn go_bottom(&mut self) {
        if let Some(last) = self.rows().last() {
            self.adopt(*last);
        }
    }

    /// `h` folds everything, `l` reopens the album under the cursor.
    pub fn fold(&mut self) {
        self.folded = true;
        self.cursor.track = None;
    }

    pub fn unfold(&mut self) {
        self.folded = false;
    }

    pub fn toggle_sort(&mut self) {
        self.sort = match self.sort {
            Sort::Chrono => Sort::Plays,
            Sort::Plays => Sort::Chrono,
        };
        self.notice = match self.sort {
            Sort::Chrono => "order: chronological".into(),
            Sort::Plays => "order: my plays first".into(),
        };
        self.clamp();
    }

    pub fn cycle_filter(&mut self) {
        self.filter = self.filter.next();
        self.notice = format!("filter: {}", self.filter.word());
        self.clamp();
    }

    pub fn search(&mut self, query: &str) {
        self.query = query.trim().to_string();
        self.notice = if self.query.is_empty() {
            "filter cleared".into()
        } else {
            format!("filter: \"{}\"", self.query)
        };
        self.clamp();
    }

    pub fn sort_word(&self) -> &'static str {
        match self.sort {
            Sort::Chrono => "chronological",
            Sort::Plays => "my plays first",
        }
    }

    // --- what is prepared ---------------------------------------------------

    pub fn track(&self) -> Option<&Track> {
        let album = self.albums.get(self.cursor.album)?;
        album.tracks.get(self.cursor.track?)
    }

    /// The album under the cursor when the cursor sits on its header line
    /// (no track selected) — for "listen to the whole album" (Joel,
    /// 14/09/2026).
    pub fn album_here(&self) -> Option<&Album> {
        if self.cursor.track.is_some() {
            return None;
        }
        self.albums.get(self.cursor.album)
    }

    fn why(track: &Track) -> String {
        let mut said = Vec::new();
        if track.plays >= 0.5 {
            said.push(format!("{:.0} plays", track.plays));
        }
        if track.liked {
            said.push("liked".into());
        }
        if track.banned {
            said.push("banned".into());
        }
        if said.is_empty() {
            "never played".into()
        } else {
            said.join(", ")
        }
    }

    /// An edit already prepared on this title — so as not to stack two.
    fn pending_on(&self, title: &str) -> Option<usize> {
        let key = normalize(title);
        self.pending.iter().position(|p| normalize(&p.title) == key)
    }

    /// The album the cursor is **in** — its header line or any of its
    /// tracks — as a playlist: the playable titles in the album's own
    /// order. `a` and `A` work from anywhere inside it, since listening to
    /// an album aims at nothing in particular and folding back up to reach
    /// its header would be a chore (Joel, 2026-09-28). A banned track is
    /// left out; None when none of it would play.
    pub fn album_playlist(&self) -> Option<(String, Vec<&Track>)> {
        let album = self.albums.get(self.cursor.album)?;
        let mut playable: Vec<&Track> = album.tracks.iter().filter(|track| !track.banned).collect();
        // the record's order, not the screen's: `s` sorts what you read,
        // it does not re-cut the album
        playable.sort_by_key(|track| (track.disc, track.number));
        (!playable.is_empty()).then(|| (album.title.clone(), playable))
    }

    /// `T` — promote the album: its most played tracks that are not tops
    /// yet. This is the grain of the problem ("I only like this album"),
    /// and the gesture that exists nowhere else. It was `A` until
    /// 2026-09-28, when `a`/`A` took the album into the playlist.
    pub fn top_album(&mut self, most: usize) {
        let Some(album) = self.albums.get(self.cursor.album) else { return };
        let name = album.title.clone();
        let mut candidates: Vec<(String, f64, String)> = album
            .tracks
            .iter()
            .filter(|track| !track.is_top() && !track.banned && track.plays >= 0.5)
            .map(|track| (track.title.clone(), track.plays, Self::why(track)))
            .collect();
        candidates.sort_by(|a, b| b.1.total_cmp(&a.1));
        candidates.truncate(most);
        if candidates.is_empty() {
            self.notice = format!("(nothing to promote in {name} — no played track outside the tops)");
            return;
        }
        let mut written = 0;
        for (title, _, why) in candidates {
            if self.pending_on(&title).is_some() {
                continue;
            }
            self.pending.push(Pending { add: true, title: clean_title(&title), why });
            written += 1;
        }
        self.notice = format!("♪+ {written} track(s) from {name} — pending");
    }

    /// `u` — undo the last prepared edit. Undo is free here: nothing is
    /// written until validated.
    pub fn undo(&mut self) {
        match self.pending.pop() {
            Some(edit) => {
                self.notice =
                    format!("↺ {} {} — undone", if edit.add { "♪+" } else { "♪−" }, edit.title)
            }
            None => self.notice = "(nothing to undo)".into(),
        }
    }

    pub fn adds(&self) -> Vec<String> {
        self.pending.iter().filter(|p| p.add).map(|p| p.title.clone()).collect()
    }

    pub fn removes(&self) -> Vec<String> {
        self.pending.iter().filter(|p| !p.add).map(|p| p.title.clone()).collect()
    }

    /// What the batch will become in the card — shown before pressing, and
    /// it is the commit subject.
    pub fn commit_line(&self) -> String {
        format!("{} — tops: +{} −{}", self.name, self.adds().len(), self.removes().len())
    }

    /// The edits have been written: the screen adopts the tops it just set,
    /// without rereading the catalog — that one only reloads on the next
    /// launch, and the screen has to tell the truth right away.
    pub fn written(&mut self) {
        for edit in &self.pending {
            let key = normalize(&edit.title);
            if edit.add {
                if !self.tops.iter().any(|top| normalize(top) == key) {
                    self.tops.push(edit.title.clone());
                }
            } else {
                self.tops.retain(|top| normalize(top) != key);
            }
        }
        self.pending.clear();
        self.confirm_close = false;
        self.build();
    }

    // --- the header ---------------------------------------------------------

    pub fn summary(&self) -> Summary {
        // songs, not copies: a title on three records counts once
        let mut seen = std::collections::HashSet::new();
        let tracks: Vec<&Track> = self
            .albums
            .iter()
            .flat_map(|a| a.tracks.iter())
            .filter(|t| seen.insert(normalize(&t.title)))
            .collect();
        let plays: f64 = tracks.iter().map(|t| t.plays).sum();
        let tops = tracks.iter().filter(|t| t.is_top()).count();
        let liked = tracks.iter().filter(|t| t.liked && !t.is_top()).count();
        let banned = tracks.iter().filter(|t| t.banned).count();

        let mut shares: Vec<f64> = self.albums.iter().map(Album::plays).collect();
        shares.sort_by(|a, b| b.total_cmp(a));
        let (mut carrying, mut carried) = (0, 0.0);
        for share in &shares {
            if plays <= 0.0 || carried / plays >= 0.75 {
                break;
            }
            carried += share;
            carrying += 1;
        }
        Summary {
            albums: self.albums.iter().filter(|a| !a.orphan).count(),
            titles: tracks.len(),
            tops,
            liked,
            banned,
            tail: tracks.len().saturating_sub(tops + liked + banned),
            plays,
            carrying,
            carrying_pct: if plays > 0.0 { (carried / plays * 100.0).round() as u32 } else { 0 },
            never: self.albums.iter().filter(|a| !a.orphan && a.plays() < 0.5).count(),
        }
    }
}

fn contains(haystack: &str, needle: &str) -> bool {
    // folded on both sides: accents, case and punctuation out, so
    // `pienso` finds "Pienso en tu mirá" (Joel, 2026-09-29)
    crate::generate::fold_text(haystack).contains(&crate::generate::fold_text(needle))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::Card;

    fn tail() -> Vec<TailTrack> {
        let track = |title: &str, album: &str, year: &str, number: u32, single: bool| TailTrack {
            title: title.into(),
            uri: format!("spotify:track:{title}"),
            album: album.into(),
            released: year.into(),
            number,
            duration_ms: 200_000,
            single,
            disc: 1,
            cover: None,
        };
        vec![
            track("Cross Bones Style", "Moon Pix", "1998-09-22", 1, false),
            track("Metal Heart", "Moon Pix", "1998-09-22", 2, false),
            track("Colors and the Kids", "Moon Pix", "1998-09-22", 4, false),
            // the same song, as a single and remastered: it must not make
            // two lines
            track("Metal Heart - 2015 Remaster", "Metal Heart", "2015", 1, true),
            track("Sea Of Love", "The Covers Record", "2000", 1, false),
        ]
    }

    fn card() -> Card {
        let card: Card = toml::from_str(
            "format = 1\nname = \"Cat Power\"\nmbid = \"x\"\ntops = [\"Cross Bones Style\", \"Song to Bobby\"]\n",
        )
        .expect("card");
        card
    }

    fn screen() -> Explore {
        Explore::open("cat-power", &card(), &tail(), &Learned::blank(), Some("Metal Heart"))
    }

    /// `ad` from a line of the list, and `tA`: the track's own album,
    /// open, the cursor on it (Joel, 2026-11-17).
    #[test]
    fn the_aim_opens_on_the_track_and_its_album() {
        let mut screen = screen();
        // the recording named: the single, not the album
        assert!(screen.aim(Some("spotify:track:Metal Heart - 2015 Remaster"), "Metal Heart"));
        assert_eq!(screen.albums[screen.cursor.album].title, "Metal Heart");
        // the title alone: the copy the player takes, the album's
        assert!(screen.aim(None, "Metal Heart"));
        assert_eq!(screen.albums[screen.cursor.album].title, "Moon Pix");
        assert_eq!(screen.track().map(|t| t.title.as_str()), Some("Metal Heart"));
        assert!(!screen.folded);
        // a title the discography does not hold: the cursor stays
        let before = screen.cursor;
        assert!(!screen.aim(None, "Nowhere"));
        assert_eq!(screen.cursor, before);
    }

    /// Opened before the match: the aim lands when the discography does.
    #[test]
    fn the_aim_waits_for_the_discography() {
        let mut screen = Explore::open("cat-power", &card(), &[], &Learned::blank(), None);
        assert!(!screen.aim(None, "Sea Of Love"));
        screen.reload(&tail(), &Learned::blank());
        assert_eq!(screen.track().map(|t| t.title.as_str()), Some("Sea Of Love"));
    }

    /// `tA` outside the discography: the Spotify album alone, its tracks
    /// carrying their recordings, no orphan tops under it.
    #[test]
    fn a_lone_album_shows_only_itself() {
        let album: Vec<TailTrack> = tail().into_iter().filter(|t| t.album == "Moon Pix").collect();
        let tops = card().tops;
        let screen = Explore::alone("cat-power", "Cat Power", &tops, &album, &Learned::blank(), None);
        assert_eq!(screen.albums.len(), 1);
        assert!(screen.albums[0].tracks.iter().all(|t| t.uri.is_some()));
        assert!(screen.albums[0].tracks.iter().any(|t| t.is_top()));
    }

    /// `J` / `K`: from inside an album, straight to the next one's line —
    /// and no further than the ends.
    #[test]
    fn j_and_k_capital_jump_from_album_to_album() {
        let mut screen = screen();
        let order = screen.order();
        screen.move_by(1);
        assert!(screen.cursor.track.is_some(), "inside the first album");
        screen.album_by(1);
        assert_eq!(screen.cursor, Cursor { album: order[1], track: None });
        screen.album_by(10);
        assert_eq!(screen.cursor.album, *order.last().unwrap());
        screen.album_by(-10);
        assert_eq!(screen.cursor, Cursor { album: order[0], track: None });
    }

    #[test]
    fn every_record_shows_all_its_songs() {
        let screen = screen();
        let titles: Vec<&str> =
            screen.albums.iter().flat_map(|a| a.tracks.iter()).map(|t| t.title.as_str()).collect();
        // on the album and on the single: both records are whole
        assert_eq!(titles.iter().filter(|t| t.starts_with("Metal Heart")).count(), 2);
        // and the header counts the song once: four songs and the orphan top
        assert_eq!(screen.summary().titles, 5);
    }

    /// `a` / `A` take the album the cursor is **in**, in the record's own
    /// order whatever the screen's, and leave the banned out (2026-09-28).
    #[test]
    fn the_album_goes_to_the_playlist_in_its_own_order() {
        let mut screen = screen();
        // from a track row, and with the plays order on: the album still
        // comes out as the record runs
        screen.cursor = Cursor { album: 0, track: Some(1) };
        screen.toggle_sort();
        let (album, tracks) = screen.album_playlist().expect("a playlist");
        assert_eq!(album, "Moon Pix");
        let titles: Vec<&str> = tracks.iter().map(|t| t.title.as_str()).collect();
        assert_eq!(titles, vec!["Cross Bones Style", "Metal Heart", "Colors and the Kids"]);

        // a banned track is not queued
        let banned = screen.albums[0]
            .tracks
            .iter()
            .position(|t| t.title == "Metal Heart")
            .expect("the track");
        screen.albums[0].tracks[banned].banned = true;
        let (_, tracks) = screen.album_playlist().expect("a playlist");
        let titles: Vec<&str> = tracks.iter().map(|t| t.title.as_str()).collect();
        assert_eq!(titles, vec!["Cross Bones Style", "Colors and the Kids"]);
    }

    #[test]
    fn albums_are_in_order_and_tops_marked() {
        let screen = screen();
        let order = screen.order();
        assert_eq!(screen.albums[order[0]].title, "Moon Pix");
        assert_eq!(screen.albums[order[1]].title, "The Covers Record");
        let moon = &screen.albums[order[0]];
        assert!(moon.tracks.iter().find(|t| t.title == "Cross Bones Style").unwrap().is_top());
        assert!(!moon.tracks.iter().find(|t| t.title == "Metal Heart").unwrap().is_top());
    }

    /// A top of the card Spotify does not return does not vanish: that is
    /// exactly what we came here for.
    #[test]
    fn a_top_outside_the_discography_falls_at_the_end() {
        let screen = screen();
        let last = screen.albums.last().expect("an album");
        assert!(last.orphan);
        assert_eq!(last.tracks[0].title, "Song to Bobby");
    }

    #[test]
    fn what_is_written_becomes_true_on_screen() {
        // `T` only promotes what was played: one play of Metal Heart
        let mut learned = Learned::blank();
        learned.played("cat-power", "Metal Heart");
        let mut screen = Explore::open("cat-power", &card(), &tail(), &learned, Some("Metal Heart"));
        // `T` on Moon Pix, a single track: the most played non-top
        screen.cursor = Cursor { album: 0, track: Some(1) };
        screen.top_album(1);
        assert_eq!(screen.adds(), vec!["Metal Heart".to_string()]);
        assert_eq!(screen.commit_line(), "Cat Power — tops: +1 −0");
        screen.undo();
        assert!(screen.pending.is_empty(), "u undoes, for free");
        screen.top_album(1);
        screen.written();
        assert!(screen.pending.is_empty());
        let moon = &screen.albums[0];
        assert!(moon.tracks.iter().find(|t| t.title == "Metal Heart").unwrap().is_top());
    }

    /// A like written under the album's title shows, though the song was
    /// heard under another spelling first (Joel, 2026-12-12: the heart of an
    /// album's track did not fill).
    #[test]
    fn a_like_shows_whatever_the_spelling_heard() {
        let mut learned = Learned::blank();
        learned.played("cat-power", "METAL HEART");
        learned.like_track("cat-power", "Metal Heart");
        let screen = Explore::open("cat-power", &card(), &tail(), &learned, None);
        let heart = screen.albums.iter().flat_map(|a| &a.tracks).find(|t| t.title == "Metal Heart").unwrap();
        assert!(heart.liked);
        assert!(heart.plays > 0.0);
        // and the like is the song's: taken back from any of its spellings
        assert!(learned.track_liked("cat-power", "Metal Heart - 2015 Remaster"));
        learned.unlike_track("cat-power", "metal heart");
        assert!(!learned.track_liked("cat-power", "Metal Heart"));
    }

    /// A like given on an album shows on that album only (0062): "Metal
    /// Heart" liked on Moon Pix, not on the 2015 single.
    #[test]
    fn a_like_given_on_an_album_stays_on_it() {
        let mut learned = Learned::blank();
        learned.like_track_on("cat-power", "Metal Heart", Some("Moon Pix"));
        let screen = Explore::open("cat-power", &card(), &tail(), &learned, None);
        let on = |album: &str| {
            screen.albums.iter().find(|a| a.title == album).unwrap().tracks.iter().find(|t| t.title.starts_with("Metal Heart")).unwrap().liked
        };
        assert!(on("Moon Pix"));
        assert!(!on("Metal Heart"));
        // the song is liked, on some album: the engine's weight
        assert!(learned.track_liked("cat-power", "Metal Heart"));
        assert!(!learned.liked_on("cat-power", "Metal Heart", Some("Metal Heart")));
        // a second album joins it; one taken back leaves the other
        learned.like_track_on("cat-power", "Metal Heart", Some("Metal Heart"));
        learned.unlike_track_on("cat-power", "Metal Heart", Some("Moon Pix"));
        assert_eq!(learned.liked_albums("cat-power", "Metal Heart"), vec!["Metal Heart".to_string()]);
        // the last one taken back takes the like
        learned.unlike_track_on("cat-power", "Metal Heart", Some("Metal Heart"));
        assert!(!learned.track_liked("cat-power", "Metal Heart"));
        // a like with no album is every version's, and goes whole
        learned.like_track("cat-power", "Metal Heart");
        assert!(learned.liked_on("cat-power", "Metal Heart", Some("Metal Heart")));
        learned.unlike_track_on("cat-power", "Metal Heart", Some("Moon Pix"));
        assert!(!learned.track_liked("cat-power", "Metal Heart"));
    }

    #[test]
    fn the_filter_keeps_only_the_tops() {
        let mut screen = screen();
        screen.cycle_filter();
        assert_eq!(screen.filter, Filter::Tops);
        let rows = screen.rows();
        let tracks: Vec<Row> = rows.iter().filter(|r| matches!(r, Row::Track(..))).copied().collect();
        for row in tracks {
            let Row::Track(a, t) = row else { unreachable!() };
            assert!(screen.albums[a].tracks[t].is_top());
        }
    }

    /// The cursor is an identity: folding must not lose it.
    #[test]
    fn the_cursor_survives_folding() {
        let mut screen = screen();
        screen.move_by(1);
        assert_eq!(screen.cursor.track, Some(0));
        screen.fold();
        assert_eq!(screen.cursor.track, None);
        assert_eq!(screen.rows().len(), screen.order().len(), "everything folded");
        screen.unfold();
        assert!(screen.rows().len() > screen.order().len());
    }

    #[test]
    fn the_screen_says_where_the_plays_go() {
        let screen = screen();
        let summary = screen.summary();
        // the single is a record of its own now, its song shown on it too
        assert_eq!(summary.albums, 3);
        assert_eq!(summary.tops, 2, "an album top and an orphan");
        assert_eq!(summary.titles, 5, "four tracks and the orphan top");
    }
}

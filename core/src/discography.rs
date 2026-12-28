//! The long tail: the fourth source of the reservoir (0012 §1).
//!
//! Everything the engine draws otherwise comes from the card — tops, doors —
//! or from `learned/`. The tail is the rest of an artist's discography.
//! **What exists** is catalog material since 0027: `discography/<slug>.toml`,
//! MusicBrainz's word (`releases.rs`). **What plays it** is this cache: the
//! artist's Spotify albums matched to those releases (0028 §5), with their
//! track uris — local, regenerable, never committed, kept a month
//! (`spotify_match_days`) as Spotify's terms ask, then matched again the
//! next time the artist is needed.
//!
//! The match reads the card's own Spotify artist, so a tail track can never
//! be a namesake's, and it needs no title → id resolution: it can never turn
//! into a "not found on Spotify".

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Default)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct TailTrack {
    pub title: String,
    pub uri: String,
    pub album: String,
    /// The album's release date as Spotify gives it — "1998" or
    /// "1998-09-22". Without it there is no chronological order, which is
    /// how one remembers an artist (maquette 1a, 07/09/2026).
    #[serde(default)]
    pub released: String,
    /// Rank inside its album. Ordering a folded album by anything else
    /// would make it unrecognisable.
    #[serde(default)]
    pub number: u32,
    #[serde(default)]
    pub duration_ms: u32,
    /// A single or an EP rather than an album: shown after the albums, so a
    /// discography does not turn into a list of one-track records.
    #[serde(default)]
    pub single: bool,
    /// The disc, on a release of several: the number restarts on each.
    #[serde(default = "first_disc")]
    pub disc: u32,
    /// The album's cover, as Spotify serves it (about 300 px). Kept in
    /// this machine's cache with the rest of the match, never in the
    /// catalog (0027); shown wherever the track plays — Spotify asks for
    /// it (Developer Policy II.5).
    #[serde(default)]
    pub cover: Option<String>,
}

fn first_disc() -> u32 {
    1
}

/// The version of the matching rule. A match cached under an older one is
/// due again, like a month-old one: it plays meanwhile. 2 = credits
/// dropped from the titles (2026-11-17); 4 = the compilations matched
/// too (0060, 2026-12-11); 5 = an album shares a track with its release
/// (0065, 2026-12-13); 6 = one title, one record (0066, 2026-12-13).
const MATCH_RULE: u32 = 6;

/// One artist's match, as the cache keeps it. `complete` is false in the
/// caches of before 2026-12-28 whose match a failed call cut short: due
/// again. Such a match is no longer kept, the one before it stays.
#[derive(Serialize, Deserialize)]
struct Matched {
    complete: bool,
    tracks: Vec<TailTrack>,
    /// Absent from the caches written before the field: rule 1.
    #[serde(default = "first_rule")]
    rule: u32,
    /// The matched albums' tracks Spotify does not play in this country:
    /// shown greyed on their album, never drawn nor queued — kept apart
    /// from `tracks` for that. Absent from the caches written before
    /// (2026-12-28): not known, asked when the album is opened.
    #[serde(default)]
    blocked: Option<Vec<TailTrack>>,
}

fn first_rule() -> u32 {
    1
}

impl TailTrack {
    /// The year, when the date says one.
    pub fn year(&self) -> Option<u16> {
        self.released.get(..4).and_then(|y| y.parse().ok())
    }
}

/// Every discography harvested so far, keyed by slug. Loaded once at
/// startup: the engine reads it synchronously, the application fills it.
pub struct Tail {
    root: PathBuf,
    artists: HashMap<String, Vec<TailTrack>>,
    /// The artists whose match is due again: incomplete, or older than
    /// `spotify_match_days`. Their tracks still play meanwhile.
    stale: std::collections::HashSet<String>,
    /// Their albums' tracks Spotify does not play here, when known.
    blocked: HashMap<String, Vec<TailTrack>>,
}

impl Tail {
    pub fn load() -> Tail {
        let root = cache_dir();
        let mut artists = HashMap::new();
        let mut stale = std::collections::HashSet::new();
        let mut blocked = HashMap::new();
        let days = crate::config::tuning().spotify_match_days as u64;
        if let Ok(entries) = std::fs::read_dir(&root) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) != Some("json") {
                    continue;
                }
                let Some(slug) = path.file_stem().and_then(|s| s.to_str()) else {
                    continue;
                };
                let Some(matched) = std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str::<Matched>(&t).ok())
                else {
                    continue;
                };
                let age = entry
                    .metadata()
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|t| t.elapsed().ok())
                    .map_or(u64::MAX, |d| d.as_secs() / 86_400);
                if !matched.complete || age >= days || matched.rule < MATCH_RULE {
                    stale.insert(slug.to_string());
                }
                if let Some(tracks) = matched.blocked {
                    blocked.insert(slug.to_string(), tracks);
                }
                artists.insert(slug.to_string(), matched.tracks);
            }
        }
        Tail { root, artists, stale, blocked }
    }

    /// An empty tail, for tests and for the dry journey on a cold machine.
    #[cfg(test)]
    pub fn blank() -> Tail {
        Tail { root: std::env::temp_dir().join("forkstify-tests-tail"), artists: HashMap::new(), stale: Default::default(), blocked: HashMap::new() }
    }

    /// An artist's harvest, put by hand, for tests.
    #[cfg(test)]
    pub fn put(&mut self, slug: &str, tracks: Vec<TailTrack>) {
        self.artists.insert(slug.to_string(), tracks);
    }

    pub fn known(&self) -> usize {
        self.artists.len()
    }

    pub fn has(&self, slug: &str) -> bool {
        self.artists.contains_key(slug)
    }

    /// Known, complete, and matched within the month.
    pub fn fresh(&self, slug: &str) -> bool {
        self.has(slug) && !self.stale.contains(slug)
    }

    /// A harvest made before the dates were kept: it can still feed the
    /// reservoir, but not the discography screen, which needs the year and
    /// the track number. The cache is regenerable and outside the repo, so
    /// the answer to an old one is simply to harvest again.
    pub fn dated(&self, slug: &str) -> bool {
        self.of(slug).iter().any(|track| !track.released.is_empty())
    }

    /// Forget one artist's harvest, so the next one goes back to Spotify.
    pub fn forget(&mut self, slug: &str) {
        self.artists.remove(slug);
        self.stale.remove(slug);
        self.blocked.remove(slug);
        let _ = std::fs::remove_file(self.root.join(format!("{slug}.json")));
    }

    pub fn of(&self, slug: &str) -> &[TailTrack] {
        self.artists.get(slug).map_or(&[], |v| v.as_slice())
    }

    /// The tracks of an artist's albums that Spotify does not play here;
    /// `None` when the match was made before they were kept.
    pub fn blocked(&self, slug: &str) -> Option<&[TailTrack]> {
        self.blocked.get(slug).map(Vec::as_slice)
    }

    /// Make a match due again: it plays on until the new one is there.
    pub fn due(&mut self, slug: &str) {
        self.stale.insert(slug.to_string());
    }

    /// Keep a match, on disk and in memory.
    pub fn keep(&mut self, slug: &str, tracks: Vec<TailTrack>, blocked: Vec<TailTrack>) {
        let matched = Matched { complete: true, tracks, rule: MATCH_RULE, blocked: Some(blocked) };
        if let Err(e) = std::fs::create_dir_all(&self.root) {
            eprintln!("tail not saved ({e})");
        } else if let Ok(text) = serde_json::to_string(&matched) {
            let _ = std::fs::write(self.root.join(format!("{slug}.json")), text);
        }
        self.stale.remove(slug);
        self.artists.insert(slug.to_string(), matched.tracks);
        self.blocked.insert(slug.to_string(), matched.blocked.unwrap_or_default());
    }
}

/// One of the artist's albums as Spotify lists them.
#[derive(Debug, Clone)]
pub struct SpotifyAlbum {
    pub id: String,
    pub name: String,
    pub date: String,
    /// `album_type` is `single` — Spotify files EPs there too.
    pub single: bool,
}

/// The words that name an edition, not a work (0028 §5).
const EDITION_WORDS: [&str; 6] = ["remaster", "deluxe", "expanded", "anniversary", "bonus", "edition"];

fn names_an_edition(text: &str) -> bool {
    let lower = text.to_lowercase();
    EDITION_WORDS.iter().any(|w| lower.contains(w))
}

/// The words that open a credit, not a title: Spotify writes "Back To
/// Earth (feat. Patrik Boman & Ronnie Gardiner)" where MusicBrainz writes
/// "Back to Earth", and the album never played (Joel, 2026-11-17).
const CREDIT_WORDS: [&str; 4] = ["feat.", "feat ", "ft.", "featuring "];

fn names_a_credit(text: &str) -> bool {
    let lower = text.to_lowercase();
    let inner = lower.trim_start_matches(|c: char| c == '(' || c == '[' || c == '-' || c.is_whitespace());
    CREDIT_WORDS.iter().any(|w| inner.starts_with(w))
}

/// A title with the trailing mentions `drop` names cut off — "(Deluxe
/// Edition)", "[2009 Remaster]", "- 25th Anniversary", "(feat. …)" — and
/// nothing else: "(I Can't Get No) Satisfaction" keeps its parenthesis.
fn without(title: &str, drop: impl Fn(&str) -> bool) -> &str {
    let mut text = title.trim_end();
    loop {
        let cut = if text.ends_with(')') || text.ends_with(']') {
            let open = if text.ends_with(')') { '(' } else { '[' };
            text.rfind(open)
        } else {
            text.rfind(" - ")
        };
        match cut {
            Some(i) if drop(&text[i..]) => text = text[..i].trim_end(),
            _ => return text,
        }
    }
}

/// The title of the work: editions and credits dropped.
fn without_editions(title: &str) -> &str {
    without(title, |m| names_an_edition(m) || names_a_credit(m))
}

/// Is this Spotify album an edition of its work — a deluxe, a remaster?
/// A credit alone does not make one.
pub fn is_edition(name: &str) -> bool {
    without_editions(name).len() != without(name, names_a_credit).len()
}

/// The key two titles are compared by (0028 §5): editions dropped, `&`
/// read as `and`, accents, case and punctuation gone.
pub fn album_key(title: &str) -> String {
    crate::generate::fold_text(&without_editions(title).replace('&', " and "))
}

fn year(date: &str) -> Option<i32> {
    date.get(..4).and_then(|y| y.parse().ok())
}

fn distance(a: &str, b: &str) -> i32 {
    match (year(a), year(b)) {
        (Some(a), Some(b)) => (a - b).abs(),
        _ => 1000,
    }
}

/// Which Spotify album plays each release (0028 §5): its own link when
/// MusicBrainz has one; otherwise the same title once the editions are
/// dropped — the date only breaks a tie between two releases of the same
/// title —, the original ahead of a deluxe or a remaster, then the same
/// kind (album or single), then the nearest year. An album MusicBrainz
/// links to a release plays that one only. A release with no match does
/// not play. Returns `(release index, album id)`.
pub fn match_albums(releases: &[crate::releases::Release], albums: &[SpotifyAlbum]) -> Vec<(usize, String)> {
    let keys: Vec<String> = releases.iter().map(|r| album_key(&r.title)).collect();
    // every album to the one release it belongs to: the only one of its
    // title, or the nearest in date among several
    let mut candidates: Vec<Vec<&SpotifyAlbum>> = vec![Vec::new(); releases.len()];
    let linked: Vec<&str> = releases.iter().filter_map(|r| r.spotify.as_deref()).collect();
    for album in albums {
        // already a release's own: the 2001 album Is This It, linked by
        // MusicBrainz, also went to the 2003 single of that title, and its
        // eleven tracks came twice (Joel, 2026-11-03)
        if linked.contains(&album.id.as_str()) {
            continue;
        }
        let key = album_key(&album.name);
        // the kind first, then the year: Spotify dates an album by its
        // reissue, and the 1967 single White Light/White Heat took the
        // album's tracks while the 1968 album got nothing (Joel, 2026-10-20)
        let owner = (0..releases.len()).filter(|&i| keys[i] == key && releases[i].spotify.is_none()).min_by_key(|&i| {
            let release = &releases[i];
            ((release.kind != "album") != album.single, distance(&release.date, &album.date))
        });
        if let Some(i) = owner {
            candidates[i].push(album);
        }
    }
    let mut matched = Vec::new();
    for (i, release) in releases.iter().enumerate() {
        if let Some(id) = &release.spotify {
            matched.push((i, id.clone()));
            continue;
        }
        let best = candidates[i].iter().min_by_key(|a| {
            (is_edition(&a.name), (release.kind != "album") != a.single, distance(&release.date, &a.date), a.name.clone())
        });
        if let Some(album) = best {
            matched.push((i, album.id.clone()));
        }
    }
    // one title, one record (0066): the screens know an album by its
    // title, and Melody Gardot's 2008 EP *My One and Only Thrill* — the
    // album's songs, a live disc added — doubled every track of the 2009
    // album. The album plays; an EP or a single of its title does not.
    let albums: Vec<String> = matched.iter().filter(|(i, _)| releases[*i].kind == "album").map(|(i, _)| keys[*i].clone()).collect();
    matched.retain(|(i, _)| releases[*i].kind == "album" || !albums.contains(&keys[*i]));
    matched
}

/// Whether a Spotify album found by its title plays this release (0065):
/// it shares at least one track with it. Django Django's 2015 EP took the
/// 2015 edition of their 2012 album — same title, not one song in common —
/// and every track of the album came twice (Joel, 2026-12-13). A release
/// whose tracks MusicBrainz does not list is not judged.
pub fn shares_a_track(release: &crate::releases::Release, names: &[&str]) -> bool {
    if release.tracks.is_empty() {
        return true;
    }
    let ours: std::collections::HashSet<String> = release.tracks.iter().map(|t| normalize(&t.title)).collect();
    names.iter().any(|name| ours.contains(&normalize(name)))
}

/// The tracks of one matched release, as the tail keeps them: the whole
/// Spotify edition plays (0028 §5), dated and titled by the release.
pub fn tail_of(release: &crate::releases::Release, album: &crate::spotify::Album) -> Vec<TailTrack> {
    tracks_of(album, &release.title, &release.date, release.kind != "album", true)
}

/// Those of its tracks Spotify does not play in this country.
pub fn blocked_of(release: &crate::releases::Release, album: &crate::spotify::Album) -> Vec<TailTrack> {
    tracks_of(album, &release.title, &release.date, release.kind != "album", false)
}

/// A Spotify album the discography does not hold — what `tA` shows alone —
/// titled, dated and kinded by Spotify, since nothing else knows it.
pub fn tail_of_album(album: &crate::spotify::Album) -> Vec<TailTrack> {
    tracks_of(album, &album.name, &album.date, album.single, true)
}

fn tracks_of(album: &crate::spotify::Album, title: &str, date: &str, single: bool, playable: bool) -> Vec<TailTrack> {
    album
        .tracks
        .iter()
        // the tail goes to the queue without being resolved, so an
        // unplayable track here is a silence later
        .filter(|t| t.playable == playable)
        .map(|t| TailTrack {
            title: t.name.clone(),
            uri: t.uri.clone(),
            album: title.to_string(),
            released: date.to_string(),
            number: t.number,
            duration_ms: t.duration_ms,
            single,
            disc: t.disc,
            cover: album.cover.clone(),
        })
        .collect()
}

/// The track of a harvested discography that a card's top names: same
/// title once the version noise is off, the plain-titled copy ahead of a
/// live or a remaster, a studio album ahead of a live one — a live record
/// titles its tracks plainly, "Coffee Cold" with nothing to say it was
/// recorded on stage (Joel, 2026-10-05) — the earliest release ahead of
/// the rest. The
/// discography comes from the artist's own Spotify id, so a hit here
/// cannot be a namesake's — which the title search can (Joel, 23/09/2026,
/// "The Answer" by Boo played The Boo Radleys).
pub fn find<'a>(tracks: &'a [TailTrack], title: &str) -> Option<&'a TailTrack> {
    let wanted = normalize(title);
    tracks
        .iter()
        .filter(|t| normalize(&t.title) == wanted)
        .min_by_key(|t| (variant(&t.title), crate::spotify::is_live(&t.album), t.single, t.released.clone()))
}

/// A title marked as another version ("- Acoustic", "(Live)"). A remaster
/// is the original recording: "Hand in My Pocket - 2015 Remaster" on
/// *Jagged Little Pill* comes before the Broadway cast's plain "Hand in My
/// Pocket" (Joel, 2026-12-12).
fn variant(title: &str) -> bool {
    clean_title(title) != title && !title.to_lowercase().contains("remaster")
}

/// Drop an artist's match, outside a session: its discography was
/// harvested again and the match must read it anew (0064).
pub fn forget_match(slug: &str) {
    let _ = std::fs::remove_file(cache_dir().join(format!("{slug}.json")));
}

fn cache_dir() -> PathBuf {
    let base = std::env::var("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".cache")
        });
    base.join("forkstify").join("discography")
}

/// Two titles are the same track when they differ only by a remaster tag, a
/// live suffix or punctuation — Spotify ships the same song a dozen times.
pub fn normalize(title: &str) -> String {
    let lower = title.to_lowercase();
    // everything from an opening bracket on is version noise more often
    // than not: "(Remastered 2010)", "- 2004 Remaster", "(Live)"
    let cut = lower
        .find(" - ")
        .or_else(|| lower.find(" ("))
        .map_or(lower.as_str(), |i| &lower[..i]);
    cut.chars().filter(|c| c.is_alphanumeric()).collect()
}

/// The **readable** title of a track: the one written into a card when it
/// is promoted to a top. `normalize` is for comparing and returns a key;
/// this one strips the same version noise but keeps the title's case,
/// spaces and punctuation — a card is read by a human ([0002]: the format
/// is a public interface).
pub fn clean_title(title: &str) -> String {
    let cut = title
        .find(" - ")
        .or_else(|| title.find(" ("))
        .map_or(title, |i| &title[..i]);
    cut.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(title: &str, uri: &str, released: &str, single: bool) -> TailTrack {
        TailTrack {
            title: title.into(),
            uri: uri.into(),
            album: "Listen".into(),
            released: released.into(),
            number: 1,
            duration_ms: 0,
            single,
            disc: 1,
            cover: None,
        }
    }

    /// The card says "The Answer": the album copy, not the live one nor
    /// the later single, and nothing when the tail has no such title.
    #[test]
    fn the_top_finds_its_own_copy_in_the_tail() {
        let tail = vec![
            track("The Answer (Live)", "spotify:track:live", "2005", false),
            track("The Answer", "spotify:track:single", "2003", true),
            track("The Answer", "spotify:track:album", "2002-11-11", false),
            track("Listen", "spotify:track:listen", "2002-11-11", false),
        ];
        assert_eq!(find(&tail, "The Answer").map(|t| t.uri.as_str()), Some("spotify:track:album"));
        assert_eq!(find(&tail, "the answer - 2010 remaster").map(|t| t.uri.as_str()), Some("spotify:track:album"));
        assert!(find(&tail, "Stones").is_none());
    }

    /// A remaster is the original: it comes before a later recording with
    /// a plain title, a cast album's (Joel, 2026-12-12).
    #[test]
    fn a_remaster_is_the_original() {
        let remaster = track("Hand in My Pocket - 2015 Remaster", "spotify:track:original", "1995-06-09", false);
        let cast = track("Hand in My Pocket", "spotify:track:cast", "2019-11-28", false);
        let acoustic = track("Hand in My Pocket - Acoustic", "spotify:track:acoustic", "1990", false);
        assert_eq!(find(&[cast, acoustic, remaster], "Hand in My Pocket").map(|t| t.uri.as_str()), Some("spotify:track:original"));
    }

    /// A live album's copy carries a plain title: the album gives it away,
    /// and the studio take wins even when the live one came out first.
    #[test]
    fn a_live_album_comes_after_the_studio_one() {
        let live = TailTrack { album: "Live at the Village Gate".into(), ..track("Coffee Cold", "spotify:track:live", "1965", false) };
        let studio = TailTrack { album: "Shapes of Rhythm".into(), ..track("Coffee Cold", "spotify:track:studio", "1966", false) };
        assert_eq!(find(&[live, studio], "Coffee Cold").map(|t| t.uri.as_str()), Some("spotify:track:studio"));
    }

    #[test]
    fn the_title_written_in_the_card_stays_readable() {
        assert_eq!(clean_title("Metal Heart - 2015 Remaster"), "Metal Heart");
        assert_eq!(clean_title("Colors and the Kids (Live)"), "Colors and the Kids");
        assert_eq!(clean_title("(I Can't Get No) Satisfaction"), "(I Can't Get No) Satisfaction");
        assert_eq!(clean_title("Cross Bones Style"), "Cross Bones Style");
    }

    fn release(title: &str, kind: &str, date: &str) -> crate::releases::Release {
        crate::releases::Release { mbid: title.into(), title: title.into(), kind: kind.into(), date: date.into(), spotify: None, by_hand: false, tracks: Vec::new() }
    }

    /// 0066: an EP titled like an album the artist has does not play —
    /// its tracks would show twice under the one title.
    #[test]
    fn an_ep_titled_like_an_album_does_not_play() {
        let mut album = release("My One and Only Thrill", "album", "2009-03-16");
        album.spotify = Some("lp".into());
        let releases = [release("My One and Only Thrill", "ep", "2008-12-16"), album, release("Some Lessons", "ep", "2005")];
        let listed = [
            SpotifyAlbum { id: "ep".into(), name: "My One And Only Thrill".into(), date: "2008-12-16".into(), single: true },
            SpotifyAlbum { id: "lessons".into(), name: "Some Lessons".into(), date: "2005".into(), single: true },
        ];
        let matched = match_albums(&releases, &listed);
        assert_eq!(matched, vec![(1, "lp".to_string()), (2, "lessons".to_string())]);
    }

    /// 0065: the EP named like the album does not take the album's
    /// edition — not one song in common; a tracklist unknown is not judged.
    #[test]
    fn an_album_found_by_its_title_shares_a_track_with_its_release() {
        let track = |n, title: &str| crate::releases::Track { disc: None, n, title: title.into(), mbid: String::new() };
        let mut ep = release("Django Django", "ep", "2015");
        ep.tracks = vec![track(1, "Giant"), track(2, "Shake and Tremble")];
        assert!(!shares_a_track(&ep, &["Introduction", "Hail Bop", "Default - Mad Professor Dub"]));
        assert!(shares_a_track(&ep, &["Giant (Radio Edit)", "Reflections"]));
        assert!(shares_a_track(&release("Django Django", "ep", "2015"), &["Introduction"]));
    }

    fn album(id: &str, name: &str, date: &str, single: bool) -> SpotifyAlbum {
        SpotifyAlbum { id: id.into(), name: name.into(), date: date.into(), single }
    }

    #[test]
    fn an_edition_is_dropped_from_the_title_and_nothing_else() {
        assert_eq!(album_key("Romance (Deluxe Edition)"), album_key("Romance"));
        assert_eq!(album_key("Loaded [2015 Remaster]"), album_key("Loaded"));
        assert_eq!(album_key("Electro-Shock Blues - 25th Anniversary Expanded"), album_key("Electro-Shock Blues"));
        assert_eq!(album_key("Ici et là‐bas"), album_key("Ici et la bas"));
        assert_eq!(album_key("Hall & Oates"), album_key("Hall and Oates"));
        // a parenthesis that is part of the title stays
        assert_ne!(album_key("(I Can't Get No) Satisfaction"), album_key("Satisfaction"));
        assert_ne!(album_key("Blinking Lights (and Other Revelations)"), album_key("Blinking Lights"));
        assert!(is_edition("Romance (Deluxe Edition)"));
        assert!(!is_edition("Romance"));
        // a credit is not part of the title, nor an edition
        assert_eq!(album_key("Back To Earth (feat. Patrik Boman & Ronnie Gardiner)"), album_key("Back to Earth"));
        assert_eq!(album_key("Heaven [ft. Someone] (Deluxe)"), album_key("Heaven"));
        assert_eq!(album_key("Heaven - Featuring Someone"), album_key("Heaven"));
        assert!(!is_edition("Back To Earth (feat. Patrik Boman & Ronnie Gardiner)"));
        assert!(is_edition("Heaven (feat. Someone) [2009 Remaster]"));
        assert_ne!(album_key("Feather (Featherweight)"), album_key("Feather"));
    }

    /// 0028 §5, case by case.
    #[test]
    fn each_release_finds_the_edition_that_plays_it() {
        let mut linked = release("Dogrel", "album", "2019-04-12");
        linked.spotify = Some("linked".into());
        let mut is_this_it = release("Is This It", "album", "2001-01-27");
        is_this_it.spotify = Some("iti".into());
        let releases = vec![
            // the remaster of a 1967 album, dated 2012 by Spotify: the
            // title is unique, the date does not matter
            release("The Velvet Underground & Nico", "album", "1967-03-12"),
            // the original ahead of the deluxe
            release("Romance", "album", "2024-08-23"),
            // MusicBrainz's own link wins, whatever Spotify lists
            linked,
            // the single and the album of one title: the album wins (0066)
            release("White Light/White Heat", "single", "1967-11"),
            release("White Light/White Heat", "album", "1968-01-30"),
            // only the deluxe exists: it plays
            release("Shadow People", "album", "2018-01-26"),
            // nothing on Spotify: it does not play
            release("Evil Mothers", "album", "1974"),
            // a linked album is its release's alone: the single of the
            // same title does not take it too
            is_this_it,
            release("Is This It", "single", "2003-09-23"),
        ];
        let albums = vec![
            album("vu-remaster", "The Velvet Underground & Nico (45th Anniversary)", "2012-01-01", false),
            album("romance-deluxe", "Romance (Deluxe Edition)", "2025-03-01", false),
            album("romance", "Romance", "2024-08-23", false),
            album("dogrel-other", "Dogrel", "2019-04-12", false),
            // dated by its reissue's year, closer to the single's: the kind
            // decides before the year
            album("wlwh-album", "White Light/White Heat", "1967-01-01", false),
            album("wlwh-single", "White Light / White Heat", "1967-11-01", true),
            album("shadow-deluxe", "Shadow People (Deluxe)", "2019-05-01", false),
            album("iti", "Is This It", "2001-01-27", false),
        ];
        let matched: HashMap<usize, String> = match_albums(&releases, &albums).into_iter().collect();
        assert_eq!(matched[&0], "vu-remaster");
        assert_eq!(matched[&1], "romance");
        assert_eq!(matched[&2], "linked");
        // the album takes its own, not the single's (the kind before the
        // year), and the single of its title does not play (0066)
        assert!(!matched.contains_key(&3), "{matched:?}");
        assert_eq!(matched[&4], "wlwh-album");
        assert_eq!(matched[&5], "shadow-deluxe");
        assert!(!matched.contains_key(&6));
        assert_eq!(matched[&7], "iti");
        assert!(!matched.contains_key(&8), "{matched:?}");
    }

    /// A cache of before the blocked tracks were kept says it does not
    /// know them, rather than that there are none.
    #[test]
    fn an_older_match_does_not_know_its_blocked_tracks() {
        let old: Matched = serde_json::from_str(r#"{"complete":true,"tracks":[],"rule":6}"#).unwrap();
        assert!(old.blocked.is_none());
    }

    /// The whole edition plays, dated and titled by the release.
    #[test]
    fn a_matched_album_gives_its_whole_edition() {
        let track = |name: &str, uri: &str, number, disc, playable| crate::spotify::AlbumTrack {
            name: name.into(),
            uri: uri.into(),
            number,
            disc,
            duration_ms: 0,
            playable,
        };
        let album = crate::spotify::Album {
            tracks: vec![
                track("Sweet Jane", "spotify:track:a", 1, 1, true),
                track("Sweet Jane - Demo", "spotify:track:b", 1, 2, true),
                track("Gone", "spotify:track:c", 2, 2, false),
            ],
            ..Default::default()
        };
        let tail = tail_of(&release("Loaded", "album", "1970-11"), &album);
        assert_eq!(tail.len(), 2);
        assert!(tail.iter().all(|t| t.album == "Loaded" && t.released == "1970-11" && !t.single));
        assert_eq!((tail[1].disc, tail[1].number), (2, 1));
        // what does not play here is kept apart, for the album's page
        let blocked = blocked_of(&release("Loaded", "album", "1970-11"), &album);
        assert_eq!(blocked.len(), 1);
        assert_eq!((blocked[0].title.as_str(), blocked[0].disc, blocked[0].number), ("Gone", 2, 2));
    }

    #[test]
    fn variants_of_the_same_title_merge() {
        let a = normalize("A Forest");
        assert_eq!(a, normalize("A Forest - 2005 Remaster"));
        assert_eq!(a, normalize("A Forest (Remastered)"));
        assert_eq!(a, normalize("a  forest!"));
        // but two different titles stay different
        assert_ne!(a, normalize("A Forest Fire"));
        assert_ne!(normalize("Lullaby"), normalize("Lovesong"));
    }
}

//! What forkstify reads from Spotify — a track for a title, an artist's
//! releases, an album, the covers, the listener's library — through the
//! **librespot session**, the one the sound opens, with no client id of
//! ours (0048). The Web API is not read any more: a free project cannot
//! get a client id for more than five people, and the ids the free
//! ecosystem borrowed are closed or refused (0047,
//! `docs/design/spotify.md`).
//!
//! **No search.** The session has none, and the web player's refuses any
//! client but its own: a track is found in its artist's catalogue, by the
//! artist's Spotify id, and the id through MusicBrainz (0048).
//!
//! The surface is forkstify's operations, never an address: a Web API
//! strategy, the user's own client id, could come back behind it as a way
//! out (0048), it is not written.
//!
//! A lookup that did not go through is never a "no match": the two are
//! separate outcomes (`Resolved`), only the real absence is cached, and a
//! session that does not open says so instead of looking like a missing
//! track.

use librespot_core::cache::Cache;
use librespot_core::{Session, SessionConfig, SpotifyId};
use librespot_protocol::extended_metadata::{BatchedEntityRequest, EntityRequest, ExtensionQuery};
use librespot_protocol::extension_kind::ExtensionKind;
use librespot_protocol::metadata;
use protobuf::{EnumOrUnknown, Message};
use std::collections::HashMap;

/// The official desktop client's id, the one librespot signs the sound in
/// with, and the redirect its OAuth example uses: what the sound's browser
/// sign-in asks Spotify for (0047, kept by 0048 for the sound only).
const CLIENT_ID: &str = "65b708073fc0480ea92a077233ca87bd";
const REDIRECT_URI: &str = "http://127.0.0.1:8898/login";
fn resolve_cache() -> std::path::PathBuf {
    // shared by every profile: universal on one machine (0034)
    crate::profile::shared_cache().join("resolve-cache.json")
}
/// A track's album and cover, by its address (`art`): shared by every
/// profile like the resolution cache (0034), on this machine only — it is
/// Spotify Content (0030).
fn art_cache() -> std::path::PathBuf {
    crate::profile::shared_cache().join("art-cache.json")
}

/// What a row shows beside a track: its album and its cover (about
/// 300 px) — Spotify asks for the cover wherever the track plays
/// (Developer Policy II.5).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Art {
    pub album: String,
    pub cover: Option<String>,
}

/// The art known on this machine, by track address.
pub fn load_art() -> HashMap<String, Art> {
    std::fs::read_to_string(art_cache())
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn save_art(art: &HashMap<String, Art>) {
    if let Ok(text) = serde_json::to_string(art) {
        let _ = std::fs::write(art_cache(), text);
    }
}

// --- through the browser, for the desktop app's assistant (0045) ---

/// Spotify's authorization page in the browser, the code back on a
/// listener at the redirect's port, exchanged with PKCE. `show` gets the
/// page's address, to open it again; `keep_going` stops the wait. A "no"
/// on Spotify's page is `hub::auth::DECLINED`. The token's answer.
fn through_browser(client_id: &str, redirect: &str, scopes: &[&str], show: &dyn Fn(&str), keep_going: &dyn Fn() -> bool) -> Result<serde_json::Value, String> {
    use crate::hub::auth::{challenge, encode, random, wait_for_code};
    let port = redirect.rsplit(':').next().and_then(|rest| rest.split('/').next()).unwrap_or("0");
    let listener = std::net::TcpListener::bind(format!("127.0.0.1:{port}")).map_err(|e| format!("port {port} is taken on this computer ({e}) — close what uses it, then try again"))?;
    let verifier = random(64);
    let state = random(24);
    let url = format!(
        "https://accounts.spotify.com/authorize?client_id={client_id}&response_type=code&redirect_uri={}&code_challenge_method=S256&code_challenge={}&state={state}&scope={}",
        encode(redirect),
        challenge(&verifier),
        encode(&scopes.join(" ")),
    );
    show(&url);
    let _ = std::process::Command::new("xdg-open").arg(&url).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn();
    let code = wait_for_code(&listener, "/login", &state, keep_going)?;
    let answer = ureq::post("https://accounts.spotify.com/api/token")
        .send_form(&[
            ("grant_type", "authorization_code"),
            ("code", &code),
            ("redirect_uri", redirect),
            ("client_id", client_id),
            ("code_verifier", &verifier),
        ])
        .map_err(|e| format!("Spotify did not give the token ({e})"))?;
    answer.into_json().map_err(|e| e.to_string())
}

/// The sound's token, through the browser: what the phone hands over
/// otherwise. Blocking.
pub fn sound_token(show: &dyn Fn(&str), keep_going: &dyn Fn() -> bool) -> Result<String, String> {
    let answer = through_browser(CLIENT_ID, REDIRECT_URI, &["streaming"], show, keep_going)?;
    answer["access_token"].as_str().map(str::to_string).ok_or_else(|| "Spotify gave no token".to_string())
}


/// How many entities one batched metadata call asks for: 500 answered
/// at once in the probe (2026-12-06).
const BATCH: usize = 500;
/// Liked tracks read at most: a library beyond that says nothing more
/// about taste.
pub const MAX_LIKED: usize = 5000;

/// Outcome of a title lookup. `Absent` is an answer from Spotify (worth
/// caching); `Failed` means the question never got asked (never cached).
pub enum Resolved {
    Track(String),
    Absent,
    Failed(String),
}

/// One row of a track search: enough to tell two versions of a title apart.
#[derive(Clone, Debug)]
pub struct SearchHit {
    pub title: String,
    pub artist: String,
    /// The main artist's Spotify id: what a card generated from this hit
    /// is identified by, ahead of the name (23/09/2026).
    pub artist_id: String,
    pub uri: String,
    pub album: String,
    /// The release year alone — "1964" — or empty when Spotify has none.
    pub year: String,
    pub duration_ms: u64,
}

/// A track of an artist's catalogue, as the pick reads it.
#[derive(Clone, Debug, Default)]
struct Hit {
    uri: String,
    name: String,
    album: String,
    /// (id, name), the main artist first.
    artists: Vec<(String, String)>,
    playable: bool,
    /// The album's year, for the search's rows.
    year: String,
    duration_ms: u32,
}

#[derive(Clone, Debug, Default)]
pub struct Album {
    pub id: String,
    pub name: String,
    /// "1998-09-22", "1998-09" or "1998", as precise as Spotify knows it.
    pub date: String,
    /// A single or an EP rather than an album.
    pub single: bool,
    /// The cover, about 300 px.
    pub cover: Option<String>,
    pub tracks: Vec<AlbumTrack>,
}

#[derive(Clone, Debug, Default)]
pub struct AlbumTrack {
    pub name: String,
    pub uri: String,
    pub number: u32,
    pub disc: u32,
    pub duration_ms: u32,
    /// Spotify plays it in this country.
    pub playable: bool,
}

/// One of the listener's playlists, as the step lists them.
#[derive(Clone, Debug)]
pub struct PlaylistInfo {
    pub id: String,
    pub name: String,
    pub tracks: usize,
    /// "you", "spotify", or "someone else".
    pub owner: String,
}

/// The main artist of an item of the library: (item, artist id, name).
pub type Credit = (String, String, String);

/// Does this text (a track or album name) mark a live recording? Token-based
/// so "deliver" doesn't count as "live".
pub fn is_live(text: &str) -> bool {
    let lower = text.to_lowercase();
    if lower.contains("en public") {
        return true;
    }
    lower
        .split(|c: char| !c.is_alphanumeric())
        .any(|word| matches!(word, "live" | "unplugged" | "concert" | "vivo"))
}

/// The cache key of a resolution. The artist's id is part of it when the
/// card has one: an address found by name alone, before the id was
/// looked at, is not reused for a card that is identified.
fn resolve_key(title: &str, artist: &str, artist_id: Option<&str>) -> String {
    match artist_id {
        Some(id) => format!("{artist}\u{1}{title}\u{1}{id}"),
        None => format!("{artist}\u{1}{title}"),
    }
}

/// A title as compared: the version noise off, accents and punctuation
/// folded.
fn title_key(title: &str) -> String {
    crate::generate::fold_text(&crate::discography::clean_title(title))
}

/// `Reader::top_titles` for a blocking thread: what tells an artist from
/// its namesakes when a card is drafted (`generate::Heard`, 0099).
pub fn heard(
    reader: std::sync::Arc<tokio::sync::Mutex<Reader>>,
    handle: tokio::runtime::Handle,
) -> impl Fn(&str) -> Result<Vec<String>, String> {
    move |id| handle.block_on(async { reader.lock().await.top_titles(id).await })
}

/// The track to play among an artist's: playable, by the artist — by
/// the id we hold when any carries it, else by name — of the title asked,
/// its version noise aside, and studio rather than live when asked. Never
/// another title: that is an absence, not a guess.
fn pick(hits: &[Hit], title: &str, artist: &str, artist_id: Option<&str>, prefer_studio: bool) -> Option<String> {
    let playable: Vec<&Hit> = hits.iter().filter(|h| h.playable).collect();
    let by_id = |h: &&Hit| artist_id.is_some_and(|id| h.artists.iter().any(|(a, _)| a == id));
    let wanted = crate::generate::fold_text(artist);
    let by_name = |h: &&Hit| h.artists.iter().any(|(_, name)| crate::generate::fold_text(name) == wanted);
    let by_artist: Vec<&Hit> = if playable.iter().any(by_id) {
        playable.iter().copied().filter(by_id).collect()
    } else {
        playable.iter().copied().filter(by_name).collect()
    };
    let key = title_key(title);
    let candidates: Vec<&Hit> = by_artist.into_iter().filter(|h| !key.is_empty() && title_key(&h.name) == key).collect();
    let studio = candidates.iter().find(|h| !is_live(&h.name) && !is_live(&h.album));
    prefer_studio
        .then_some(studio)
        .flatten()
        .or_else(|| candidates.first())
        .map(|h| h.uri.clone())
}

fn base62(gid: &[u8]) -> Option<String> {
    SpotifyId::from_raw(gid).ok()?.to_base62().ok()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// An album's date, as precise as Spotify knows it.
fn date_of(album: &metadata::Album) -> String {
    let Some(date) = album.date.as_ref() else { return String::new() };
    match (date.year(), date.month(), date.day()) {
        (0, _, _) => String::new(),
        (y, 0, _) => format!("{y:04}"),
        (y, m, 0) => format!("{y:04}-{m:02}"),
        (y, m, d) => format!("{y:04}-{m:02}-{d:02}"),
    }
}

/// The cover nearest 300 px, the one a row or a mosaic cell needs.
fn cover_of(album: &metadata::Album) -> Option<String> {
    let images = album.cover_group.as_ref().map(|g| g.image.as_slice()).filter(|i| !i.is_empty()).unwrap_or(&album.cover);
    images
        .iter()
        .min_by_key(|image| (image.width() - 300).abs())
        .map(|image| format!("https://i.scdn.co/image/{}", hex(image.file_id())))
}

/// Does a restriction keep this track from playing in `country`? An
/// unknown country restricts nothing.
fn restricted(restrictions: &[metadata::Restriction], country: &str) -> bool {
    if country.is_empty() {
        return false;
    }
    let listed = |codes: &str| codes.as_bytes().chunks(2).any(|code| code == country.as_bytes());
    restrictions.iter().any(|r| {
        (r.has_countries_allowed() && !listed(r.countries_allowed()))
            || (r.has_countries_forbidden() && listed(r.countries_forbidden()))
    })
}

/// A track plays here: no restriction says otherwise, or Spotify holds
/// another copy that librespot falls back on.
fn playable(track: &metadata::Track, country: &str) -> bool {
    !restricted(&track.restriction, country) || !track.alternative.is_empty()
}

/// Entities' metadata, `BATCH` to a call: (uri, the message's bytes).
async fn metadata(session: &Session, uris: &[String], kind: ExtensionKind) -> Result<Vec<(String, Vec<u8>)>, String> {
    let mut out = Vec::new();
    for chunk in uris.chunks(BATCH) {
        let request = BatchedEntityRequest {
            entity_request: chunk
                .iter()
                .map(|uri| EntityRequest {
                    entity_uri: uri.clone(),
                    query: vec![ExtensionQuery { extension_kind: EnumOrUnknown::new(kind), ..Default::default() }],
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        };
        let answer = session
            .spclient()
            .get_extended_metadata(request)
            .await
            .map_err(|e| format!("Spotify did not answer ({e})"))?;
        for data in answer.extended_metadata.iter().flat_map(|e| e.extension_data.iter()) {
            if let Some(value) = data.extension_data.as_ref() {
                out.push((data.entity_uri.clone(), value.value.clone()));
            }
        }
    }
    Ok(out)
}

async fn tracks_of(session: &Session, uris: &[String]) -> Result<Vec<(String, metadata::Track)>, String> {
    Ok(metadata(session, uris, ExtensionKind::TRACK_V4)
        .await?
        .into_iter()
        .filter_map(|(uri, bytes)| Some((uri, metadata::Track::parse_from_bytes(&bytes).ok()?)))
        .collect())
}

async fn albums_of(session: &Session, uris: &[String]) -> Result<Vec<(String, metadata::Album)>, String> {
    Ok(metadata(session, uris, ExtensionKind::ALBUM_V4)
        .await?
        .into_iter()
        .filter_map(|(uri, bytes)| Some((uri, metadata::Album::parse_from_bytes(&bytes).ok()?)))
        .collect())
}

/// Whole albums: their metadata, then their tracks' — an album lists its
/// tracks by id only.
async fn whole_albums(session: &Session, uris: &[String]) -> Result<Vec<Album>, String> {
    let albums = albums_of(session, uris).await?;
    let track_uris: Vec<String> = albums
        .iter()
        .flat_map(|(_, a)| a.disc.iter().flat_map(|d| d.track.iter()))
        .filter_map(|t| base62(t.gid()).map(|id| format!("spotify:track:{id}")))
        .collect();
    let tracks: HashMap<String, metadata::Track> = tracks_of(session, &track_uris).await?.into_iter().collect();
    let country = session.country();
    Ok(albums
        .into_iter()
        .map(|(uri, album)| {
            let mut out = Album {
                id: uri.strip_prefix("spotify:album:").unwrap_or(&uri).to_string(),
                name: album.name().to_string(),
                date: date_of(&album),
                single: !matches!(album.type_(), metadata::album::Type::ALBUM | metadata::album::Type::COMPILATION),
                cover: cover_of(&album),
                tracks: Vec::new(),
            };
            for disc in &album.disc {
                for listed in &disc.track {
                    let Some(id) = base62(listed.gid()) else { continue };
                    let uri = format!("spotify:track:{id}");
                    let Some(track) = tracks.get(&uri) else { continue };
                    out.tracks.push(AlbumTrack {
                        name: track.name().to_string(),
                        uri,
                        number: track.number().max(0) as u32,
                        disc: track.disc_number().max(1) as u32,
                        duration_ms: track.duration().max(0) as u32,
                        playable: playable(track, &country),
                    });
                }
            }
            out
        })
        .collect())
}

/// The track's main artist as the metadata gives it.
fn main_artist(artists: &[metadata::Artist]) -> Option<(String, String)> {
    let first = artists.first()?;
    Some((base62(first.gid())?, first.name().to_string()))
}

async fn artist_of(session: &Session, id: &str) -> Result<metadata::Artist, String> {
    metadata(session, &[format!("spotify:artist:{id}")], ExtensionKind::ARTIST_V4)
        .await?
        .into_iter()
        .next()
        .and_then(|(_, bytes)| metadata::Artist::parse_from_bytes(&bytes).ok())
        .ok_or_else(|| "Spotify does not know this artist".to_string())
}

/// An artist's albums and singles: each group lists the copies of one
/// release, the first is it.
fn releases_of(artist: &metadata::Artist) -> Vec<String> {
    firsts(artist.album_group.iter().chain(artist.single_group.iter()))
}

/// What a discography's releases are matched against (0060): the albums
/// and singles, and the compilations — Spotify files Voulzy's
/// *Recollection* (2008) there, and MusicBrainz's release of it never
/// played. Only a title match takes one, as any album.
fn matchable_of(artist: &metadata::Artist) -> Vec<String> {
    firsts(artist.album_group.iter().chain(artist.single_group.iter()).chain(artist.compilation_group.iter()))
}

fn firsts<'a>(groups: impl Iterator<Item = &'a metadata::AlbumGroup>) -> Vec<String> {
    groups
        .filter_map(|group| group.album.first())
        .filter_map(|album| base62(album.gid()).map(|id| format!("spotify:album:{id}")))
        .collect()
}

/// An artist's catalogue: its top tracks first — the version people play
/// — then its albums and singles, oldest first.
async fn catalogue_of(session: &Session, id: &str) -> Result<Vec<Hit>, String> {
    let artist = artist_of(session, id).await?;
    let country = session.country();
    let tops: Vec<String> = artist
        .top_track
        .iter()
        .find(|t| t.country() == country)
        .or_else(|| artist.top_track.first())
        .map(|t| t.track.iter().filter_map(|t| base62(t.gid()).map(|id| format!("spotify:track:{id}"))).collect())
        .unwrap_or_default();
    let mut hits: Vec<Hit> = tracks_of(session, &tops)
        .await?
        .into_iter()
        .map(|(uri, t)| Hit {
            uri,
            name: t.name().to_string(),
            album: t.album.as_ref().map(|a| a.name().to_string()).unwrap_or_default(),
            artists: t.artist.iter().filter_map(|a| Some((base62(a.gid())?, a.name().to_string()))).collect(),
            playable: playable(&t, &country),
            year: t.album.as_ref().map(|a| date_of(a).get(..4).unwrap_or("").to_string()).unwrap_or_default(),
            duration_ms: t.duration().max(0) as u32,
        })
        .collect();
    let mut albums = whole_albums(session, &releases_of(&artist)).await?;
    albums.sort_by(|a, b| (a.single, &a.date).cmp(&(b.single, &b.date)));
    for album in albums {
        let year = album.date.get(..4).unwrap_or("").to_string();
        for t in album.tracks {
            hits.push(Hit {
                uri: t.uri,
                name: t.name,
                album: album.name.clone(),
                artists: vec![(id.to_string(), artist.name().to_string())],
                playable: t.playable,
                year: year.clone(),
                duration_ms: t.duration_ms,
            });
        }
    }
    Ok(hits)
}

// --- the collection's paging: collection2v2's protobuf, not compiled into
// librespot, four fields written and read by hand ---

fn varint(mut value: u64, out: &mut Vec<u8>) {
    while value >= 0x80 {
        out.push((value as u8) | 0x80);
        value >>= 7;
    }
    out.push(value as u8);
}

fn text_field(number: u64, text: &str, out: &mut Vec<u8>) {
    if text.is_empty() {
        return;
    }
    varint(number << 3 | 2, out);
    varint(text.len() as u64, out);
    out.extend_from_slice(text.as_bytes());
}

fn read_varint(bytes: &[u8], at: &mut usize) -> Option<u64> {
    let (mut value, mut shift) = (0u64, 0);
    loop {
        let byte = *bytes.get(*at)?;
        *at += 1;
        value |= u64::from(byte & 0x7f) << shift;
        if byte < 0x80 {
            return Some(value);
        }
        shift += 7;
        if shift > 63 {
            return None;
        }
    }
}

/// A message's fields: (number, varint value, bytes) — what the page needs.
fn fields(bytes: &[u8]) -> Vec<(u64, u64, &[u8])> {
    let (mut at, mut out) = (0, Vec::new());
    while at < bytes.len() {
        let Some(key) = read_varint(bytes, &mut at) else { break };
        match key & 7 {
            0 => match read_varint(bytes, &mut at) {
                Some(value) => out.push((key >> 3, value, &bytes[0..0])),
                None => break,
            },
            2 => {
                let Some(len) = read_varint(bytes, &mut at) else { break };
                let end = at + len as usize;
                let Some(slice) = bytes.get(at..end) else { break };
                out.push((key >> 3, 0, slice));
                at = end;
            }
            1 => at += 8,
            5 => at += 4,
            _ => break,
        }
    }
    out
}

/// A set of the listener's collection — `collection` (liked tracks and
/// albums), `artist` (followed) — every page, up to `cap` items.
async fn collection(session: &Session, set: &str, cap: usize, mut seen: impl FnMut(usize)) -> Result<Vec<String>, String> {
    let (mut uris, mut token) = (Vec::new(), String::new());
    loop {
        let mut body = Vec::new();
        text_field(1, &session.username(), &mut body);
        text_field(2, set, &mut body);
        text_field(3, &token, &mut body);
        varint(4 << 3, &mut body);
        varint(300, &mut body);
        let mut headers = http::HeaderMap::new();
        headers.insert("Content-Type", http::HeaderValue::from_static("application/vnd.collection-v2.spotify.proto"));
        let page = session
            .spclient()
            .request(&http::Method::POST, "/collection/v2/paging", Some(headers), Some(&body))
            .await
            .map_err(|e| format!("Spotify did not give the library ({e})"))?;
        let mut next = String::new();
        for (number, _, bytes) in fields(&page) {
            match number {
                1 => {
                    let item = fields(bytes);
                    let uri = item.iter().find(|f| f.0 == 1).map(|f| String::from_utf8_lossy(f.2).to_string());
                    let removed = item.iter().any(|f| f.0 == 3 && f.1 == 1);
                    if let Some(uri) = uri.filter(|u| !u.is_empty() && !removed) {
                        uris.push(uri);
                    }
                }
                2 => next = String::from_utf8_lossy(bytes).to_string(),
                _ => {}
            }
        }
        seen(uris.len());
        if next.is_empty() || uris.len() >= cap {
            uris.truncate(cap);
            return Ok(uris);
        }
        token = next;
    }
}

/// The library and the catalog, read through the session (0048). The
/// session opens on first need, with the sound's credentials, and again
/// when Spotify drops it.
pub struct Reader {
    session: Option<Session>,
    resolved: HashMap<String, Option<String>>,
    /// An artist's catalogue, read once a run: what titles resolve in.
    catalogues: HashMap<String, Vec<Hit>>,
    /// The Spotify id found for a name, or not, once a run.
    ids: HashMap<String, Option<String>>,
    /// The same, by MBID, for the search.
    by_mbid: HashMap<String, Option<String>>,
    prefer_studio: bool,
}

impl Reader {
    /// Nothing is opened yet: the first call does.
    pub fn new(prefer_studio: bool) -> Reader {
        let resolved = std::fs::read_to_string(resolve_cache())
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        Reader { session: None, resolved, catalogues: HashMap::new(), ids: HashMap::new(), by_mbid: HashMap::new(), prefer_studio }
    }

    /// The session, opened if it is not or no longer holds.
    pub async fn session(&mut self) -> Result<Session, String> {
        if let Some(session) = self.session.as_ref().filter(|s| !s.is_invalid()) {
            return Ok(session.clone());
        }
        let cache = Cache::new(Some(crate::sound::credentials_dir()), None, None, None).map_err(|e| e.to_string())?;
        let credentials = cache.credentials().ok_or("Spotify is not signed in on this computer — connect the sound first")?;
        let session = Session::new(SessionConfig::default(), Some(cache));
        session
            .connect(credentials, false)
            .await
            .map_err(|e| format!("Spotify did not open the session ({e})"))?;
        // the country comes in a packet of its own, just after: what a
        // track's restrictions are read against
        for _ in 0..20 {
            if !session.country().is_empty() {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
        self.session = Some(session.clone());
        Ok(session)
    }

    /// Who is signed in: the user id, to tell one's own playlists apart.
    pub async fn me(&mut self) -> Result<String, String> {
        Ok(self.session().await?.username())
    }

    /// What the cache already knows of "title" by "artist", without
    /// touching the network: the screen shows first, the lookup runs behind.
    pub fn cached(&self, title: &str, artist: &str, artist_id: Option<&str>) -> Option<Resolved> {
        let key = resolve_key(title, artist, artist_id);
        self.resolved.get(&key).map(|hit| match hit {
            Some(uri) => Resolved::Track(uri.clone()),
            None => Resolved::Absent,
        })
    }

    /// Resolve "title" by "artist" to a spotify:track: uri (cached), in
    /// the artist's catalogue. `artist_id` is the card's Spotify id; a
    /// card without one has it looked for through MusicBrainz by name
    /// (`find_artist`) — not found, the track is absent, not remembered
    /// so: the id may come.
    pub async fn resolve(&mut self, title: &str, artist: &str, artist_id: Option<&str>) -> Resolved {
        if let Some(known) = self.cached(title, artist, artist_id) {
            return known;
        }
        let id = match artist_id {
            Some(id) => id.to_string(),
            None => match self.ids.get(artist).cloned() {
                Some(Some(id)) => id,
                Some(None) => return Resolved::Absent,
                None => match self.find_artist(None, artist).await {
                    Ok(found) => {
                        self.ids.insert(artist.to_string(), found.clone());
                        match found {
                            Some(id) => id,
                            None => return Resolved::Absent,
                        }
                    }
                    Err(why) => return Resolved::Failed(why),
                },
            },
        };
        let hits = match self.catalogue(&id).await {
            Ok(hits) => hits,
            // no answer is not an answer, and is not remembered as one
            Err(why) => return Resolved::Failed(why),
        };
        let studio = self.prefer_studio && !is_live(title);
        let uri = pick(&hits, title, artist, Some(&id), studio);
        self.resolved.insert(resolve_key(title, artist, artist_id), uri.clone());
        if let Ok(text) = serde_json::to_string(&self.resolved) {
            let _ = std::fs::write(resolve_cache(), text);
        }
        match uri {
            Some(uri) => Resolved::Track(uri),
            None => Resolved::Absent,
        }
    }

    /// An artist's catalogue, read once a run (`catalogue_of`).
    async fn catalogue(&mut self, id: &str) -> Result<Vec<Hit>, String> {
        if let Some(hits) = self.catalogues.get(id) {
            return Ok(hits.clone());
        }
        let session = self.session().await?;
        let hits = catalogue_of(&session, id).await?;
        self.catalogues.insert(id.to_string(), hits.clone());
        Ok(hits)
    }

    /// The same, the lock held only to look in the cache and keep the
    /// answer: what the search reads with, so it never holds up a track.
    async fn catalogue_shared(reader: &std::sync::Arc<tokio::sync::Mutex<Reader>>, id: &str) -> Result<Vec<Hit>, String> {
        let session = {
            let mut me = reader.lock().await;
            if let Some(hits) = me.catalogues.get(id) {
                return Ok(hits.clone());
            }
            me.session().await?
        };
        let hits = catalogue_of(&session, id).await?;
        reader.lock().await.catalogues.insert(id.to_string(), hits.clone());
        Ok(hits)
    }

    /// The Spotify id MusicBrainz links an artist's MBID to, checked
    /// against Spotify's name for them — once a run, the lock not held
    /// while MusicBrainz answers.
    async fn spotify_of(reader: &std::sync::Arc<tokio::sync::Mutex<Reader>>, mbid: &str, name: &str) -> Result<Option<String>, String> {
        if let Some(known) = reader.lock().await.by_mbid.get(mbid) {
            return Ok(known.clone());
        }
        // the index carries MusicBrainz's link (0088): no call for it
        let found = match crate::names::current().and_then(|index| index.spotify_of(mbid)) {
            Some(found) => found,
            None => {
                let (owned, who) = (mbid.to_string(), name.to_string());
                tokio::task::spawn_blocking(move || crate::generate::spotify_id(Some(&owned), &who))
                    .await
                    .map_err(|e| e.to_string())??
            }
        };
        let checked = match found {
            Some(id) => {
                let session = reader.lock().await.session().await?;
                let artist = artist_of(&session, &id).await?;
                (crate::generate::fold_text(artist.name()) == crate::generate::fold_text(name)).then_some(id)
            }
            None => None,
        };
        reader.lock().await.by_mbid.insert(mbid.to_string(), checked.clone());
        Ok(checked)
    }

    /// The free search (0048) — Spotify has none for forkstify: the
    /// artists MusicBrainz finds whose name the query holds, read on
    /// Spotify through the ids it links — their top tracks, or the titles
    /// the query's other words name; when no artist is named, the albums
    /// MusicBrainz finds, matched in their artist's on Spotify — and so
    /// too when the artists named give nothing. `latest`
    /// says whether this query is still the one asked: a later one stops
    /// it between two calls.
    pub async fn search(
        reader: &std::sync::Arc<tokio::sync::Mutex<Reader>>,
        query: &str,
        latest: &dyn Fn() -> bool,
    ) -> Result<Vec<SearchHit>, String> {
        // the names index first (0088), the hub's files when it names
        // nobody (0096, 3)
        let indexed = crate::names::current().map(|index| index.search_artists(query)).unwrap_or_default();
        let artists = if indexed.is_empty() {
            let asked = query.to_string();
            tokio::task::spawn_blocking(move || crate::generate::search_artists(&asked))
                .await
                .map_err(|e| e.to_string())??
        } else {
            indexed
        };
        let mut hits = Vec::new();
        if !artists.is_empty() {
            for (mbid, name, rest) in artists.into_iter().take(3) {
                if !latest() {
                    break;
                }
                let Some(id) = Self::spotify_of(reader, &mbid, &name).await? else { continue };
                let mut seen = std::collections::HashSet::new();
                let tracks: Vec<Hit> = Self::catalogue_shared(reader, &id)
                    .await?
                    .into_iter()
                    .filter(|h| h.playable)
                    .filter(|h| {
                        let title = crate::generate::fold_text(&h.name);
                        rest.iter().all(|w| title.contains(w.as_str()))
                    })
                    .filter(|h| seen.insert(title_key(&h.name)))
                    .take(8)
                    .collect();
                hits.extend(tracks.into_iter().map(|h| SearchHit {
                    title: h.name,
                    artist: name.clone(),
                    artist_id: id.clone(),
                    uri: h.uri,
                    album: h.album,
                    year: h.year,
                    duration_ms: u64::from(h.duration_ms),
                }));
            }
            // an artist of that name with nothing on Spotify is not an
            // answer: the albums are asked then
            if !hits.is_empty() {
                return Ok(hits);
            }
        }
        // the albums: the names index's alone (0096, 3)
        let albums = crate::names::current().map(|index| index.search_albums(query)).unwrap_or_default();
        for (release, mbid, name) in albums.into_iter().take(3) {
            if !latest() {
                break;
            }
            let Some(id) = Self::spotify_of(reader, &mbid, &name).await? else { continue };
            let session = reader.lock().await.session().await?;
            let artist = artist_of(&session, &id).await?;
            let listed: Vec<crate::discography::SpotifyAlbum> = albums_of(&session, &matchable_of(&artist))
                .await?
                .iter()
                .map(|(uri, album)| crate::discography::SpotifyAlbum {
                    id: uri.strip_prefix("spotify:album:").unwrap_or(uri).to_string(),
                    name: album.name().to_string(),
                    date: date_of(album),
                    single: !matches!(album.type_(), metadata::album::Type::ALBUM | metadata::album::Type::COMPILATION),
                })
                .collect();
            let Some((_, album_id)) = crate::discography::match_albums(std::slice::from_ref(&release), &listed).into_iter().next() else {
                continue;
            };
            for album in whole_albums(&session, &[format!("spotify:album:{album_id}")]).await? {
                let names: Vec<&str> = album.tracks.iter().map(|t| t.name.as_str()).collect();
                if release.spotify.is_none() && !crate::discography::shares_a_track(&release, &names) {
                    continue;
                }
                let year = release.date.get(..4).unwrap_or("").to_string();
                hits.extend(album.tracks.into_iter().filter(|t| t.playable).map(|t| SearchHit {
                    title: t.name,
                    artist: name.clone(),
                    artist_id: id.clone(),
                    uri: t.uri,
                    album: release.title.clone(),
                    year: year.clone(),
                    duration_ms: u64::from(t.duration_ms),
                }));
            }
        }
        Ok(hits)
    }

    /// The Spotify id of an artist, through MusicBrainz: the one its page
    /// links — by the card's MBID when it has one, else by its name when
    /// exactly one artist bears it — and only when Spotify gives that
    /// artist the same name. `None`: nothing sure.
    pub async fn find_artist(&mut self, mbid: Option<&str>, name: &str) -> Result<Option<String>, String> {
        let (mbid, owned) = (mbid.map(String::from), name.to_string());
        let found = tokio::task::spawn_blocking(move || crate::generate::spotify_id(mbid.as_deref(), &owned))
            .await
            .map_err(|e| e.to_string())??;
        let Some(id) = found else { return Ok(None) };
        let session = self.session().await?;
        let artist = artist_of(&session, &id).await?;
        let same = crate::generate::fold_text(artist.name()) == crate::generate::fold_text(name);
        Ok(same.then_some(id))
    }

    /// An artist's top tracks as Spotify has them, by title, each song
    /// once (a remaster and its original are one): the tops of a card born raw
    /// (0085, `spotify_tops`), kept on this machine only (0030).
    pub async fn top_titles(&mut self, id: &str) -> Result<Vec<String>, String> {
        let session = self.session().await?;
        let artist = artist_of(&session, id).await?;
        let country = session.country();
        let uris: Vec<String> = artist
            .top_track
            .iter()
            .find(|t| t.country() == country)
            .or_else(|| artist.top_track.first())
            .map(|t| t.track.iter().filter_map(|t| base62(t.gid()).map(|id| format!("spotify:track:{id}"))).collect())
            .unwrap_or_default();
        let mut seen = std::collections::HashSet::new();
        Ok(tracks_of(&session, &uris)
            .await?
            .into_iter()
            .map(|(_, t)| t.name().to_string())
            .filter(|title| !title.is_empty() && seen.insert(title_key(title)))
            .collect())
    }

    /// What plays an artist's discography (0027 §4, 0028 §5): the
    /// artist's albums and singles, matched to the releases
    /// `discography/` lists, then the tracks of the matched albums.
    /// Returns the tail, whether it is complete — a call that fails
    /// after the artist's keeps what came, and the next need matches
    /// again —, and whether the matched albums held tracks Spotify plays
    /// nowhere and nothing else (Godspeed You! Black Emperor, 2026-12-13).
    ///
    /// The lock is held to open the session only, never across the calls:
    /// the tracks to play must not queue behind a match (Joel, 2026-10-20).
    pub async fn discography(
        reader: &std::sync::Arc<tokio::sync::Mutex<Reader>>,
        spotify_id: &str,
        releases: &[crate::releases::Release],
    ) -> Result<(Vec<crate::discography::TailTrack>, bool, bool), String> {
        let session = reader.lock().await.session().await?;
        let artist = artist_of(&session, spotify_id).await?;
        let found = albums_of(&session, &matchable_of(&artist)).await?;
        let albums: Vec<crate::discography::SpotifyAlbum> = found
            .iter()
            .map(|(uri, album)| crate::discography::SpotifyAlbum {
                id: uri.strip_prefix("spotify:album:").unwrap_or(uri).to_string(),
                name: album.name().to_string(),
                date: date_of(album),
                single: !matches!(album.type_(), metadata::album::Type::ALBUM | metadata::album::Type::COMPILATION),
            })
            .collect();
        let matched = crate::discography::match_albums(releases, &albums);
        let wanted: Vec<String> = matched.iter().map(|(_, id)| format!("spotify:album:{id}")).collect();
        let whole = match whole_albums(&session, &wanted).await {
            Ok(whole) => whole,
            Err(_) => return Ok((Vec::new(), false, false)),
        };
        let mut tracks = Vec::new();
        let mut listed = 0;
        for (index, id) in &matched {
            if let Some(album) = whole.iter().find(|a| &a.id == id) {
                // found by its title only: it must share a song (0065) —
                // the album MusicBrainz or Joel linked is not judged
                let names: Vec<&str> = album.tracks.iter().map(|t| t.name.as_str()).collect();
                if releases[*index].spotify.is_none() && !crate::discography::shares_a_track(&releases[*index], &names) {
                    continue;
                }
                listed += album.tracks.len();
                tracks.extend(crate::discography::tail_of(&releases[*index], album));
            }
        }
        let unplayable = tracks.is_empty() && listed > 0;
        Ok((tracks, true, unplayable))
    }

    /// `tA` outside the discography: the album of a track, whole.
    pub async fn album_of_track(reader: &std::sync::Arc<tokio::sync::Mutex<Reader>>, track: &str) -> Result<Album, String> {
        let session = reader.lock().await.session().await?;
        let (_, found) = tracks_of(&session, &[track.to_string()]).await?.into_iter().next().ok_or("Spotify does not know this track")?;
        let id = found.album.as_ref().and_then(|a| base62(a.gid())).ok_or("the track carries no album")?;
        whole_albums(&session, &[format!("spotify:album:{id}")]).await?.into_iter().next().ok_or_else(|| "Spotify does not know its album".to_string())
    }

    /// The album and cover of tracks by their address: what a row shows
    /// when the artist's discography is not harvested, or holds another
    /// copy of the track. An address Spotify no longer knows is left out.
    pub async fn art(reader: &std::sync::Arc<tokio::sync::Mutex<Reader>>, uris: &[String]) -> Result<Vec<(String, Art)>, String> {
        let session = reader.lock().await.session().await?;
        let tracks: Vec<String> = uris.iter().filter(|u| u.starts_with("spotify:track:")).cloned().collect();
        let found = tracks_of(&session, &tracks).await?;
        // a track's album carries its cover most of the time; the albums
        // asked for the rest
        let bare: Vec<String> = found
            .iter()
            .filter_map(|(_, t)| t.album.as_ref())
            .filter(|a| cover_of(a).is_none())
            .filter_map(|a| base62(a.gid()).map(|id| format!("spotify:album:{id}")))
            .collect();
        let covers: HashMap<String, Option<String>> = if bare.is_empty() {
            HashMap::new()
        } else {
            albums_of(&session, &bare).await.unwrap_or_default().into_iter().map(|(uri, a)| (uri, cover_of(&a))).collect()
        };
        Ok(found
            .into_iter()
            .filter_map(|(uri, track)| {
                let album = track.album.as_ref()?;
                let cover = cover_of(album).or_else(|| {
                    let id = base62(album.gid())?;
                    covers.get(&format!("spotify:album:{id}")).cloned().flatten()
                });
                Some((uri, Art { album: album.name().to_string(), cover }))
            })
            .collect())
    }

    // --- the library, for the harvest (`library.rs`) ---

    /// The liked tracks (up to `MAX_LIKED`) and liked albums, by address.
    pub async fn liked(&mut self, seen: impl FnMut(usize)) -> Result<(Vec<String>, Vec<String>), String> {
        let session = self.session().await?;
        let all = collection(&session, "collection", usize::MAX, seen).await?;
        let (mut tracks, albums): (Vec<String>, Vec<String>) = all.into_iter().partition(|u| u.starts_with("spotify:track:"));
        let albums = albums.into_iter().filter(|u| u.starts_with("spotify:album:")).collect();
        tracks.truncate(MAX_LIKED);
        Ok((tracks, albums))
    }

    /// The followed artists: (id, name).
    pub async fn followed(&mut self) -> Result<Vec<(String, String)>, String> {
        let session = self.session().await?;
        let uris = collection(&session, "artist", usize::MAX, |_| {}).await?;
        let artists = metadata(&session, &uris, ExtensionKind::ARTIST_V4).await?;
        Ok(artists
            .into_iter()
            .filter_map(|(uri, bytes)| {
                let artist = metadata::Artist::parse_from_bytes(&bytes).ok()?;
                Some((uri.strip_prefix("spotify:artist:")?.to_string(), artist.name().to_string()))
            })
            .collect())
    }

    /// The main artist of each track or album: (item, artist id, name).
    /// `seen` hears how many are done.
    pub async fn credits(&mut self, uris: &[String], mut seen: impl FnMut(usize)) -> Result<Vec<Credit>, String> {
        let session = self.session().await?;
        let mut out = Vec::new();
        for chunk in uris.chunks(BATCH) {
            let (tracks, albums): (Vec<String>, Vec<String>) = chunk.iter().cloned().partition(|u| u.starts_with("spotify:track:"));
            for (uri, track) in tracks_of(&session, &tracks).await? {
                if let Some((id, name)) = main_artist(&track.artist) {
                    out.push((uri, id, name));
                }
            }
            for (uri, album) in albums_of(&session, &albums).await? {
                if let Some((id, name)) = main_artist(&album.artist) {
                    out.push((uri, id, name));
                }
            }
            seen(out.len());
        }
        Ok(out)
    }

    /// The listener's playlists, theirs first.
    pub async fn playlists(&mut self) -> Result<Vec<PlaylistInfo>, String> {
        let session = self.session().await?;
        let me = session.username();
        let bytes = session
            .spclient()
            .get_rootlist(0, Some(1000))
            .await
            .map_err(|e| format!("Spotify did not give the playlists ({e})"))?;
        let list = librespot_protocol::playlist4_external::SelectedListContent::parse_from_bytes(&bytes).map_err(|e| e.to_string())?;
        let contents = list.contents.as_ref().ok_or("the playlists came empty")?;
        let mut out: Vec<PlaylistInfo> = contents
            .items
            .iter()
            .zip(contents.meta_items.iter())
            .filter_map(|(item, meta)| {
                let id = item.uri().strip_prefix("spotify:playlist:")?.to_string();
                let owner = match meta.owner_username() {
                    who if who == me => "you",
                    "spotify" => "spotify",
                    _ => "someone else",
                };
                let name = meta.attributes.as_ref().map(|a| a.name().to_string()).unwrap_or_default();
                Some(PlaylistInfo { id, name, tracks: meta.length().max(0) as usize, owner: owner.to_string() })
            })
            .collect();
        let rank = |p: &PlaylistInfo| match p.owner.as_str() {
            "you" => 0,
            "someone else" => 1,
            _ => 2,
        };
        out.sort_by(|a, b| rank(a).cmp(&rank(b)).then(a.name.to_lowercase().cmp(&b.name.to_lowercase())));
        Ok(out)
    }

    /// A playlist's tracks, by address — episodes and local files left out.
    pub async fn playlist_tracks(&mut self, id: &str) -> Result<Vec<String>, String> {
        let session = self.session().await?;
        let playlist = SpotifyId::from_base62(id).map_err(|e| e.to_string())?;
        let bytes = session
            .spclient()
            .get_playlist(&playlist)
            .await
            .map_err(|e| format!("Spotify did not give the playlist ({e})"))?;
        let list = librespot_protocol::playlist4_external::SelectedListContent::parse_from_bytes(&bytes).map_err(|e| e.to_string())?;
        Ok(list
            .contents
            .as_ref()
            .map(|c| c.items.iter().map(|i| i.uri().to_string()).filter(|u| u.starts_with("spotify:track:")).collect())
            .unwrap_or_default())
    }
}

/// Percent-encode a query string component.
pub fn encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(uri: &str, artist_id: &str, name: &str) -> Hit {
        Hit {
            uri: uri.into(),
            name: name.into(),
            album: "Listen".into(),
            artists: vec![(artist_id.into(), "Boo".into())],
            playable: true,
            ..Hit::default()
        }
    }

    /// "Listen" by Boo: the first hit is Snakes in the Boot's. With the
    /// card's id the Czech group's own comes out; without one, the name
    /// alone decides.
    #[test]
    fn the_hit_by_the_right_artist_wins_over_the_first_one() {
        let hits = vec![
            hit("spotify:track:snakes", "4jPmr5uYghKDcekBZNftkh", "Listen"),
            hit("spotify:track:boo-live", "75aF8TBGAxDZlcFPDEhIIK", "Listen (Live)"),
            hit("spotify:track:boo", "75aF8TBGAxDZlcFPDEhIIK", "Listen"),
        ];
        assert_eq!(pick(&hits, "Listen", "Boo", Some("75aF8TBGAxDZlcFPDEhIIK"), true).as_deref(), Some("spotify:track:boo"));
        assert_eq!(pick(&hits, "Listen", "Boo", Some("75aF8TBGAxDZlcFPDEhIIK"), false).as_deref(), Some("spotify:track:boo-live"));
        assert_eq!(pick(&hits, "Listen", "Boo", None, true).as_deref(), Some("spotify:track:snakes"));
    }

    /// An id nobody carries — a card whose id is stale — does not empty
    /// the answer: the name alone decides.
    #[test]
    fn an_id_no_hit_carries_falls_back_to_the_name() {
        let hits = vec![hit("spotify:track:snakes", "4jPmr5uYghKDcekBZNftkh", "Listen")];
        assert_eq!(pick(&hits, "Listen", "Boo", Some("nobody"), true).as_deref(), Some("spotify:track:snakes"));
    }

    /// The search is free text: another artist's track, or another title,
    /// is an absence — never a guess.
    #[test]
    fn another_artist_or_another_title_is_no_hit() {
        let hits = vec![hit("spotify:track:boo", "75aF8TBGAxDZlcFPDEhIIK", "Listen")];
        assert_eq!(pick(&hits, "Listen", "The Cure", None, true), None);
        assert_eq!(pick(&hits, "Lullaby", "Boo", None, true), None);
        // the version noise does not count
        assert_eq!(pick(&hits, "Listen - 2004 Remaster", "Boo", None, true).as_deref(), Some("spotify:track:boo"));
    }

    #[test]
    fn an_unplayable_hit_is_no_hit() {
        let mut gone = hit("spotify:track:boo", "75aF8TBGAxDZlcFPDEhIIK", "Listen");
        gone.playable = false;
        assert_eq!(pick(&[gone], "Listen", "Boo", None, true), None);
    }

    #[test]
    fn the_cache_key_tells_an_identified_card_apart() {
        assert_ne!(resolve_key("Listen", "Boo", None), resolve_key("Listen", "Boo", Some("75aF8TBGAxDZlcFPDEhIIK")));
        assert_eq!(resolve_key("Listen", "Boo", None), "Boo\u{1}Listen");
    }

    /// The top's copy and the album's: the studio one first, then what
    /// the catalogue lists first.
    #[test]
    fn a_title_resolves_in_the_catalogue() {
        let mut live = hit("spotify:track:live", "7bu3H8JO7d0UbMoVzbo70s", "Boys Don't Cry - Live");
        live.artists[0].1 = "The Cure".into();
        let mut studio = hit("spotify:track:studio", "7bu3H8JO7d0UbMoVzbo70s", "Boys Don't Cry");
        studio.artists[0].1 = "The Cure".into();
        studio.album = "Three Imaginary Boys".into();
        let hits = vec![live, studio];
        assert_eq!(pick(&hits, "Boys Don't Cry", "The Cure", Some("7bu3H8JO7d0UbMoVzbo70s"), true).as_deref(), Some("spotify:track:studio"));
        assert_eq!(pick(&hits, "Lovesong", "The Cure", Some("7bu3H8JO7d0UbMoVzbo70s"), true), None);
    }

    /// The collection's page, written by hand: an item, a removed one,
    /// the next page's token.
    #[test]
    fn the_collection_page_reads() {
        let mut item = Vec::new();
        text_field(1, "spotify:track:a", &mut item);
        let mut removed = Vec::new();
        text_field(1, "spotify:track:b", &mut removed);
        varint(3 << 3, &mut removed);
        varint(1, &mut removed);
        let mut page = Vec::new();
        for i in [&item, &removed] {
            varint(1 << 3 | 2, &mut page);
            varint(i.len() as u64, &mut page);
            page.extend_from_slice(i);
        }
        text_field(2, "next", &mut page);
        let read = fields(&page);
        assert_eq!(read.len(), 3);
        assert_eq!(fields(read[0].2)[0].2, b"spotify:track:a");
        assert!(fields(read[1].2).iter().any(|f| f.0 == 3 && f.1 == 1));
        assert_eq!(read[2].2, b"next");
    }

    #[test]
    fn a_country_list_restricts() {
        let mut allowed = metadata::Restriction::new();
        allowed.set_countries_allowed("DEGBUS".into());
        assert!(restricted(&[allowed.clone()], "FR"));
        assert!(!restricted(&[allowed], "GB"));
        let mut forbidden = metadata::Restriction::new();
        forbidden.set_countries_forbidden("FRBE".into());
        assert!(restricted(&[forbidden.clone()], "FR"));
        assert!(!restricted(&[forbidden], ""));
    }
}

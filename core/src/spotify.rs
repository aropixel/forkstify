//! Spotify Web API: OAuth (ncspot client id, browser once then cached
//! refresh) and the one call navigation needs — resolve a title to a
//! playable track uri. Validated by spike-webapi. Resolutions are cached
//! on disk to spare the rate limit (the 429 lesson of spotify.md).
//!
//! A lookup that did not go through is never a "no match": the two are
//! separate outcomes (`Resolved`), only the real absence is cached, and a
//! dead token says so instead of looking like a missing track.

use librespot_oauth::OAuthClientBuilder;
use std::collections::HashMap;
use std::time::Instant;

/// librespot's client — the official desktop client's id, the one the
/// sound signs in with — and the redirect its OAuth example uses (0047).
/// ncspot's id is no longer used: its owner asks that it is not.
const CLIENT_ID: &str = "65b708073fc0480ea92a077233ca87bd";
const REDIRECT_URI: &str = "http://127.0.0.1:8898/login";
/// Seven scopes since the setup (workstream A, 20/09/2026): the five of
/// playing, plus the followed artists and the private playlists the
/// library harvest reads. A token granted with fewer is asked again.
const SCOPES: [&str; 7] = [
    "user-read-private",
    "user-library-read",
    "user-read-playback-state",
    "user-modify-playback-state",
    "streaming",
    "user-follow-read",
    "playlist-read-private",
];
/// The refresh token and the title → uri cache, under the state dir (0021);
/// taken over from `target/` the first time.
fn refresh_cache() -> std::path::PathBuf {
    crate::config::state_file("web-refresh-token", "target/spike-webapi-refresh")
}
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

/// The scopes the stored refresh token was granted with. A refresh token
/// keeps its scopes for life: when the list grows (the setup's harvest),
/// the browser has to be asked once more — and the product says so
/// instead of failing on the first call (`docs/design/before-release.md`).
fn scopes_cache() -> std::path::PathBuf {
    crate::config::state_dir().join("web-scopes")
}

/// What the stored token was granted to: the client, then its scopes. A
/// token of another client (ncspot's, before 0047) is asked again.
fn granted() -> String {
    format!("{CLIENT_ID} {}", SCOPES.join(" "))
}

/// Is the stored token short of the scopes the product needs now, or
/// granted to another client?
pub fn needs_reauthorization() -> bool {
    has_refresh() && std::fs::read_to_string(scopes_cache()).map_or(true, |t| t.trim() != granted())
}

fn remember_scopes() {
    let _ = std::fs::write(scopes_cache(), granted());
}

// --- through the browser, for the desktop app's assistant (0045) ---

/// Spotify's authorization page in the browser, the code back on a
/// listener at the redirect's port, exchanged with PKCE. `show` gets the
/// page's address, to open it again; `keep_going` stops the wait. A "no"
/// on Spotify's page is `service::auth::DECLINED`. The token's answer.
fn through_browser(client_id: &str, redirect: &str, scopes: &[&str], show: &dyn Fn(&str), keep_going: &dyn Fn() -> bool) -> Result<serde_json::Value, String> {
    use crate::service::auth::{challenge, encode, random, wait_for_code};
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

/// Who authorized reading the library, and whether the account can play.
pub struct Account {
    pub name: String,
    pub premium: bool,
}

/// The library's authorization — the Web API's seven scopes — through the
/// browser, kept as `WebApi::new` keeps it. Blocking.
pub fn authorize_library(show: &dyn Fn(&str), keep_going: &dyn Fn() -> bool) -> Result<Account, String> {
    let answer = through_browser(CLIENT_ID, REDIRECT_URI, &SCOPES, show, keep_going)?;
    let access = answer["access_token"].as_str().ok_or("Spotify gave no token")?.to_string();
    if let Some(refresh) = answer["refresh_token"].as_str().filter(|r| !r.is_empty()) {
        std::fs::write(refresh_cache(), refresh).map_err(|e| format!("the authorization is not saved ({e})"))?;
    }
    remember_scopes();
    let me: serde_json::Value = ureq::get("https://api.spotify.com/v1/me")
        .set("Authorization", &format!("Bearer {access}"))
        .call()
        .map_err(|e| format!("Spotify did not say who you are ({e})"))?
        .into_json()
        .map_err(|e| e.to_string())?;
    let name = me["display_name"].as_str().filter(|n| !n.is_empty()).or_else(|| me["id"].as_str()).unwrap_or("you").to_string();
    Ok(Account { name, premium: me["product"].as_str() == Some("premium") })
}

/// Forget the authorization, so the next `WebApi::new` goes through the
/// browser — what the setup does when the scopes grew.
pub fn forget_authorization() {
    let _ = std::fs::remove_file(refresh_cache());
    let _ = std::fs::remove_file(scopes_cache());
}

/// Outcome of a title lookup. `Absent` is an answer from Spotify (worth
/// caching); `Failed` means the question never got asked (never cached).
pub enum Resolved {
    Track(String),
    Absent,
    Failed(String),
}

pub struct WebApi {
    token: String,
    expires_at: Instant,
    refresh_token: String,
    resolved: HashMap<String, Option<String>>,
    prefer_studio: bool,
}

/// Does this text (a track or album name) mark a live recording? Token-based
/// so "deliver" doesn't count as "live".
/// The cache key of a resolution. The artist's id is part of it when the
/// card has one: an address found by name alone, before the id was
/// looked at, is not reused for a card that is identified.
fn resolve_key(title: &str, artist: &str, artist_id: Option<&str>) -> String {
    match artist_id {
        Some(id) => format!("{artist}\u{1}{title}\u{1}{id}"),
        None => format!("{artist}\u{1}{title}"),
    }
}

/// The hit to play among a search's items: playable, by the artist whose
/// id we hold when any hit is, and studio rather than live when asked —
/// each preference falling back to the next when nothing satisfies it.
fn pick(body: &serde_json::Value, artist_id: Option<&str>, prefer_studio: bool) -> Option<String> {
    let items = body["tracks"]["items"].as_array()?;
    // a hit Spotify itself marks unplayable is not a hit
    let playable: Vec<&serde_json::Value> =
        items.iter().filter(|item| item["is_playable"].as_bool() != Some(false)).collect();
    let by_artist = |item: &&serde_json::Value| {
        item["artists"].as_array().is_some_and(|artists| {
            artists.iter().any(|a| a["id"].as_str() == artist_id)
        })
    };
    let candidates: Vec<&serde_json::Value> = match artist_id {
        Some(_) if playable.iter().any(by_artist) => playable.iter().copied().filter(by_artist).collect(),
        _ => playable,
    };
    let studio = candidates.iter().find(|item| {
        let name = item["name"].as_str().unwrap_or("");
        let album = item["album"]["name"].as_str().unwrap_or("");
        !is_live(name) && !is_live(album)
    });
    // the first studio hit if any, else the top candidate
    prefer_studio
        .then_some(studio)
        .flatten()
        .or_else(|| candidates.first())
        .and_then(|item| item["uri"].as_str().map(String::from))
}

pub fn is_live(text: &str) -> bool {
    let lower = text.to_lowercase();
    if lower.contains("en public") {
        return true;
    }
    lower
        .split(|c: char| !c.is_alphanumeric())
        .any(|word| matches!(word, "live" | "unplugged" | "concert" | "vivo"))
}

/// Is there a refresh token on disk? Asked by the home screen before
/// anything is opened, so it can say what is connected without connecting.
pub fn has_refresh() -> bool {
    std::fs::read_to_string(refresh_cache()).is_ok_and(|t| !t.trim().is_empty())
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

impl WebApi {
    /// Reuse the cached refresh token; fall back to the browser flow once.
    pub async fn new(prefer_studio: bool) -> Result<WebApi, Box<dyn std::error::Error>> {
        let client = OAuthClientBuilder::new(CLIENT_ID, REDIRECT_URI, SCOPES.to_vec())
            .open_in_browser()
            .build()?;

        let cached = std::fs::read_to_string(refresh_cache())
            .ok()
            .map(|text| text.trim().to_string())
            .filter(|text| !text.is_empty())
            // a token granted with fewer scopes than we need now: through
            // the browser again, once
            .filter(|_| !needs_reauthorization());

        // a refresh token that no longer works is not a fatal error: it
        // just means the authorization has to be asked for again
        let token = match &cached {
            Some(refresh) => match client.refresh_token_async(refresh).await {
                Ok(token) => token,
                // nothing is printed here: the TUI holds the screen and
                // shows the current step ("web api authorization…")
                Err(_) => client.get_access_token_async().await?,
            },
            None => client.get_access_token_async().await?,
        };

        let resolved = std::fs::read_to_string(resolve_cache())
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();

        let mut api = WebApi {
            token: token.access_token,
            expires_at: token.expires_at,
            // the refresh we came in with; a rotated one replaces it below.
            // Taking it from the response alone would wipe it whenever the
            // refresh answer carries none.
            refresh_token: cached.unwrap_or_default(),
            resolved,
            prefer_studio,
        };
        api.keep_refresh(token.refresh_token);
        remember_scopes();
        Ok(api)
    }

    /// A GET of the Web API as JSON, the token refreshed if needed —
    /// what the library harvest paginates with (`library.rs`).
    pub async fn get_json(&mut self, url: &str) -> Result<serde_json::Value, String> {
        self.refresh_if_needed().await.map_err(|e| format!("authorization: {e}"))?;
        self.get_with_backoff(url).await.ok_or_else(|| format!("no answer from {}", url.split('?').next().unwrap_or(url)))
    }

    /// Who is logged in: the user id, to tell one's own playlists apart.
    pub async fn me(&mut self) -> Result<String, String> {
        let me = self.get_json("https://api.spotify.com/v1/me").await?;
        me["id"].as_str().map(str::to_string).ok_or_else(|| "no user id".to_string())
    }

    async fn refresh_if_needed(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.expires_at > Instant::now() + std::time::Duration::from_secs(30) {
            return Ok(());
        }
        let client = OAuthClientBuilder::new(CLIENT_ID, REDIRECT_URI, SCOPES.to_vec()).build()?;
        let token = client.refresh_token_async(&self.refresh_token).await?;
        self.token = token.access_token;
        self.expires_at = token.expires_at;
        self.keep_refresh(token.refresh_token);
        Ok(())
    }

    /// Spotify's PKCE flow rotates refresh tokens: the one we just used may
    /// already be dead, so the new one has to replace it in memory *and* on
    /// disk. An empty field means the response carried none — keep the old.
    fn keep_refresh(&mut self, refresh: String) {
        if refresh.is_empty() || refresh == self.refresh_token {
            return;
        }
        self.refresh_token = refresh;
        if let Err(e) = std::fs::write(refresh_cache(), &self.refresh_token) {
            eprintln!("refresh token not saved ({e})");
        }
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

    /// Resolve "title" by "artist" to a spotify:track: uri (cached).
    /// `artist_id` is the card's Spotify id when it has one: the search
    /// still goes by name, but a hit by somebody else of that name is
    /// passed over — "Listen" by Boo was Snakes in the Boot's (Joel,
    /// 23/09/2026). Without an id, or when no hit carries it, the name
    /// alone decides, as before.
    pub async fn resolve(&mut self, title: &str, artist: &str, artist_id: Option<&str>) -> Resolved {
        let key = resolve_key(title, artist, artist_id);
        if let Some(hit) = self.resolved.get(&key) {
            return match hit {
                Some(uri) => Resolved::Track(uri.clone()),
                None => Resolved::Absent,
            };
        }
        if let Err(e) = self.refresh_if_needed().await {
            return Resolved::Failed(format!("Spotify token expired ({e})"));
        }

        // when preferring studio, fetch several and pick the first non-live —
        // unless the requested title itself asks for a live version
        let limit = if self.prefer_studio && !is_live(title) { 8 } else { 1 };
        let query = format!("track:{title} artist:{artist}");
        // `market=from_token` is not a detail: without it Spotify answers
        // with tracks that exist somewhere and play nowhere here, the
        // resolution succeeds, and librespot then skips one track after
        // another (Joel, 2026-09-22). With it, Spotify also relinks to the
        // copy that does play in this market.
        let url = format!(
            "https://api.spotify.com/v1/search?q={}&type=track&limit={limit}&market=from_token",
            encode(&query)
        );
        // no body = the call never went through; that is not an answer and
        // must not be remembered as one
        let Some(body) = self.get_with_backoff(&url).await else {
            return Resolved::Failed("the Spotify API did not answer".to_string());
        };
        let uri = pick(&body, artist_id, self.prefer_studio && !is_live(title));

        self.resolved.insert(key, uri.clone());
        if let Ok(text) = serde_json::to_string(&self.resolved) {
            let _ = std::fs::write(resolve_cache(), text);
        }
        match uri {
            Some(uri) => Resolved::Track(uri),
            None => Resolved::Absent,
        }
    }

    /// The Spotify id of an artist a card has none for, from its tops: each
    /// searched by title and name, the artists of the hits whose name is
    /// the card's counted, the most found wins. Without tops, the artist
    /// search, and only a name that matches exactly. `None`: nothing sure.
    pub async fn find_artist(&mut self, name: &str, tops: &[String]) -> Result<Option<String>, String> {
        if let Err(e) = self.refresh_if_needed().await {
            return Err(format!("Spotify token expired ({e})"));
        }
        let same = |other: &str| crate::generate::fold_text(other) == crate::generate::fold_text(name);
        let mut votes: Vec<(String, usize)> = Vec::new();
        for title in tops.iter().take(3) {
            let query = format!("track:{title} artist:{name}");
            let url = format!("https://api.spotify.com/v1/search?q={}&type=track&limit=5&market=from_token", encode(&query));
            let Some(body) = self.get_with_backoff(&url).await else { continue };
            for item in body["tracks"]["items"].as_array().map(Vec::as_slice).unwrap_or(&[]) {
                for artist in item["artists"].as_array().map(Vec::as_slice).unwrap_or(&[]) {
                    let (Some(id), Some(who)) = (artist["id"].as_str(), artist["name"].as_str()) else { continue };
                    if same(who) {
                        match votes.iter_mut().find(|(known, _)| known == id) {
                            Some((_, n)) => *n += 1,
                            None => votes.push((id.to_string(), 1)),
                        }
                    }
                }
            }
        }
        if let Some((id, _)) = votes.iter().max_by_key(|(_, n)| *n) {
            return Ok(Some(id.clone()));
        }
        let url = format!("https://api.spotify.com/v1/search?q={}&type=artist&limit=5", encode(name));
        let Some(body) = self.get_with_backoff(&url).await else {
            return Err("the Spotify API did not answer".to_string());
        };
        let exact: Vec<&str> = body["artists"]["items"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or(&[])
            .iter()
            .filter(|a| a["name"].as_str().is_some_and(same))
            .filter_map(|a| a["id"].as_str())
            .collect();
        // two artists of that name: not sure — the card stays without
        Ok(match exact.as_slice() {
            [one] => Some(one.to_string()),
            _ => None,
        })
    }

    /// Free-text track search (the `:search` modal): a few results, best
    /// match first. Album, year and length come along — a title Spotify
    /// holds five times (studio, Olympia, best-of…) is otherwise five
    /// identical rows (Joel, 09/09/2026).
    pub async fn search_tracks(
        &mut self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<SearchHit>, String> {
        // an unreachable Spotify is not an empty result — say which it is
        if let Err(e) = self.refresh_if_needed().await {
            return Err(format!("Spotify token expired ({e})"));
        }
        let url = format!(
            "https://api.spotify.com/v1/search?q={}&type=track&limit={}&market=from_token",
            encode(query),
            limit
        );
        let Some(body) = self.get_with_backoff(&url).await else {
            return Err("the Spotify API did not answer".to_string());
        };
        let Some(items) = body["tracks"]["items"].as_array() else {
            return Ok(Vec::new());
        };
        let hits = items
            .iter()
            .filter_map(|track| {
                Some(SearchHit {
                    title: track["name"].as_str()?.to_string(),
                    artist: track["artists"][0]["name"].as_str()?.to_string(),
                    artist_id: track["artists"][0]["id"].as_str().unwrap_or_default().to_string(),
                    uri: track["uri"].as_str()?.to_string(),
                    album: track["album"]["name"].as_str().unwrap_or_default().to_string(),
                    year: track["album"]["release_date"]
                        .as_str()
                        .and_then(|date| date.get(..4))
                        .unwrap_or_default()
                        .to_string(),
                    duration_ms: track["duration_ms"].as_u64().unwrap_or_default(),
                })
            })
            .collect();
        Ok(hits)
    }

    /// What plays an artist's discography (0027 §4, 0028 §5): **every**
    /// page of the artist's albums and singles, matched to the releases
    /// `discography/` lists, then the tracks of the matched albums in
    /// batches of twenty. Returns the tail and whether it is complete: a
    /// call that fails on the way keeps what came, and the next need
    /// matches again — the first page failing is the only error.
    ///
    /// An album of more than fifty tracks gives its first fifty: the
    /// albums endpoint pages them, and no release of the reference needs
    /// more.
    ///
    /// The lock is held for the token only, never across the calls: a
    /// match is several calls of ~20 s each on the shared client id, and
    /// the tracks to play must not queue behind it (Joel, 2026-10-20 — `ad`
    /// on Radiohead waited minutes).
    pub async fn discography(
        web: &std::sync::Arc<tokio::sync::Mutex<WebApi>>,
        spotify_id: &str,
        releases: &[crate::releases::Release],
    ) -> Result<(Vec<crate::discography::TailTrack>, bool), String> {
        let token = || async {
            let mut api = web.lock().await;
            match api.refresh_if_needed().await {
                Ok(()) => Ok(api.token.clone()),
                Err(e) => Err(format!("Spotify token expired ({e})")),
            }
        };
        let mut albums = Vec::new();
        let mut complete = true;
        let mut next = Some(format!(
            "https://api.spotify.com/v1/artists/{spotify_id}/albums\
             ?include_groups=album,single&limit=50&market=from_token"
        ));
        while let Some(url) = next.take() {
            let Some(body) = get_with_token(token().await?, &url).await else {
                if albums.is_empty() {
                    return Err("the Spotify API did not answer".to_string());
                }
                complete = false;
                break;
            };
            for item in body["items"].as_array().map(Vec::as_slice).unwrap_or(&[]) {
                let (Some(id), Some(name)) = (item["id"].as_str(), item["name"].as_str()) else { continue };
                albums.push(crate::discography::SpotifyAlbum {
                    id: id.to_string(),
                    name: name.to_string(),
                    date: item["release_date"].as_str().unwrap_or("").to_string(),
                    single: item["album_type"].as_str() != Some("album"),
                });
            }
            next = body["next"].as_str().map(String::from);
        }

        let matched = crate::discography::match_albums(releases, &albums);
        let mut tracks = Vec::new();
        for chunk in matched.chunks(20) {
            let ids: Vec<&str> = chunk.iter().map(|(_, id)| id.as_str()).collect();
            let url = format!("https://api.spotify.com/v1/albums?ids={}&market=from_token", ids.join(","));
            let Some(body) = get_with_token(token().await?, &url).await else {
                complete = false;
                break;
            };
            // an id MusicBrainz links but Spotify no longer knows comes
            // back null: that release does not play
            for album in body["albums"].as_array().map(Vec::as_slice).unwrap_or(&[]) {
                let Some(id) = album["id"].as_str() else { continue };
                if let Some((index, _)) = chunk.iter().find(|(_, wanted)| wanted == id) {
                    tracks.extend(crate::discography::tail_of(&releases[*index], album));
                }
            }
        }
        Ok((tracks, complete))
    }

    /// The album and cover of tracks by their address, fifty to a call:
    /// what a row shows when the artist's discography is not harvested,
    /// or holds another copy of the track. Spotify answers in the order
    /// asked, a null for an address it no longer knows — left out. The
    /// lock is held for the token only, as for `discography`.
    pub async fn art(
        web: &std::sync::Arc<tokio::sync::Mutex<WebApi>>,
        uris: &[String],
    ) -> Result<Vec<(String, Art)>, String> {
        let mut found = Vec::new();
        for chunk in uris.chunks(50) {
            let token = {
                let mut api = web.lock().await;
                api.refresh_if_needed().await.map_err(|e| format!("Spotify token expired ({e})"))?;
                api.token.clone()
            };
            let ids: Vec<&str> = chunk.iter().filter_map(|uri| uri.strip_prefix("spotify:track:")).collect();
            if ids.is_empty() {
                continue;
            }
            let url = format!("https://api.spotify.com/v1/tracks?ids={}&market=from_token", ids.join(","));
            let Some(body) = get_with_token(token, &url).await else {
                return Err("the Spotify API did not answer".to_string());
            };
            let tracks = body["tracks"].as_array().map(Vec::as_slice).unwrap_or(&[]);
            for (id, track) in ids.iter().zip(tracks) {
                let Some(album) = track["album"]["name"].as_str() else { continue };
                let art = Art { album: album.to_string(), cover: crate::discography::cover_of(&track["album"]) };
                found.push((format!("spotify:track:{id}"), art));
            }
        }
        Ok(found)
    }

    /// GET honoring Retry-After on 429 (spotify.md: throttle is account/IP).
    async fn get_with_backoff(&self, url: &str) -> Option<serde_json::Value> {
        get_with_token(self.token.clone(), url).await
    }
}

/// The GET itself, with a token in hand — what a long match runs without
/// holding the lock.
async fn get_with_token(token: String, url: &str) -> Option<serde_json::Value> {
    let url = url.to_string();
    // ureq is blocking; keep it off the async reactor
    tokio::task::spawn_blocking(move || {
        for attempt in 1..=4 {
            match ureq::get(&url)
                .set("Authorization", &format!("Bearer {token}"))
                .call()
            {
                Ok(response) => return response.into_json::<serde_json::Value>().ok(),
                Err(ureq::Error::Status(429, response)) if attempt < 4 => {
                    let wait: u64 = response
                        .header("retry-after")
                        .and_then(|h| h.parse().ok())
                        .unwrap_or(5)
                        .min(60);
                    std::thread::sleep(std::time::Duration::from_secs(wait + 1));
                }
                Err(_) => return None,
            }
        }
        None
    })
    .await
    .ok()
    .flatten()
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

    fn hit(uri: &str, artist_id: &str, name: &str) -> serde_json::Value {
        serde_json::json!({
            "uri": uri, "name": name, "is_playable": true,
            "album": {"name": "Listen"},
            "artists": [{"id": artist_id, "name": "Boo"}],
        })
    }

    /// "Listen" by Boo: the first hit is Snakes in the Boot's. With the
    /// card's id the Czech group's own comes out; without one, the name
    /// alone decides as it always did.
    #[test]
    fn the_hit_by_the_right_artist_wins_over_the_first_one() {
        let body = serde_json::json!({"tracks": {"items": [
            hit("spotify:track:snakes", "4jPmr5uYghKDcekBZNftkh", "Listen"),
            hit("spotify:track:boo-live", "75aF8TBGAxDZlcFPDEhIIK", "Listen (Live)"),
            hit("spotify:track:boo", "75aF8TBGAxDZlcFPDEhIIK", "Listen"),
        ]}});
        assert_eq!(pick(&body, Some("75aF8TBGAxDZlcFPDEhIIK"), true).as_deref(), Some("spotify:track:boo"));
        assert_eq!(pick(&body, Some("75aF8TBGAxDZlcFPDEhIIK"), false).as_deref(), Some("spotify:track:boo-live"));
        assert_eq!(pick(&body, None, true).as_deref(), Some("spotify:track:snakes"));
    }

    /// An id nobody carries — a card whose id is stale — does not empty
    /// the answer: the name alone decides.
    #[test]
    fn an_id_no_hit_carries_falls_back_to_the_name() {
        let body = serde_json::json!({"tracks": {"items": [
            hit("spotify:track:snakes", "4jPmr5uYghKDcekBZNftkh", "Listen"),
        ]}});
        assert_eq!(pick(&body, Some("nobody"), true).as_deref(), Some("spotify:track:snakes"));
    }

    #[test]
    fn the_cache_key_tells_an_identified_card_apart() {
        assert_ne!(resolve_key("Listen", "Boo", None), resolve_key("Listen", "Boo", Some("75aF8TBGAxDZlcFPDEhIIK")));
        assert_eq!(resolve_key("Listen", "Boo", None), "Boo\u{1}Listen");
    }
}

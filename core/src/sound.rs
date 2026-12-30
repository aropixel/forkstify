//! The sound: forkstify embeds the librespot player and is itself the
//! Connect device (validated by spike-play). The branch engine never
//! touches this module — it produces tracks, this plays them.

use futures_util::StreamExt;
use librespot_core::cache::Cache;
use librespot_core::{Session, SessionConfig};
use librespot_discovery::{DeviceType, Discovery};
use librespot_playback::audio_backend;
use librespot_playback::config::{AudioFormat, PlayerConfig};
use librespot_playback::mixer::NoOpVolume;
use librespot_playback::player::{Player, PlayerEvent, PlayerEventChannel};
use std::sync::Arc;

/// librespot's cache: the credentials the phone handed over. Taken over
/// from `target/spike-cache` once, like the other state files. The
/// reader opens its own session with them (`spotify::Reader`, 0048).
pub(crate) fn credentials_dir() -> std::path::PathBuf {
    let dir = crate::config::state_dir().join("librespot");
    let _ = std::fs::create_dir_all(&dir);
    let file = dir.join("credentials.json");
    if !file.exists() {
        if let Ok(bytes) = std::fs::read("target/spike-cache/credentials.json") {
            let _ = std::fs::write(&file, bytes);
        }
    }
    dir
}

/// The name that shows up in the phone's device list. It is the product's
/// name in the outside world, so it says the distribution, not the spike it
/// came from.
/// Named after the profile (0034): the phone says whose credentials it
/// hands over.
pub fn device_name() -> String {
    format!("forkstify · {}", crate::profile::active())
}

/// The discovery's HTTP endpoint, the one the phone connects to once it
/// has found the device. librespot picks a random port by default, which
/// no firewall rule can let through — Omarchy's ufw denies incoming
/// connections, and the phone's were dropped (found with the desktop
/// spike, 2026-11-29). A fixed port can be allowed once.
pub const DISCOVERY_PORT: u16 = 57500;

/// The address this machine reaches the network with — the one the phone
/// can reach back. Connecting a UDP socket sends nothing; it only makes the
/// system pick the outgoing interface. Without it, libmdns announces every
/// interface's address on every interface, a Docker bridge's included,
/// and the phone tries one it cannot reach (2026-11-29).
fn lan_ip() -> Option<std::net::IpAddr> {
    let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    Some(socket.local_addr().ok()?.ip())
}

/// Are there credentials on disk? Asked before anything is opened, so the
/// home screen can say what is connected without connecting.
pub fn has_credentials() -> bool {
    Cache::new(Some(credentials_dir()), None, None, None)
        .ok()
        .and_then(|cache| cache.credentials())
        .is_some()
}

/// Advertise on the local network and wait for the phone to hand over
/// credentials. This used to live in the `spike-connect` binary; it belongs
/// in the application, because "connecting the phone" is part of the
/// product, not a setup step run once by hand.
pub async fn discover() -> Result<String, Box<dyn std::error::Error>> {
    discover_watched(|_| {}).await
}

/// The same, telling whether the phone reaches this computer as it goes
/// (0083): seen asking, turned away, or connected.
pub async fn discover_watched(tell: impl FnMut(crate::reach::Reach)) -> Result<String, Box<dyn std::error::Error>> {
    let config = SessionConfig::default();
    let cache = Cache::new(Some(credentials_dir()), None, None, None)?;
    let mut builder = Discovery::builder(config.device_id.clone(), config.client_id.clone())
        .name(device_name())
        .device_type(DeviceType::Computer)
        .port(DISCOVERY_PORT);
    let lan = lan_ip();
    if let Some(ip) = lan {
        builder = builder.zeroconf_ip(vec![ip]);
    }
    let mut discovery = builder.launch()?;

    let credentials = tokio::select! {
        found = discovery.next() => found.ok_or("discovery stopped without credentials")?,
        () = crate::reach::watch(DISCOVERY_PORT, lan, tell) => return Err("the watch stopped".into()),
    };
    discovery.shutdown().await;

    // opening the session is what writes the credentials to the cache
    let session = Session::new(config, Some(cache));
    session.connect(credentials, true).await?;
    Ok(session.username())
}

/// Sign the sound in with a token from the browser — the way that needs
/// no phone. Opening the session is what keeps credentials for next time.
pub async fn connect_with_token(token: &str) -> Result<String, Box<dyn std::error::Error>> {
    let cache = Cache::new(Some(credentials_dir()), None, None, None)?;
    let session = Session::new(SessionConfig::default(), Some(cache));
    session.connect(librespot_core::authentication::Credentials::with_access_token(token), true).await?;
    Ok(session.username())
}

/// A session on the cached credentials, and a player on that session.
/// A lost session is opened again by building a whole fresh `Sound` and
/// putting it in the old one's place (`listen::watch_sound`): the player
/// belongs to its session, and the two go together.
async fn open() -> Result<(Session, Arc<Player>), Box<dyn std::error::Error>> {
    let cache = Cache::new(Some(credentials_dir()), None, None, None)?;
    let credentials = cache
        .credentials()
        .ok_or("no librespot credentials — the home screen asks the phone for them")?;

    let session = Session::new(SessionConfig::default(), Some(cache));
    session.connect(credentials, true).await?;

    let backend = audio_backend::find(None).ok_or("no audio backend")?;
    let player = Player::new(
        PlayerConfig::default(),
        session.clone(),
        Box::new(NoOpVolume),
        move || backend(None, AudioFormat::default()),
    );
    Ok((session, player))
}

pub struct Sound {
    player: Arc<Player>,
    /// Kept to be asked whether it still holds. The credentials file on
    /// disk says nothing about that, and it is the file the home used to
    /// read (Joel, 2026-09-25: nothing played all morning, and the
    /// indicator stayed green).
    session: Session,
}

impl Sound {
    /// Reuse the credentials cached by the discovery step; the phone tap
    /// only ever happens once per machine.
    pub async fn connect() -> Result<Sound, Box<dyn std::error::Error>> {
        let (session, player) = open().await?;
        Ok(Sound { player, session })
    }

    /// Is the Spotify session still usable? librespot invalidates it when
    /// the connection drops or another device takes it over. Nothing else
    /// tells us: a track it cannot play simply ends.
    pub fn alive(&self) -> bool {
        !self.session.is_invalid()
    }

    pub fn play(&self, uri: librespot_core::SpotifyUri) {
        self.player.load(uri, true, 0);
    }

    pub fn pause(&self) {
        self.player.pause();
    }

    pub fn resume(&self) {
        self.player.play();
    }

    pub fn stop(&self) {
        self.player.stop();
    }

    /// Back to the start of the track — librespot then says `Seeked`, and
    /// the progress follows.
    pub fn restart(&self) {
        self.player.seek(0);
    }

    /// To that point of the track — librespot says `Seeked` in turn.
    pub fn seek(&self, position_ms: u32) {
        self.player.seek(position_ms);
    }

    pub fn events(&self) -> PlayerEventChannel {
        self.player.get_player_event_channel()
    }
}

/// If this event ends a track (finished, stopped, or unplayable), the play
/// request id it belongs to — so the caller can ignore events left over
/// from a track it already moved past.
pub fn track_over(event: &PlayerEvent) -> Option<u64> {
    match event {
        PlayerEvent::EndOfTrack { play_request_id, .. }
        | PlayerEvent::Stopped { play_request_id, .. }
        | PlayerEvent::Unavailable { play_request_id, .. } => Some(*play_request_id),
        _ => None,
    }
}

/// Did librespot refuse the track outright? `Stopped` can be our own doing
/// — we stop the player to move on — but this one never is.
pub fn track_unavailable(event: &PlayerEvent) -> bool {
    matches!(event, PlayerEvent::Unavailable { .. })
}

/// Did this event end a track by *playing it through*? A skip or a failure
/// also ends it, but they are not a listen and must not count as one (0014).
pub fn track_finished(event: &PlayerEvent) -> bool {
    matches!(event, PlayerEvent::EndOfTrack { .. })
}

/// The id of a newly started play request (emitted at the top of load).
pub fn request_started(event: &PlayerEvent) -> Option<u64> {
    match event {
        PlayerEvent::PlayRequestIdChanged { play_request_id } => Some(*play_request_id),
        _ => None,
    }
}

/// Which play request is the current track's. librespot announces each load
/// with one `PlayRequestIdChanged`, but its events are read later than the
/// commands are sent: between the two, the last id known is the track
/// before's, and its end must not pass for the new one's.
#[derive(Default)]
pub struct Requests {
    current: Option<u64>,
    /// Loads sent whose id has not come back yet.
    awaited: u32,
    /// The last load sent is still wanted.
    wanted: bool,
}

impl Requests {
    /// A load was sent.
    pub fn asked(&mut self) {
        self.current = None;
        self.awaited += 1;
        self.wanted = true;
    }

    /// Nothing sent so far is of interest any more.
    pub fn dropped(&mut self) {
        self.current = None;
        self.wanted = false;
    }

    /// librespot started a request: the current one only if it answers the
    /// last load sent.
    pub fn started(&mut self, id: u64) {
        self.awaited = self.awaited.saturating_sub(1);
        self.current = (self.awaited == 0 && self.wanted).then_some(id);
    }

    pub fn current(&self) -> Option<u64> {
        self.current
    }
}

#[cfg(test)]
mod tests {
    use super::Requests;

    #[test]
    fn the_track_before_does_not_end_the_new_one() {
        let mut requests = Requests::default();
        requests.asked();
        requests.started(0);
        assert_eq!(requests.current(), Some(0));
        // a journey starts over it: stop, then load; `Stopped { 0 }` is
        // read before the new id
        requests.dropped();
        requests.asked();
        assert_eq!(requests.current(), None);
        requests.started(1);
        assert_eq!(requests.current(), Some(1));
    }

    #[test]
    fn only_the_last_load_counts() {
        let mut requests = Requests::default();
        requests.asked();
        requests.asked();
        requests.started(0);
        assert_eq!(requests.current(), None);
        requests.started(1);
        assert_eq!(requests.current(), Some(1));
    }

    #[test]
    fn a_load_dropped_before_it_starts_stays_dropped() {
        let mut requests = Requests::default();
        requests.asked();
        requests.dropped();
        requests.started(0);
        assert_eq!(requests.current(), None);
    }
}

//! Desktop spike — step 1 of the sequence in
//! `docs/design/desktop-app-and-website.md`: does the sound brick of
//! forkstify (librespot, its player and its Spotify Connect discovery) run
//! inside a Tauri window on Linux, macOS and Windows?
//!
//! What it exercises, on each system:
//! 1. the build itself (Tauri 2 + librespot 0.8, rodio backend);
//! 2. zeroconf discovery: the app shows up in the phone's device list, the
//!    phone hands over credentials (the firewall question on Windows);
//! 3. a session from the cached credentials, and a player on it;
//! 4. sound out of the system's audio (CoreAudio, WASAPI, ALSA);
//! 5. the bridge: commands from the page, player events back to it.
//!
//! librespot runs on a thread of its own, with its own tokio runtime:
//! nothing of it has to be `Send` across Tauri's commands. The page talks
//! to it through a channel.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use futures_util::StreamExt;
use librespot_core::cache::Cache;
use librespot_core::{Session, SessionConfig, SpotifyUri};
use librespot_discovery::{DeviceType, Discovery};
use librespot_playback::audio_backend;
use librespot_playback::config::{AudioFormat, PlayerConfig};
use librespot_playback::mixer::NoOpVolume;
use librespot_playback::player::{Player, PlayerEvent};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager, State};
use tokio::sync::mpsc;

const DEVICE_NAME: &str = "forkstify spike";
/// A fixed port for the discovery's HTTP endpoint, the one the phone
/// connects to after finding the device. librespot picks a random one by
/// default, which no firewall rule can let through: on Omarchy, ufw denies
/// incoming connections and the phone's were dropped (2026-11-29).
const DISCOVERY_PORT: u16 = 57500;

enum Command {
    ConnectPhone,
    Open,
    Play(String),
    Pause,
    Resume,
}

struct Audio {
    commands: mpsc::UnboundedSender<Command>,
    cache: PathBuf,
}

#[derive(Serialize)]
struct Info {
    os: &'static str,
    arch: &'static str,
    credentials: bool,
    cache: String,
}

fn log(app: &AppHandle, line: impl Into<String>) {
    let _ = app.emit("log", line.into());
}

fn has_credentials(cache: &Path) -> bool {
    Cache::new(Some(cache), None, None, None)
        .ok()
        .and_then(|c| c.credentials())
        .is_some()
}

#[tauri::command]
fn info(audio: State<Audio>) -> Info {
    Info {
        os: std::env::consts::OS,
        arch: std::env::consts::ARCH,
        credentials: has_credentials(&audio.cache),
        cache: audio.cache.display().to_string(),
    }
}

fn send(audio: &State<Audio>, command: Command) -> Result<(), String> {
    audio.commands.send(command).map_err(|_| "the audio thread is gone".to_string())
}

#[tauri::command]
fn connect_phone(audio: State<Audio>) -> Result<(), String> {
    send(&audio, Command::ConnectPhone)
}

#[tauri::command]
fn open_session(audio: State<Audio>) -> Result<(), String> {
    send(&audio, Command::Open)
}

#[tauri::command]
fn play(audio: State<Audio>, uri: String) -> Result<(), String> {
    send(&audio, Command::Play(uri))
}

#[tauri::command]
fn pause(audio: State<Audio>) -> Result<(), String> {
    send(&audio, Command::Pause)
}

#[tauri::command]
fn resume(audio: State<Audio>) -> Result<(), String> {
    send(&audio, Command::Resume)
}

/// The address this machine reaches the network with: the one the phone
/// can reach back. Connecting a UDP socket sends nothing; it only makes
/// the system pick the outgoing interface. Without it, libmdns announces
/// every interface's address on every interface — a Docker bridge's
/// 172.18.0.1 included, which the phone tries and fails to reach, and the
/// device never shows (2026-11-29).
fn lan_ip() -> Option<std::net::IpAddr> {
    let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    Some(socket.local_addr().ok()?.ip())
}

/// Advertise on the local network until the phone hands over credentials;
/// opening a session with them writes them to the cache.
async fn discover(app: &AppHandle, cache: &Path) -> Result<String, Box<dyn std::error::Error>> {
    let config = SessionConfig::default();
    let mut builder = Discovery::builder(config.device_id.clone(), config.client_id.clone())
        .name(DEVICE_NAME)
        .device_type(DeviceType::Computer)
        .port(DISCOVERY_PORT);
    match lan_ip() {
        Some(ip) => {
            log(app, format!("announcing on {ip}, port {DISCOVERY_PORT} (tcp): a firewall must let it in"));
            builder = builder.zeroconf_ip(vec![ip]);
        }
        None => log(app, "no network address found: announcing on every interface"),
    }
    let mut discovery = builder.launch()?;
    let credentials = discovery.next().await.ok_or("discovery stopped without credentials")?;
    discovery.shutdown().await;
    let session = Session::new(config, Some(Cache::new(Some(cache), None, None, None)?));
    session.connect(credentials, true).await?;
    Ok(session.username())
}

async fn open(cache: &Path) -> Result<(Session, Arc<Player>), Box<dyn std::error::Error>> {
    let cache = Cache::new(Some(cache), None, None, None)?;
    let credentials = cache.credentials().ok_or("no credentials yet: connect from the phone first")?;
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

fn describe(event: &PlayerEvent) -> Option<String> {
    Some(match event {
        PlayerEvent::TrackChanged { audio_item } => {
            format!("track: {} ({} s)", audio_item.name, audio_item.duration_ms / 1000)
        }
        PlayerEvent::Playing { position_ms, .. } => format!("▶ playing at {} s", position_ms / 1000),
        PlayerEvent::Paused { position_ms, .. } => format!("⏸ paused at {} s", position_ms / 1000),
        PlayerEvent::Loading { .. } => "loading…".to_string(),
        PlayerEvent::EndOfTrack { .. } => "end of track".to_string(),
        PlayerEvent::Stopped { .. } => "stopped".to_string(),
        PlayerEvent::Unavailable { .. } => "✗ track unavailable".to_string(),
        _ => return None,
    })
}

fn audio_thread(app: AppHandle, mut commands: mpsc::UnboundedReceiver<Command>, cache: PathBuf) {
    let runtime = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
        Ok(runtime) => runtime,
        Err(e) => return log(&app, format!("✗ no tokio runtime: {e}")),
    };
    runtime.block_on(async move {
        let mut player: Option<Arc<Player>> = None;
        let mut _session: Option<Session> = None;
        while let Some(command) = commands.recv().await {
            match command {
                Command::ConnectPhone => {
                    log(&app, format!("advertising as \"{DEVICE_NAME}\": open Spotify on the phone, same network, and pick it in the device list…"));
                    match discover(&app, &cache).await {
                        Ok(user) => log(&app, format!("✓ credentials received for {user}")),
                        Err(e) => log(&app, format!("✗ discovery: {e}")),
                    }
                }
                Command::Open => match open(&cache).await {
                    Ok((session, opened)) => {
                        log(&app, format!("✓ session open for {}", session.username()));
                        let mut events = opened.get_player_event_channel();
                        let forward = app.clone();
                        tokio::spawn(async move {
                            while let Some(event) = events.recv().await {
                                if let Some(line) = describe(&event) {
                                    log(&forward, line);
                                }
                            }
                        });
                        player = Some(opened);
                        _session = Some(session);
                    }
                    Err(e) => log(&app, format!("✗ session: {e}")),
                },
                Command::Play(uri) => match (&player, SpotifyUri::from_uri(uri.trim())) {
                    (None, _) => log(&app, "open a session first"),
                    (_, Err(e)) => log(&app, format!("✗ not a Spotify uri: {e}")),
                    (Some(player), Ok(track)) => player.load(track, true, 0),
                },
                Command::Pause => {
                    if let Some(player) = &player {
                        player.pause();
                    }
                }
                Command::Resume => {
                    if let Some(player) = &player {
                        player.play();
                    }
                }
            }
        }
    });
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let cache = app.path().app_data_dir()?.join("librespot");
            std::fs::create_dir_all(&cache)?;
            let (commands, receiver) = mpsc::unbounded_channel();
            let handle = app.handle().clone();
            let thread_cache = cache.clone();
            std::thread::spawn(move || audio_thread(handle, receiver, thread_cache));
            app.manage(Audio { commands, cache });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![info, connect_phone, open_session, play, pause, resume])
        .run(tauri::generate_context!())
        .expect("the spike window did not start");
}

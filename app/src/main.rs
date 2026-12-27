//! forkstify's desktop app (0035): the core's frontier in a Tauri window.
//!
//! One thread owns the session, with its own runtime — librespot's tasks
//! and the session's jobs run on a `LocalSet` there, as in the terminal.
//! The page sends a `Command` (`send`); the thread answers with `Applied`,
//! and publishes the whole `State` and each `Notice` as Tauri events at
//! every change (0032, 0033). Nothing of the session is reached otherwise.
//!
//! The learned syncs itself as in the terminal (0017): pulled before the
//! catalog is read, committed every ten minutes if it moved and pushed in
//! the background, committed and pushed when the window closes. The
//! journey is kept at every change, for "resume".
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use forkstify_core::catalog::Catalog;
use forkstify_core::config;
use forkstify_core::discography::Tail;
use forkstify_core::engine::Comfort;
use forkstify_core::frontier::{Applied, Command};
use forkstify_core::learned::Learned;
use forkstify_core::profile;
use forkstify_core::screens::{Question, Reply};
use forkstify_core::journey::Seed;
use forkstify_core::session::{After, Answer, Job, Session};
use forkstify_core::sound::Sound;
use forkstify_core::spotify::Reader;
use forkstify_core::store;
use forkstify_core::notice::Notice;
use std::path::PathBuf;
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::{mpsc, oneshot};

/// What the page asks of the session: to do something, or to know.
enum Request {
    Command(Command, oneshot::Sender<Applied>),
    Question(Question, oneshot::Sender<Reply>),
    /// The window is closing: keep the journey, stop the sound, sync;
    /// answered once done, then the app exits.
    Close(oneshot::Sender<()>),
    /// "sync now", from the profile page (0058): what the closing does,
    /// the session going on.
    Sync,
}

/// Spotify's answer to a search, as the page reads it.
#[derive(Clone, serde::Serialize)]
struct Searched {
    query: String,
    found: Option<Vec<forkstify_core::search::Found>>,
    why: Option<String>,
}

/// An album as Spotify has it, outside the discography (`tA`): the track
/// it was asked from, and its tracks; `carded` when its artist has a
/// card — then a journey can start from it.
#[derive(Clone, serde::Serialize)]
struct SpotifyAlbum {
    slug: String,
    carded: bool,
    artist: String,
    title: String,
    uri: String,
    tracks: Vec<forkstify_core::discography::TailTrack>,
}

/// Open a page in the default browser: the system's own opener, as the
/// terminal does — no plugin for one call.
fn open_in_browser(url: &str) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    let mut opener = std::process::Command::new("xdg-open");
    #[cfg(target_os = "macos")]
    let mut opener = std::process::Command::new("open");
    #[cfg(target_os = "windows")]
    let mut opener = {
        let mut c = std::process::Command::new("cmd");
        c.args(["/C", "start", ""]);
        c
    };
    opener
        .arg(url)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("no browser ({e})"))
}

/// Search the web for this, in the default browser (`tg`, `ag`).
#[tauri::command]
fn search_web(query: String) -> Result<(), String> {
    let mut url = String::from("https://www.google.com/search?q=");
    url.push_str(&forkstify_core::spotify::encode(&query));
    open_in_browser(&url)
}

/// An artist's page on MusicBrainz or Spotify — those two only: the page
/// never opens just any address.
#[tauri::command]
fn open_artist(service: String, id: String) -> Result<(), String> {
    let url = match service.as_str() {
        "musicbrainz" if forkstify_core::generate::is_mbid(&id) => format!("https://musicbrainz.org/artist/{id}"),
        "spotify" if forkstify_core::generate::is_spotify_id(&id) => format!("https://open.spotify.com/artist/{id}"),
        // an artist to identify by hand (0097): MusicBrainz's search on its name
        "musicbrainz-search" if !id.trim().is_empty() => {
            format!("https://musicbrainz.org/search?type=artist&query={}", forkstify_core::spotify::encode(id.trim()))
        }
        _ => return Err(format!("not an artist of {service}: {id}")),
    };
    open_in_browser(&url)
}

/// A card made: its slug, and the screen to go to — `listening` when its
/// journey started, `artist` to open it, none to only refresh.
#[derive(Clone, serde::Serialize)]
struct CardReady {
    slug: String,
    go: Option<&'static str>,
}

/// What the page holds of the session: a way to reach it.
struct Bridge {
    requests: mpsc::UnboundedSender<Request>,
}

/// The session waits behind the assistant while the profile has no
/// catalog; `setup_done` lets it open.
struct Gate {
    open: std::sync::Mutex<Option<oneshot::Sender<()>>>,
}

/// Where the assistant stands (0045, slice 2).
#[tauri::command]
fn setup_state() -> forkstify_core::setup::SetupState {
    forkstify_core::setup::state()
}

/// "check access" on a repository.
#[tauri::command]
async fn setup_check(url: String, token: Option<String>) -> Result<forkstify_core::setup::Access, String> {
    tauri::async_runtime::spawn_blocking(move || forkstify_core::setup::check(&url, token.as_deref()))
        .await
        .map_err(|e| e.to_string())?
}

/// The hub's sign-in page the assistant opened last: "open the page
/// again" opens that one and no other address.
static SIGN_IN_PAGE: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

#[tauri::command]
fn setup_reopen() -> Result<(), String> {
    let page = SIGN_IN_PAGE.lock().map_err(|e| e.to_string())?.clone();
    open_in_browser(&page.ok_or("no sign-in page open")?)
}

/// A step's progress, told as `setup-progress`; a page opened in the
/// browser is remembered for "open the page again".
fn progress(app: &AppHandle) -> impl Fn(forkstify_core::setup::SetupProgress) + '_ {
    move |progress| {
        if let forkstify_core::setup::SetupProgress::Browser { url } = &progress {
            if let Ok(mut page) = SIGN_IN_PAGE.lock() {
                *page = Some(url.clone());
            }
        }
        let _ = app.emit("setup-progress", progress);
    }
}

/// The catalog step, done: a clone or a sign-in.
#[tauri::command]
async fn setup_catalog(app: AppHandle, choice: forkstify_core::setup::CatalogChoice) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || forkstify_core::setup::catalog(&choice, progress(&app)))
        .await
        .map_err(|e| e.to_string())?
}

/// The sound, the phone's way: waits until the phone picks this computer,
/// or another attempt begins (`stopped`).
#[tauri::command]
async fn setup_sound_phone(app: AppHandle) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || forkstify_core::setup::sound_phone(progress(&app))).await.map_err(|e| e.to_string())?
}

/// The sound, the browser's way.
#[tauri::command]
async fn setup_sound_browser(app: AppHandle) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || forkstify_core::setup::sound_browser(progress(&app)))
        .await
        .map_err(|e| e.to_string())?
}

/// Step 5: the library imported; `stopped` when cancelled.
#[tauri::command]
async fn setup_import(app: AppHandle) -> Result<forkstify_core::setup::Imported, String> {
    tauri::async_runtime::spawn_blocking(move || forkstify_core::setup::import_library(progress(&app)))
        .await
        .map_err(|e| e.to_string())?
}

/// Step 6: the playlists to tick.
#[tauri::command]
async fn setup_playlists() -> Result<Vec<forkstify_core::setup::PlaylistChoice>, String> {
    tauri::async_runtime::spawn_blocking(forkstify_core::setup::playlists).await.map_err(|e| e.to_string())?
}

/// Step 6, done: the ticked ones counted.
#[tauri::command]
async fn setup_count_playlists(app: AppHandle, chosen: Vec<forkstify_core::setup::PlaylistChoice>) -> Result<usize, String> {
    tauri::async_runtime::spawn_blocking(move || forkstify_core::setup::count_playlists(chosen, progress(&app)))
        .await
        .map_err(|e| e.to_string())?
}

/// Step 7: the comfort zone.
#[tauri::command]
fn setup_comfort(value: u8) {
    forkstify_core::setup::set_comfort(value);
}

/// The artists to identify by hand, and those set aside (0097).
#[tauri::command]
async fn setup_to_identify() -> Result<Vec<forkstify_core::backlog::ToIdentify>, String> {
    tauri::async_runtime::spawn_blocking(forkstify_core::setup::to_identify).await.map_err(|e| e.to_string())
}

/// Name one, or set one aside, while no session is open (0097, 2–3).
#[tauri::command]
async fn setup_identify(name: String, musicbrainz: String, spotify: Option<String>) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || forkstify_core::setup::identify(&name, &musicbrainz, spotify.as_deref()))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn setup_set_aside(name: String, aside: bool) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || forkstify_core::setup::set_aside(&name, aside))
        .await
        .map_err(|e| e.to_string())?
}

/// Step 8: what it would cover.
#[tauri::command]
async fn setup_coverage() -> Result<forkstify_core::setup::CoverageView, String> {
    tauri::async_runtime::spawn_blocking(forkstify_core::setup::coverage).await.map_err(|e| e.to_string())?
}

/// Step 8: the cards made, one after the other; `setup_cancel` stops after
/// the one being made.
#[tauri::command]
async fn setup_cover(app: AppHandle) -> Result<forkstify_core::setup::Covered, String> {
    tauri::async_runtime::spawn_blocking(move || forkstify_core::setup::cover(progress(&app)))
        .await
        .map_err(|e| e.to_string())?
}

/// Stop what waits or works — the phone, the browser, a harvest, the cards.
#[tauri::command]
fn setup_cancel() {
    forkstify_core::setup::cancel();
}

/// The assistant is over: the session opens.
#[tauri::command]
fn setup_done(gate: tauri::State<'_, Gate>) -> Result<(), String> {
    if forkstify_core::setup::needed() {
        return Err("the catalog or the sound is not ready yet".to_string());
    }
    if let Some(open) = gate.open.lock().map_err(|e| e.to_string())?.take() {
        let _ = open.send(());
    }
    Ok(())
}

/// One command to the session, and what it did.
#[tauri::command]
async fn send(bridge: tauri::State<'_, Bridge>, command: Command) -> Result<Applied, String> {
    let (reply, answer) = oneshot::channel();
    bridge.requests.send(Request::Command(command, reply)).map_err(|_| "the session is gone".to_string())?;
    answer.await.map_err(|_| "the session did not answer".to_string())
}

/// One question to the session, and its reply (0033 §3).
#[tauri::command]
async fn ask(bridge: tauri::State<'_, Bridge>, question: Question) -> Result<Reply, String> {
    let (reply, answer) = oneshot::channel();
    bridge.requests.send(Request::Question(question, reply)).map_err(|_| "the session is gone".to_string())?;
    answer.await.map_err(|_| "the session did not answer".to_string())
}

/// The profile listening (0034).
#[tauri::command]
fn profile_name() -> String {
    profile::active()
}

/// The app's language for this profile (0058).
#[tauri::command]
fn language() -> String {
    forkstify_core::config::language()
}

#[tauri::command]
fn set_language(code: String) -> Result<(), String> {
    forkstify_core::config::set_language(&code)
}

/// Sync the catalog now, in the background: its word comes as a notice.
#[tauri::command]
fn sync_now(bridge: tauri::State<'_, Bridge>) -> Result<(), String> {
    bridge.requests.send(Request::Sync).map_err(|_| "the session is gone".to_string())
}

/// Another profile (0034): this one closes as the window would — the
/// journey kept, the learned synced —, then forkstify opens again on it.
#[tauri::command]
fn switch_profile(app: AppHandle, name: String) -> Result<(), String> {
    if !profile::list().contains(&name) {
        return Err(format!("no profile named {name}"));
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let (done, closed) = oneshot::channel();
    let sent = app.state::<Bridge>().requests.send(Request::Close(done)).is_ok();
    std::thread::spawn(move || {
        if sent {
            let _ = closed.blocking_recv();
        }
        if let Err(e) = std::process::Command::new(exe).arg("--profile").arg(&name).spawn() {
            eprintln!("forkstify did not open again on {name} ({e})");
        }
        app.exit(0);
    });
    Ok(())
}

/// Open the session as the terminal does: the catalog the profile points
/// at, its learned layer woven in, the tail, the sound, the web API.
async fn open(jobs: mpsc::UnboundedSender<Job>) -> Result<(Session, Result<String, String>), String> {
    let config = config::Config::load();
    let dir = match config.catalog.path.trim() {
        "" => config::default_catalog_dir(),
        path => PathBuf::from(path),
    };
    // 0017: what the other machine learned arrives before anything is read
    // — through git or the hub (0045)
    let synced = store::open(&dir);
    let mut catalog = Catalog::load(&dir)
        .map_err(|e| format!("no catalog at {} ({e}) — run the setup in the terminal first", dir.display()))?;
    let learned = Learned::load(&dir);
    learned.weave_into(&mut catalog);
    let tail = Tail::load();
    let sound = Sound::connect()
        .await
        .map_err(|e| format!("no sound ({e}) — connect from the phone in the terminal first"))?;
    let web = Reader::new(config.playback.prefer_studio);
    Ok((Session::new(catalog, dir, learned, tail, sound, web, Comfort::new(config::comfort_at_start()), jobs), synced))
}

/// The whole state and what the session said, to the page — and what
/// plays, to the desktop (MPRIS, Linux).
fn publish(app: &AppHandle, session: &Session, desktop: &mut Desktop) {
    let state = session.state();
    #[cfg(target_os = "linux")]
    if let Some((player, mirror)) = desktop.as_mut() {
        mirror.update(player, &state, session.progress().map(|p| p.sampled));
    }
    #[cfg(not(target_os = "linux"))]
    let _ = desktop;
    let _ = app.emit("state", state);
    for notice in session.take_notices() {
        let _ = app.emit("notice", notice);
    }
    // after its notice: the page sets it beside the last one
    if let Some(undo) = session.take_undo() {
        let _ = app.emit("undo", undo);
    }
}

/// The desktop's media keys and what they are told (MPRIS): Linux only.
#[cfg(target_os = "linux")]
type Desktop = Option<(std::rc::Rc<forkstify_core::mediakeys::Player>, forkstify_core::mediakeys::Mirror)>;
#[cfg(not(target_os = "linux"))]
type Desktop = ();

fn session_thread(app: AppHandle, mut requests: mpsc::UnboundedReceiver<Request>, setup: Option<oneshot::Receiver<()>>) {
    let runtime = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
        Ok(runtime) => runtime,
        Err(e) => {
            let _ = app.emit("failure", format!("no runtime: {e}"));
            return;
        }
    };
    let local = tokio::task::LocalSet::new();
    local.block_on(&runtime, async move {
        // no catalog yet: the page walks the assistant first
        if let Some(setup) = setup {
            if setup.await.is_err() {
                return;
            }
        }
        let (jobs_tx, mut jobs) = mpsc::unbounded_channel::<Job>();
        let mut session = match open(jobs_tx).await {
            Ok((session, synced)) => {
                session.tell(match synced {
                    Ok(word) => Notice::Synced { word },
                    Err(why) => Notice::SyncFailed { why },
                });
                session
            }
            Err(why) => {
                let _ = app.emit("failure", why);
                return;
            }
        };
        let mut events = session.sound_events();
        // the media keys (MPRIS): a client of the frontier like the page
        let (controls_tx, mut controls) = mpsc::unbounded_channel();
        #[cfg(target_os = "linux")]
        let mut desktop: Desktop = match forkstify_core::mediakeys::start(controls_tx).await {
            Ok(player) => Some((std::rc::Rc::new(player), Default::default())),
            Err(why) => {
                eprintln!("mpris unavailable ({why}) — media keys inactive");
                None
            }
        };
        #[cfg(not(target_os = "linux"))]
        let mut desktop: Desktop = drop(controls_tx);
        // the needle moves, the warm-up and the reconnection have their turn
        let mut tick = tokio::time::interval(std::time::Duration::from_secs(1));
        publish(&app, &session, &mut desktop);
        // the artist whose card is on screen: its discography's arrival is
        // told to the page, which asks again
        let mut watching: Option<String> = None;
        // 0017: every ten minutes, the learned committed if it moved, the
        // push behind; a refused push (the fork moved) brings it in first
        let mut autosave = tokio::time::interval(std::time::Duration::from_secs(600));
        autosave.tick().await;
        let (pushed_tx, mut pushed) = mpsc::unbounded_channel::<Result<String, String>>();
        loop {
            tokio::select! {
                _ = autosave.tick() => {
                    let dir = session.catalog_dir().to_path_buf();
                    let tx = pushed_tx.clone();
                    std::thread::spawn(move || {
                        if let Some(report) = store::save(&dir).transpose() {
                            let _ = tx.send(report);
                        }
                    });
                }
                Some(report) = pushed.recv() => {
                    let report = match report {
                        Ok(word) => Ok(word),
                        Err(_) => store::resync(session.catalog_dir()),
                    };
                    session.tell(match report {
                        Ok(word) => Notice::Synced { word },
                        Err(why) => Notice::SyncFailed { why },
                    });
                }
                Some(request) = requests.recv() => match request {
                    Request::Command(command, reply) => {
                        let applied = session.handle(command).await;
                        let _ = reply.send(applied);
                        // kept at every change: "resume" brings back this one
                        session.save_journey();
                        session.prefetch_next().await;
                    }
                    Request::Question(question, reply) => {
                        if let Question::Artist { slug } | Question::Album { slug, .. } | Question::Preview { slug } = &question {
                            watching = Some(slug.clone());
                        }
                        let _ = reply.send(session.ask(question));
                    }
                    Request::Sync => {
                        let dir = session.catalog_dir().to_path_buf();
                        let tx = pushed_tx.clone();
                        std::thread::spawn(move || {
                            let _ = tx.send(store::close(&dir));
                        });
                    }
                    Request::Close(done) => {
                        session.save_journey();
                        session.close();
                        if let Err(why) = store::close(session.catalog_dir()) {
                            eprintln!("learned not pushed — {why} (next launch)");
                        }
                        let _ = done.send(());
                        return;
                    }
                },
                Some(job) = jobs.recv() => match job {
                    // a new librespot session hands back a new event channel
                    Job::Reconnected(result) => {
                        if let Some(fresh) = session.reconnected(*result).await {
                            events = fresh;
                        }
                    }
                    job => {
                        match session.on_job(job, watching.clone()).await {
                            Some(
                                Answer::Discography { slug, .. }
                                | Answer::DiscographyStopped { slug, .. }
                                | Answer::Covers { slug }
                                | Answer::Suggested { slug }
                                | Answer::Previewed { slug },
                            ) => {
                                let _ = app.emit("discography", slug);
                            }
                            Some(Answer::ReferenceFetched) => {
                                let _ = app.emit("reference-fetched", ());
                            }
                            // a patch fetched from its address, or the
                            // applied ones moved (0067): the pages ask again
                            Some(Answer::PatchFetched { address }) => {
                                let _ = app.emit("patch-fetched", address);
                            }
                            Some(Answer::Patches) => {
                                let _ = app.emit("patches", ());
                            }
                            // `tA` outside the discography: the album as
                            // Spotify has it, for the page to show alone
                            Some(Answer::Album { stop, uri, tracks }) => {
                                let carded = session.catalog().cards.contains_key(&stop.slug);
                                let _ = app.emit("spotify-album", SpotifyAlbum {
                                    slug: stop.slug,
                                    carded,
                                    artist: stop.artist,
                                    title: stop.title,
                                    uri,
                                    tracks,
                                });
                            }
                            // Spotify's answer to the home's search
                            Some(Answer::Searched { query, found }) => {
                                let (found, why) = match found {
                                    Ok(found) => (Some(found), None),
                                    Err(why) => (None, Some(why)),
                                };
                                let _ = app.emit("searched", Searched { query, found, why });
                            }
                            // a card made (0016): what was meant for it —
                            // play it, open it, or only show it
                            Some(Answer::CardReady { slug, after, .. }) => {
                                let go = match after {
                                    After::Play { title, uri } => {
                                        let seed = match title {
                                            Some(title) => Seed::Track { slug: slug.clone(), title, uri },
                                            None => Seed::Artist(slug.clone()),
                                        };
                                        session.handle(Command::Start { seed }).await;
                                        Some("listening")
                                    }
                                    After::Explore => Some("artist"),
                                    _ => None,
                                };
                                let _ = app.emit("card-ready", CardReady { slug, go });
                            }
                            // the catalog gestures' screens are not in the app yet
                            _ => {}
                        }
                        session.prefetch_next().await;
                    }
                },
                Some(control) = controls.recv() => {
                    #[cfg(target_os = "linux")]
                    session.handle(forkstify_core::mediakeys::command(control)).await;
                    #[cfg(not(target_os = "linux"))]
                    let _: () = control;
                    session.save_journey();
                }
                Some(event) = events.recv() => {
                    session.on_sound_event(&event).await;
                    session.save_journey();
                }
                _ = tick.tick() => {
                    session.watch_sound();
                    session.warm();
                    session.backfill();
                }
            }
            session.fetch_art();
            publish(&app, &session, &mut desktop);
        }
    });
}

fn main() {
    // `--profile <name>`, as for the terminal (0034)
    let args: Vec<String> = std::env::args().collect();
    let asked = args.iter().position(|a| a == "--profile").and_then(|at| args.get(at + 1)).cloned();
    if let Err(why) = profile::open(asked.as_deref()) {
        eprintln!("{why}");
        std::process::exit(2);
    }
    tauri::Builder::default()
        .setup(|app| {
            let (requests, receiver) = mpsc::unbounded_channel();
            let handle = app.handle().clone();
            let (open, setup) = if forkstify_core::setup::needed() {
                let (open, wait) = oneshot::channel();
                (Some(open), Some(wait))
            } else {
                (None, None)
            };
            std::thread::spawn(move || session_thread(handle, receiver, setup));
            app.manage(Bridge { requests });
            app.manage(Gate { open: std::sync::Mutex::new(open) });
            Ok(())
        })
        .on_window_event(|window, event| {
            // closing waits for the sync (0017), then the app exits
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let app = window.app_handle().clone();
                // closed during the assistant: the session never opens,
                // its thread ends and with it the wait below
                if let Ok(mut gate) = app.state::<Gate>().open.lock() {
                    gate.take();
                }
                let (done, closed) = oneshot::channel();
                if app.state::<Bridge>().requests.send(Request::Close(done)).is_err() {
                    return app.exit(0);
                }
                std::thread::spawn(move || {
                    let _ = closed.blocking_recv();
                    app.exit(0);
                });
            }
        })
        .invoke_handler(tauri::generate_handler![send, ask, profile_name, search_web, open_artist, setup_state, setup_check, setup_catalog, setup_done, setup_reopen, setup_sound_phone, setup_sound_browser, setup_cancel, setup_import, setup_playlists, setup_count_playlists, setup_comfort, setup_coverage, setup_to_identify, setup_identify, setup_set_aside, setup_cover, language, set_language, sync_now, switch_profile])
        .run(tauri::generate_context!())
        .expect("the window did not start");
}

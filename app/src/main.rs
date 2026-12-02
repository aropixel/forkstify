//! forkstify's desktop app (0035): the core's frontier in a Tauri window.
//!
//! One thread owns the session, with its own runtime — librespot's tasks
//! and the session's jobs run on a `LocalSet` there, as in the terminal.
//! The page sends a `Command` (`send`); the thread answers with `Applied`,
//! and publishes the whole `State` and each `Notice` as Tauri events at
//! every change (0032, 0033). Nothing of the session is reached otherwise.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use forkstify_core::catalog::Catalog;
use forkstify_core::config;
use forkstify_core::discography::Tail;
use forkstify_core::engine::Comfort;
use forkstify_core::frontier::{Applied, Command};
use forkstify_core::learned::Learned;
use forkstify_core::profile;
use forkstify_core::screens::{Question, Reply};
use forkstify_core::session::{Answer, Job, Session};
use forkstify_core::sound::Sound;
use forkstify_core::spotify::WebApi;
use std::path::PathBuf;
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::{mpsc, oneshot};

/// What the page asks of the session: to do something, or to know.
enum Request {
    Command(Command, oneshot::Sender<Applied>),
    Question(Question, oneshot::Sender<Reply>),
}

/// What the page holds of the session: a way to reach it.
struct Bridge {
    requests: mpsc::UnboundedSender<Request>,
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

/// Open the session as the terminal does: the catalog the profile points
/// at, its learned layer woven in, the tail, the sound, the web API.
async fn open(jobs: mpsc::UnboundedSender<Job>) -> Result<Session, String> {
    let config = config::Config::load();
    let dir = match config.catalog.path.trim() {
        "" => config::default_catalog_dir(),
        path => PathBuf::from(path),
    };
    let mut catalog = Catalog::load(&dir)
        .map_err(|e| format!("no catalog at {} ({e}) — run the setup in the terminal first", dir.display()))?;
    let learned = Learned::load(&dir);
    learned.weave_into(&mut catalog);
    let tail = Tail::load();
    let sound = Sound::connect()
        .await
        .map_err(|e| format!("no sound ({e}) — connect from the phone in the terminal first"))?;
    let web = WebApi::new(config.playback.prefer_studio).await.map_err(|e| format!("web api: {e}"))?;
    Ok(Session::new(catalog, dir, learned, tail, sound, web, Comfort::new(config::comfort_at_start()), jobs))
}

/// The whole state and what the session said, to the page.
fn publish(app: &AppHandle, session: &Session) {
    let _ = app.emit("state", session.state());
    for notice in session.take_notices() {
        let _ = app.emit("notice", notice);
    }
}

fn session_thread(app: AppHandle, mut requests: mpsc::UnboundedReceiver<Request>) {
    let runtime = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
        Ok(runtime) => runtime,
        Err(e) => {
            let _ = app.emit("failure", format!("no runtime: {e}"));
            return;
        }
    };
    let local = tokio::task::LocalSet::new();
    local.block_on(&runtime, async move {
        let (jobs_tx, mut jobs) = mpsc::unbounded_channel::<Job>();
        let mut session = match open(jobs_tx).await {
            Ok(session) => session,
            Err(why) => {
                let _ = app.emit("failure", why);
                return;
            }
        };
        let mut events = session.sound_events();
        // the needle moves, the warm-up and the reconnection have their turn
        let mut tick = tokio::time::interval(std::time::Duration::from_secs(1));
        publish(&app, &session);
        // the artist whose card is on screen: its discography's arrival is
        // told to the page, which asks again
        let mut watching: Option<String> = None;
        loop {
            tokio::select! {
                Some(request) = requests.recv() => match request {
                    Request::Command(command, reply) => {
                        let applied = session.handle(command).await;
                        let _ = reply.send(applied);
                        session.prefetch_next().await;
                    }
                    Request::Question(question, reply) => {
                        if let Question::Artist { slug } | Question::Album { slug, .. } = &question {
                            watching = Some(slug.clone());
                        }
                        let _ = reply.send(session.ask(question));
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
                                | Answer::Suggested { slug },
                            ) => {
                                let _ = app.emit("discography", slug);
                            }
                            // the other answers' screens are not in the app yet
                            _ => {}
                        }
                        session.prefetch_next().await;
                    }
                },
                Some(event) = events.recv() => {
                    session.on_sound_event(&event).await;
                }
                _ = tick.tick() => {
                    session.watch_sound();
                    session.warm();
                }
            }
            session.fetch_art();
            publish(&app, &session);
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
            std::thread::spawn(move || session_thread(handle, receiver));
            app.manage(Bridge { requests });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![send, ask, profile_name])
        .run(tauri::generate_context!())
        .expect("the window did not start");
}

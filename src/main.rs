//! forkstify — branch music player, PoC.
//!
//!   forkstify journey <seed> [catalog]     navigate dry (no sound)
//!   forkstify listen  <seed> [catalog]     navigate and play (Spotify)
//!   forkstify check   <artist> [catalog]   a card's neighbors in space
//!   forkstify validate [catalog] [--since <rev>]  cards, discographies, patches (the reference's action)
//!
//! `journey` prints segments without playing — fast, for iterating on the
//! engine. `listen` plays them through the embedded librespot device.

use forkstify_core::catalog;
use forkstify_core::config;
use forkstify_core::edit;
use forkstify_core::embed;
use forkstify_core::engine;
use forkstify_core::generate;
use forkstify_core::explore;
use forkstify_core::fork;
use forkstify_core::profile;
use forkstify_core::frontier;
mod home;
use forkstify_core::import;
use forkstify_core::install;
mod keys;
use forkstify_core::discography;
use forkstify_core::learned;
use forkstify_core::library;
use forkstify_core::notice;
mod listen;
use forkstify_core::mediakeys;
use forkstify_core::qualify;
use forkstify_core::reason;
use forkstify_core::releases;
mod profiles;
mod setup;
use forkstify_core::sound;
use forkstify_core::search;
use forkstify_core::session;
use forkstify_core::hub;
use forkstify_core::store;
use forkstify_core::sync;
mod tui;
mod wording;
use forkstify_core::validate;
use forkstify_core::spotify;
mod suggest;

use catalog::Catalog;
use rand::distributions::WeightedIndex;
use rand::prelude::*;
use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};

/// The active catalog: the argument if any, else the setting, else the
/// default location. A setting rather than a hard-coded path, because one
/// may have imported several catalogs and switch between them
/// ([0004](docs/decisions/0004-two-repositories-targetable-catalog.md)).
fn catalog_path(arg: Option<&String>) -> PathBuf {
    if let Some(path) = arg {
        return PathBuf::from(path);
    }
    let configured = config::Config::load().catalog.path;
    if !configured.trim().is_empty() {
        return PathBuf::from(configured.trim());
    }
    // nothing configured: the xdg place the setup clones into — or the
    // clone of before the setup existed (`~/Work/forkstify-catalog`),
    // written into the config once so it stays the one
    let default = config::default_catalog_dir();
    if default.join(".git").exists() {
        return default;
    }
    let legacy = PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("Work/forkstify-catalog");
    if legacy.join("cards").exists() {
        let _ = config::set_catalog_path(&legacy);
        return legacy;
    }
    default
}

/// The seed: an exact slug, otherwise a search through card names.
fn resolve(catalog: &Catalog, text: &str) -> Option<String> {
    if catalog.cards.contains_key(text) {
        return Some(text.to_string());
    }
    let needle = generate::fold_text(text);
    let matches: Vec<&String> = catalog
        .cards
        .iter()
        .filter(|(_, card)| generate::fold_text(&card.name).contains(&needle))
        .map(|(slug, _)| slug)
        .collect();
    match matches.as_slice() {
        [only] => Some((*only).clone()),
        [] => {
            eprintln!("\"{text}\": no card matches.");
            None
        }
        several => {
            eprintln!("\"{text}\" is ambiguous:");
            for slug in several {
                eprintln!("  {slug}");
            }
            None
        }
    }
}

pub use forkstify_core::session::{state_of, Round};

/// Print the branch menu (shared by both modes).
pub fn show_branches(catalog: &Catalog, current: &str, branches: &[engine::Branch]) {
    println!("\n── from {} ──", catalog.cards[current].name);
    if branches.is_empty() {
        println!("Dead end: no branch left. u to go back, q to quit.");
    }
    for (i, branch) in branches.iter().enumerate() {
        println!("\n  {}  {}", i + 1, branch.label);
        println!("     {}", crate::wording::reason(&branch.reason));
        for stop in &branch.stops {
            println!("     {} {} — {}", stop.source.mark(), stop.title, stop.artist);
        }
    }
}

fn journey(
    catalog: &Catalog,
    seed: &str,
    learned: &learned::Learned,
    tail: &discography::Tail,
    comfort: engine::Comfort,
) {
    let mut rng = thread_rng();
    let mut rounds = vec![Round { artists: vec![seed.to_string()], tracks: Vec::new() }];
    let mut size = 3usize;

    loop {
        let (context, current, universe, visited, played) = state_of(&rounds);
        let branches =
            engine::propose(
                catalog, &context, &universe, learned, tail, comfort, &visited, &played, size,
                &mut rng,
            );
        show_branches(catalog, &current, &branches);

        print!("\n[1-{}, enter = auto, e/<n>e = encore, b<n> = branch size, u = back, q = quit] > ", branches.len().max(1));
        std::io::stdout().flush().unwrap();
        let mut line = String::new();
        if std::io::stdin().read_line(&mut line).unwrap_or(0) == 0 {
            break; // end of input
        }
        let apply = |branch: &engine::Branch, rounds: &mut Vec<Round>| {
            println!("→ {}", branch.label);
            rounds.push(Round {
                artists: branch.artists.clone(),
                tracks: branch.stops.iter().map(|s| s.title.clone()).collect(),
            });
        };
        match line.trim() {
            "q" => break,
            "u" => {
                if rounds.len() > 1 {
                    rounds.pop();
                } else {
                    println!("Already at the seed.");
                }
            }
            "" => {
                // the machine picks, weighted by proximity or cosine
                if branches.is_empty() {
                    continue;
                }
                let weights: Vec<f32> = branches.iter().map(|b| b.weight.max(0.1)).collect();
                let draw = WeightedIndex::new(&weights).unwrap();
                apply(&branches[draw.sample(&mut rng)], &mut rounds);
            }
            text => {
                if let Some(number) = text.strip_prefix('b') {
                    match number.parse::<usize>() {
                        Ok(n) if (1..=9).contains(&n) => {
                            size = n;
                            println!("Branch size: {n}");
                        }
                        _ => println!("Size not understood: {text} (b1 to b9)"),
                    }
                } else if let Some(number) = text.strip_suffix('e') {
                    // `e` / `<n>e` — :encore. In the dry PoC there is no
                    // playing track, so it targets the segment's last artist.
                    let count = if number.is_empty() { size } else { number.parse().unwrap_or(0) };
                    if count == 0 || count > 9 {
                        println!("Encore not understood: {text} (e, 2e … 9e)");
                    } else {
                        let stops =
                            engine::encore(catalog, &current, learned, tail, comfort, &played, count, &mut rng);
                        if stops.is_empty() {
                            println!("(no unplayed tops left at {})", catalog.cards[&current].name);
                        } else {
                            println!("Encore {}:", catalog.cards[&current].name);
                            for stop in &stops {
                                println!("   {} {}", stop.source.mark(), stop.title);
                            }
                            rounds.push(Round {
                                artists: Vec::new(),
                                tracks: stops.iter().map(|s| s.title.clone()).collect(),
                            });
                        }
                    }
                } else {
                    match text.parse::<usize>() {
                        Ok(n) if n >= 1 && n <= branches.len() => {
                            apply(&branches[n - 1], &mut rounds);
                        }
                        _ => println!("Choice not understood: {text}"),
                    }
                }
            }
        }
    }

    let path: Vec<&str> = rounds
        .iter()
        .flat_map(|round| round.artists.iter())
        .map(|slug| catalog.cards[slug].name.as_str())
        .collect();
    println!("\nJourney: {}", path.join(" → "));
}

/// `forkstify check`: a card's neighbors in the vector space, to judge its
/// effects rather than its text.
fn check(catalog: &Catalog, slug: &str) {
    let none = HashSet::new();
    let linked: HashSet<String> = engine::graph_neighbors(catalog, slug, &none)
        .into_iter()
        .map(|(neighbor, ..)| neighbor)
        .collect();
    println!("{} is close to:", catalog.cards[slug].name);
    for (neighbor, score) in engine::vector_neighbors(catalog, slug, &none).iter().take(10) {
        let mark = if linked.contains(neighbor) { "lnk" } else { "   " };
        println!("  {score:.3}  {mark}  {}", catalog.cards[neighbor].name);
    }
}

/// Bare `forkstify`: home, then a session, then home again. The screen
/// renders **before** any connection — catalog and learned are local — and
/// the network only comes in when playing.
fn accueil(path: Option<&String>, choose: bool) -> anyhow::Result<()> {
    let mut dir = catalog_path(path);
    let _raw = keys::RawMode::enable();
    let mut tui = tui::Tui::enter()?;
    let mut rx = home::reader();
    // the first launch is simply forkstify without a readable catalog:
    // the setup opens instead of failing (workstream A, 20/09/2026); and
    // `:setup` / `:library` bring it back from the session
    let mut replay: Option<setup::Replay> = choose.then_some(setup::Replay::Profile(None));
    loop {
    // 0034: another profile — asked by name, or chosen on screen. One with
    // no catalog yet walks its setup below, as a first launch does
    if let Some(setup::Replay::Profile(asked)) = &replay {
        let name = match asked {
            Some(name) => name.clone(),
            None => match profiles::choose(&mut rx, &mut tui) {
                Some(name) => name,
                None => break,
            },
        };
        profile::set_active(&name);
        dir = catalog_path(None);
        replay = None;
    }
    if replay.is_some() || Catalog::load(&dir).is_err() {
        let known = Catalog::load(&dir).is_ok().then(|| dir.clone());
        match setup::run(&mut rx, &mut tui, replay.take(), known)? {
            setup::Outcome::Ready(ready) => dir = ready,
            setup::Outcome::Quit => break,
        }
    }
    // 0017: what the other machine learned arrives before we read anything
    // — and what was learned here leaves first
    let synced = store::open(&dir);
    let catalog = Catalog::load(&dir)?;
    let comfort = engine::Comfort::new(config::comfort_at_start());

    loop {
        tui.clear();
        let status = home::Status::read();
        if !status.connected() {
            // the app announces itself: connecting the phone is part of
            // the product, not a setup step anymore. The screen is drawn
            // again as the phone's reach changes (0083)
            let (told, reaches) = std::sync::mpsc::channel();
            let phone = (!status.librespot).then(|| {
                std::thread::spawn(move || {
                    home::ask_phone(move |reach| {
                        let _ = told.send(reach);
                    })
                })
            });
            let mut reach = None;
            loop {
                let rows = home::disconnected_rows(&status, &catalog, reach.as_ref());
                let _ = tui.draw_home(&tui::HomeView {
                    status: vec![
                        (
                            if status.librespot { "✓ librespot" } else { "⏹ no sound" }.into(),
                            status.librespot,
                        ),
                        (
                            match &synced {
                                Ok(word) => format!("⇅ {word}"),
                                Err(why) => sync::failed(why),
                            },
                            synced.is_ok(),
                        ),
                    ],
                    census: String::new(),
                    rows: &rows,
                    prompt: "[waiting on the local network (mdns) · q]".into(),
                    comfort: comfort.value(),
                    comfort_mode: false,
                    comfort_word: listen::comfort_word(comfort.value()),
                    collection: None,
                    bar: None,
                    finder: None,
                    explore: None,
                    overlay: None,
                    toast: None,
                });
                if phone.is_none() {
                    break;
                }
                match reaches.recv() {
                    Ok(told) => reach = Some(told),
                    Err(_) => break,
                }
            }
            if let Some(phone) = phone {
                if !matches!(phone.join(), Ok(Ok(_))) {
                    return Ok(());
                }
                continue;
            }
            // the web token is requested again on its own when the session opens
        }

        // connected: home is now a screen of the session, which holds the
        // sound, the API and the learned until we quit for good
        // (Joel, 08/09/2026)
        let learned = learned::Learned::load(&dir);
        let tail = discography::Tail::load();
        let status = vec![
            ("✓ librespot".to_string(), true),
            ("✓ api web".to_string(), true),
            (
                match &synced {
                    Ok(word) => format!("⇅ {word}"),
                    Err(why) => sync::failed(why),
                },
                synced.is_ok(),
            ),
        ];
        replay = listen::run(None, learned, tail, comfort, &mut rx, &mut tui, &dir, status)?;
        break;
    }
    if replay.is_none() {
        break;
    }
    }
    // the alternate screen is handed back; nothing is printed on the way out
    drop(tui);
    Ok(())
}

/// A panic inside the TUI goes nowhere a listener can read: the screen is
/// torn down with it. Each one is appended to `crash.log` in the state
/// directory, with where it happened and when — two crashes on 2026-10-07
/// had to be guessed from timestamps.
fn log_panics() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let path = config::state_dir().join("crash.log");
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let backtrace = std::backtrace::Backtrace::force_capture();
        let line = format!(
            "{} — forkstify {} — {info}\n{backtrace}\n\n",
            learned::today_iso(),
            env!("CARGO_PKG_VERSION")
        );
        if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
            let _ = file.write_all(line.as_bytes());
        }
        default(info);
    }));
}

/// `forkstify hub …` (0045): signing in to a hub, moving a git
/// profile to it, a round by hand, where it stands, signing out.
fn hub_command(args: &[String]) -> anyhow::Result<()> {
    let show = |url: &str| println!("The hub's sign-in page opens in the browser — or open it by hand:\n  {url}\n");
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args.as_slice() {
        ["sign-in", address] => hub::sign_in(address, show),
        ["join", address] => hub::join(address, show),
        ["sync"] => store::resync(&hub::catalog_dir()),
        ["sign-out"] => hub::sign_out(),
        ["status"] => {
            for line in hub::status_lines(&hub::catalog_dir()) {
                println!("{line}");
            }
            if let store::Store::Hub { address } = store::active() {
                match hub::client::Client::open(&address).and_then(|mut client| hub::whoami(&mut client)) {
                    Ok(me) => println!(
                        "  account   {} — {} computer(s)",
                        me["email"].as_str().unwrap_or("?"),
                        me["devices"].as_array().map(Vec::len).unwrap_or(0)
                    ),
                    Err(why) => println!("  account   {why}"),
                }
            }
            return Ok(());
        }
        _ => {
            eprintln!("usage: forkstify hub sign-in <address>   a new profile's catalog, on an account\n       forkstify hub join <address>      this git profile moves to an account\n       forkstify hub sync | status | sign-out");
            std::process::exit(2);
        }
    };
    match result {
        Ok(word) => {
            println!("✓ {word}");
            Ok(())
        }
        Err(why) => {
            eprintln!("⏹ {why}");
            std::process::exit(1);
        }
    }
}

fn main() -> anyhow::Result<()> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    // `--profile <name>`, anywhere (0034); git's merge driver and the
    // reference's validation need none
    let asked = match args.iter().position(|a| a == "--profile") {
        Some(at) if at + 1 < args.len() => {
            let name = args.remove(at + 1);
            args.remove(at);
            Some(name)
        }
        _ => None,
    };
    // several profiles and none asked: the home asks who is listening
    let choose = asked.is_none() && profile::list().len() > 1;
    if !matches!(args.first().map(String::as_str), Some("merge-learned" | "validate")) {
        if let Err(why) = profile::open(asked.as_deref()) {
            eprintln!("{why}");
            std::process::exit(2);
        }
    }
    log_panics();
    // with no argument, forkstify opens its home — the subcommands are
    // bound to disappear (Joel, 05/09/2026)
    let (command, target, path) = match args.as_slice() {
        [] => return accueil(None, choose),
        // git's merge driver for learned/ (0017): base, ours, theirs
        [command, base, ours, theirs] if command == "merge-learned" => {
            return match sync::merge_learned(Path::new(base), Path::new(ours), Path::new(theirs)) {
                Ok(()) => Ok(()),
                Err(why) => {
                    eprintln!("merge-learned: {why}");
                    std::process::exit(1);
                }
            };
        }
        // what the reference's action runs on every pull request: the
        // cards against their rules, exit 1 on any error
        [command, rest @ ..] if command == "validate" => {
            let mut since = None;
            let mut path = None;
            let mut args = rest.iter();
            while let Some(arg) = args.next() {
                match arg.as_str() {
                    "--since" => since = args.next().cloned(),
                    _ => path = Some(arg),
                }
            }
            let dir = catalog_path(path);
            let report = validate::validate(&dir, since.as_deref());
            for warning in &report.warnings {
                println!("  ~ {warning}");
            }
            for error in &report.errors {
                println!("  ⏹ {error}");
            }
            println!(
                "{} {} card(s), {} discography(ies), {} patch(es) — {} error(s), {} warning(s)",
                if report.ok() { "✓" } else { "⏹" },
                report.cards,
                report.discographies,
                report.patches,
                report.errors.len(),
                report.warnings.len()
            );
            std::process::exit(if report.ok() { 0 } else { 1 });
        }
        // the whole index, from the cards (0019) — `--texts` shows what gets
        // vectorized instead, to compare with another vectorizer
        [command, rest @ ..] if command == "vectors" => {
            let path = rest.iter().find(|a| !a.starts_with("--"));
            let catalog = Catalog::load(&catalog_path(path))?;
            if rest.iter().any(|a| a == "--texts") {
                let mut slugs: Vec<&String> = catalog.cards.keys().collect();
                slugs.sort();
                for slug in slugs {
                    println!("--- {slug}\n{}\n", embed::text_of(slug, &catalog.cards[slug], &catalog.cards));
                }
                return Ok(());
            }
            return match embed::regenerate(&catalog_path(path), &catalog.cards) {
                Ok(n) => {
                    println!("✓ {n} vectors written to vectors/vectors.jsonl");
                    Ok(())
                }
                Err(why) => {
                    eprintln!("vectors: {why}");
                    std::process::exit(1);
                }
            };
        }
        // the MusicBrainz harvest of the discographies (0027–0029): every
        // card with no file yet, or the ones `--artist` names
        [command, rest @ ..] if command == "discography" => {
            let mut only = Vec::new();
            let mut path = None;
            let mut args = rest.iter();
            while let Some(arg) = args.next() {
                match arg.as_str() {
                    "--artist" => only.extend(args.next().cloned()),
                    _ => path = Some(arg),
                }
            }
            return match releases::run(&catalog_path(path), &only) {
                Ok(()) => Ok(()),
                Err(why) => {
                    eprintln!("discography: {why}");
                    std::process::exit(1);
                }
            };
        }
        // the agent that qualifies the reference's cards (0086): one pass,
        // one pull request
        [command, rest @ ..] if command == "qualify" => {
            let mut options = qualify::Options { all: false, only: Vec::new(), limit: qualify::PASS, passes: 1, dry_run: false, on: None };
            let mut path = None;
            let mut args = rest.iter();
            while let Some(arg) = args.next() {
                match arg.as_str() {
                    "--all" => options.all = true,
                    "--dry-run" => options.dry_run = true,
                    "--artist" => options.only.extend(args.next().cloned()),
                    "--on" => match args.next() {
                        Some(branch) => options.on = Some(branch.clone()),
                        None => {
                            eprintln!("qualify: --on wants a branch of origin");
                            std::process::exit(2);
                        }
                    },
                    "--passes" => match args.next().and_then(|n| n.parse().ok()) {
                        Some(n) => options.passes = n,
                        None => {
                            eprintln!("qualify: --passes wants a number");
                            std::process::exit(2);
                        }
                    },
                    "--limit" => match args.next().and_then(|n| n.parse().ok()) {
                        Some(n) => options.limit = n,
                        None => {
                            eprintln!("qualify: --limit wants a number");
                            std::process::exit(2);
                        }
                    },
                    _ => path = Some(arg),
                }
            }
            if !options.only.is_empty() {
                options.limit = options.limit.max(options.only.len());
            }
            return match qualify::run(&catalog_path(path), &options) {
                Ok(()) => Ok(()),
                Err(why) => {
                    eprintln!("qualify: {why}");
                    std::process::exit(1);
                }
            };
        }
        // the hub's MusicBrainz files, built from the maintainer's dump (0091, 0093)
        [command, flag] if command == "mb" && flag == "--tables" => {
            println!("{}", forkstify_core::mb::TABLES.join("\n"));
            return Ok(());
        }
        [command, rest @ ..] if command == "mb" => {
            let (mut path, mut out, mut build) = (None, std::path::PathBuf::from("mb"), None);
            let (mut look, mut spotify, mut previous) = (None, None, None);
            let mut args = rest.iter();
            while let Some(arg) = args.next() {
                match arg.as_str() {
                    "--out" | "--build" | "--look" | "--spotify" | "--previous" => match args.next() {
                        Some(value) if arg == "--out" => out = value.into(),
                        Some(value) if arg == "--look" => look = Some(value.clone()),
                        Some(value) if arg == "--spotify" => spotify = Some(value.clone()),
                        Some(value) if arg == "--previous" => previous = Some(std::path::PathBuf::from(value)),
                        Some(value) => build = Some(value.clone()),
                        None => {
                            eprintln!("mb: {arg} wants a value");
                            std::process::exit(2);
                        }
                    },
                    _ => path = Some(arg),
                }
            }
            let catalog = Catalog::load(&catalog_path(path))?;
            let done = match &look {
                Some(name) => forkstify_core::mb::look(&catalog, name, spotify.as_deref()),
                None => forkstify_core::mb::run(&catalog, &out, build, previous.as_deref()),
            };
            return match done {
                Ok(()) => Ok(()),
                Err(why) => {
                    eprintln!("mb: {why}");
                    std::process::exit(1);
                }
            };
        }
        // the names index, built from the maintainer's dump (0088)
        [command, rest @ ..] if command == "index" => {
            let (mut path, mut top, mut out) = (None, forkstify_core::names::TOP, std::path::PathBuf::from(forkstify_core::names::ASSET));
            let mut args = rest.iter();
            while let Some(arg) = args.next() {
                match arg.as_str() {
                    "--top" => match args.next().and_then(|n| n.parse().ok()) {
                        Some(n) => top = n,
                        None => {
                            eprintln!("index: --top wants a number");
                            std::process::exit(2);
                        }
                    },
                    "--out" => match args.next() {
                        Some(file) => out = file.into(),
                        None => {
                            eprintln!("index: --out wants a file");
                            std::process::exit(2);
                        }
                    },
                    _ => path = Some(arg),
                }
            }
            let catalog = Catalog::load(&catalog_path(path))?;
            return match forkstify_core::names::run(&catalog, top, &out) {
                Ok(()) => Ok(()),
                Err(why) => {
                    eprintln!("index: {why}");
                    std::process::exit(1);
                }
            };
        }
        // the hub store from the terminal (0045)
        [command, rest @ ..] if command == "hub" => return hub_command(rest),
        [command, target, rest @ ..] => (command.as_str(), target, rest.first()),
        _ => {
            eprintln!("usage: forkstify [journey|listen|check <seed>] [catalog]\n       forkstify import <catalog url> [catalog]\n       forkstify vectors [catalog] [--texts]\n       forkstify discography [catalog] [--artist <slug>]…\n       forkstify qualify [catalog] [--all] [--artist <slug>]… [--limit <n>] [--passes <n>] [--on <branch>] [--dry-run]\n       forkstify index [catalog] [--top <n>] [--out <file>]\n       forkstify mb [catalog] [--out <dir>] [--build <name>] [--previous <manifest>] · --look <name> [--spotify <id>] · --tables\n       forkstify hub sign-in|join <address> · sync · status · sign-out\n       forkstify validate [catalog] [--since <rev>]\n       forkstify merge-learned <base> <ours> <theirs>   (git merge driver)");
            std::process::exit(2);
        }
    };

    // import does not load the catalog: it modifies it
    if command == "import" {
        return import::run(&catalog_path(path), target).map_err(|e| anyhow::anyhow!(e));
    }

    let mut catalog = Catalog::load(&catalog_path(path))?;
    let learned = learned::Learned::load(&catalog_path(path));
    learned.weave_into(&mut catalog);
    let Some(slug) = resolve(&catalog, target) else {
        std::process::exit(1);
    };

    match command {
        "journey" => journey(
            &catalog,
            &slug,
            &learned,
            &discography::Tail::load(),
            engine::Comfort::new(config::comfort_at_start()),
        ),
        "listen" => {
            match store::open(&catalog_path(path)) {
                Ok(word) => println!("⇅ {word}"),
                Err(why) => println!("⇅ offline — {why}"),
            }
            let _raw = keys::RawMode::enable();
            let mut rx = home::reader();
            let mut tui = tui::Tui::enter()?;
            let _ = listen::run(
                Some(home::Choice::Artist(slug)),
                learned,
                discography::Tail::load(),
                engine::Comfort::new(config::comfort_at_start()),
                &mut rx,
                &mut tui,
                &catalog_path(path),
                vec![("✓ librespot".to_string(), true), ("✓ api web".to_string(), true)],
            )?;
            drop(tui);
        }
        "check" => check(&catalog, &slug),
        other => {
            eprintln!("unknown command: {other}");
            std::process::exit(2);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nothing played yet — the home — is an empty state, not a panic
    /// (2026-10-07: a connection accepted from `:suggest` at the home).
    #[test]
    fn no_round_yet_is_an_empty_state() {
        let (context, current, universe, visited, played) = state_of(&[]);
        assert!(context.is_empty() && current.is_empty() && universe.is_empty());
        assert!(visited.is_empty() && played.is_empty());
        let rounds = [Round { artists: vec!["the-cure".into()], tracks: vec!["A Forest".into()] }];
        let (context, current, ..) = state_of(&rounds);
        assert_eq!((context, current.as_str()), (vec!["the-cure".to_string()], "the-cure"));
    }
}

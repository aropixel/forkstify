//! The home screen — what `forkstify` shows when launched with nothing.
//!
//! Two states, as the mockups decide: a **not connected** screen as long as
//! an authorization is missing, and **home** afterwards. Home does not
//! degrade; it only exists once the authorizations are in place.
//!
//! It renders **before any connection**: the catalog and the learned are
//! local, so the screen shows up right away and the network only comes into
//! play when playing.
//!
//! Every block carries its reason in one line (brand rule: every automatic
//! decision explains itself). Numbering runs **across** the blocks, so that
//! picking a seed is the same gesture as picking a branch.

use crate::catalog::Catalog;
use crate::discography::Tail;
use crate::engine::Comfort;
use crate::keys::{self, Cmd};
use crate::learned::Learned;
use crate::tui::{Collection, CollectionRow, HomeView, Row, Tui};
use forkstify_core::doors::{self, Block, Door, Regulars};

/// What was chosen to start, and the journey kept for "resume": the
/// core's (slice 5 of 0033), under the terminal's old names.
pub use forkstify_core::journey::{recall, Saved as LastSession, Seed as Choice};

/// How the collection is sorted. Three readings of the same list: what we
/// know best, alphabetical order, and what has not been played for a long
/// time.
#[derive(Clone, Copy, PartialEq)]
enum Sort {
    Familiarity,
    Alphabetical,
    LastPlayed,
}

impl Sort {
    fn next(self) -> Sort {
        match self {
            Sort::Familiarity => Sort::Alphabetical,
            Sort::Alphabetical => Sort::LastPlayed,
            Sort::LastPlayed => Sort::Familiarity,
        }
    }
    fn label(self) -> &'static str {
        match self {
            Sort::Familiarity => "familiarity",
            Sort::Alphabetical => "a-z",
            Sort::LastPlayed => "last played",
        }
    }
}

/// What the collection shows: by default **the liked** — here ("more
/// often", a ♥) or on Spotify (track, album, followed) — or the whole
/// catalog (Joel, 09/09/2026). `v`, the view, as in the discography.
#[derive(Clone, Copy, PartialEq)]
enum Scope {
    Liked,
    All,
}

impl Scope {
    fn next(self) -> Scope {
        match self {
            Scope::Liked => Scope::All,
            Scope::All => Scope::Liked,
        }
    }
    fn label(self) -> &'static str {
        match self {
            Scope::Liked => "liked",
            Scope::All => "all",
        }
    }
}

/// "n days ago" in two characters, the way a TUI says it. Used by the home
/// collection and by the playlist notes.
pub(crate) fn age(days: Option<i64>) -> String {
    match days {
        None => "never".into(),
        Some(0) => "today".into(),
        Some(1) => "yday".into(),
        // no leading minus: next to "today" and "yday" it read as a count
        // going down rather than an age (Joel, 2026-09-24)
        Some(d) if d < 14 => format!("{d}d"),
        Some(d) if d < 60 => format!("{}w", d / 7),
        Some(d) if d < 365 => format!("{}mo", d / 30),
        Some(d) => format!("{}y", d / 365),
    }
}

/// The whole collection, as the core draws it (`doors::collection`), in
/// the terminal's row: the age said in two characters, the neglected
/// marked.
fn collection(
    catalog: &Catalog,
    learned: &Learned,
    sort: Sort,
    scope: Scope,
    filter: &str,
) -> Vec<(Option<String>, CollectionRow)> {
    let order = match sort {
        Sort::Familiarity => doors::Order::Familiarity,
        Sort::Alphabetical => doors::Order::Alphabetical,
        Sort::LastPlayed => doors::Order::LastPlayed,
    };
    doors::collection(catalog, learned, order, scope == Scope::Liked, filter)
        .into_iter()
        .map(|artist| {
            let row = CollectionRow {
                familiarity: artist.familiarity,
                age: age(artist.days),
                neglected: artist.days.is_some_and(|d| d >= 180),
                name: artist.name,
                carded: artist.slug.is_some(),
            };
            (artist.slug, row)
        })
        .collect()
}

/// What is authorized, read from disk without opening anything: the
/// sound's sign-in, which reads the tracks and the library too (0048).
pub struct Status {
    pub librespot: bool,
}

impl Status {
    pub fn read() -> Status {
        Status { librespot: crate::sound::has_credentials() }
    }
    pub fn connected(&self) -> bool {
        self.librespot
    }
}


/// The not-connected screen: the phone has not handed its credentials
/// over — the one sign-in, which plays and reads (0048).
pub fn disconnected_rows(status: &Status, catalog: &Catalog, reach: Option<&forkstify_core::reach::Reach>) -> Vec<Row> {
    let mut rows = Vec::new();
    if !status.librespot {
        rows.push(Row::Rule("first launch".into()));
        rows.push(Row::Text(
            "no authorization given yet. one is needed: it plays, and reads the tracks.".into(),
        ));
        rows.push(Row::Text(String::new()));
        rows.push(Row::Text("  librespot — sound and tracks".into()));
        rows.push(Row::Dim(
            "     credentials come from the phone over zeroconf — nothing to type here.".into(),
        ));
        rows.push(Row::Text(format!(
            "     open spotify on the phone, \"available devices\",\n     then pick \"{}\" from the list.",
            crate::sound::device_name()
        )));
        for (line, notice) in reach_lines(reach) {
            let line = format!("     {}", line.replace('\n', "\n     "));
            rows.push(if notice { Row::Text(line) } else { Row::Dim(line) });
        }
    }
    rows.push(Row::Rule("meanwhile".into()));
    rows.push(Row::Dim(format!(
        "the catalog is local: {} cards, their vectors and the learned read offline.\nthis screen is not a dead end.",
        catalog.cards.len()
    )));
    rows.push(Row::Key {
        key: "b".into(),
        what: "dry run".into(),
        note: "branches show up, nothing plays".into(),
        wired: false,
    });
    rows.push(Row::Key {
        key: ":search".into(),
        what: "search a card in the catalog only".into(),
        note: String::new(),
        wired: false,
    });
    rows
}


fn rows_of(
    learned: &Learned,
    blocks: &[(Block, Vec<Door>)],
) -> (Vec<Row>, usize) {
    let mut rows = Vec::new();
    if let Some(last) = recall() {
        rows.push(Row::Rule("resume".into()));
        // the title first, the artist behind — the same everywhere
        rows.push(Row::Key {
            key: "r".into(),
            what: format!("{} — {}", last.title, last.name),
            note: format!("interrupted {}", ago(last.paused)),
            wired: true,
        });
    }

    rows.push(Row::Rule("search".into()));
    rows.push(Row::Key {
        key: ":search".into(),
        what: "an artist or a track".into(),
        note: "catalog and spotify".into(),
        wired: true,
    });
    rows.push(Row::Key {
        key: "/".into(),
        what: "filter the collection".into(),
        note: "on the right; esc clears".into(),
        wired: true,
    });
    rows.push(Row::Dim(
        "     enter starts a journey on what is chosen: the artist,\n     or the track, then the branches of its artist.".into(),
    ));

    let mut n = 0;
    for (title, block) in blocks {
        rows.push(Row::Rule(crate::wording::block(*title).to_string()));
        if *title == Block::Neglected {
            rows.push(Row::Dim(
                "     a familiarity that was high and has faded — a reminder, not a discovery."
                    .into(),
            ));
        }
        for entry in block {
            n += 1;
            rows.push(Row::Entry {
                n,
                label: entry.label.clone(),
                artist: entry.artist.clone(),
                reason: crate::wording::door(&entry.why),
                tracks: entry.preview.clone(),
            });
        }
    }
    let _ = learned;

    rows.push(Row::Rule("random".into()));
    rows.push(Row::Key {
        key: "enter".into(),
        what: "weighted draw by the comfort zone".into(),
        note: "the door that does not ask you to choose".into(),
        wired: true,
    });
    (rows, n)
}

/// Home. Renders, reads a key, and says what to start.
/// What home answers to a key.
pub enum Outcome {
    Stay,
    /// Start a journey — it replaces the one playing, if any.
    Start(Choice),
    /// Resume the whole saved journey (`r`): history, current, queue
    /// (Joel, 14/09/2026).
    Resume(LastSession),
    /// Go back to the current session screen, changing nothing.
    Back,
    /// `:generate <name>` — bring in an artist missing from the catalog, then
    /// start from them ([0016]).
    Generate(String),
    /// `ad` on the highlighted line: its discography, as a modal over home
    /// (Joel, 10/09/2026).
    Explore { slug: String, name: String },
    /// Any other `a` gesture on the highlighted line (`ag`, `ae`, `aL`): the
    /// session does it, with the same code as when listening. `slug` is
    /// missing when the artist has no card.
    Artist { key: char, slug: Option<String>, name: String },
    /// A measure on the highlighted line of the collection — `al`, `as`,
    /// `ab`, `x` — for the session to take (0032).
    Measure { slug: String, name: String, gesture: forkstify_core::frontier::ArtistGesture },
    Quit,
}

/// Home is a **session screen**, not a separate loop (Joel, 08/09/2026):
/// `q` comes back to it from listening, listening goes on underneath, and
/// `r` or esc return to the session screen. This state is what moves on
/// home between two keys.
pub struct Home {
    /// what is being typed: the only thing that moves at the bottom
    typed: String,
    said: String,
    sort: Sort,
    scope: Scope,
    /// the collection cursor: as long as it does not exist, enter keeps its
    /// usual meaning — "choose for me"
    cursor: Option<usize>,
    /// `/text` filters the collection (Joel, 08/09/2026); esc clears it.
    filter: String,
    /// The two regulars and the track under them, drawn on the first draw
    /// of the home and held from then on. A `OnceCell` rather than a field
    /// filled at construction: the home is built before the catalog is,
    /// and `draw` only has `&self` (Joel, 2026-09-30).
    regulars: std::cell::OnceCell<Regulars>,
}

impl Default for Home {
    fn default() -> Self {
        Home {
            typed: String::new(),
            said: String::new(),
            sort: Sort::Familiarity,
            scope: Scope::Liked,
            cursor: None,
            filter: String::new(),
            regulars: std::cell::OnceCell::new(),
        }
    }
}

impl Home {
    /// A measure taken: what the session said goes on the home's line, and
    /// the cursor stays on a line of what the collection now shows.
    pub fn measured(&mut self, said: String, catalog: &Catalog, learned: &Learned) {
        self.said = said;
        let left = collection(catalog, learned, self.sort, self.scope, &self.filter).len();
        self.cursor = self.cursor.and_then(|index| (left > 0).then(|| index.min(left - 1)));
    }

    /// What this launch drew for "your regulars" — the same answer every
    /// time it is asked, so what is on screen is what a digit picks.
    fn regulars(&self, catalog: &Catalog, learned: &Learned) -> &Regulars {
        self.regulars.get_or_init(|| doors::regulars_of(catalog, learned))
    }

    /// The highlighted artist of the collection — for a gesture the session
    /// aims at it from here (`:warm`, `:discography`; Joel, 23/09/2026).
    /// The slug is absent for an artist without a card.
    pub fn highlighted(&self, catalog: &Catalog, learned: &Learned) -> Option<(Option<String>, String)> {
        let index = self.cursor?;
        let listing = collection(catalog, learned, self.sort, self.scope, &self.filter);
        listing.get(index).map(|(slug, row)| (slug.clone(), row.name.clone()))
    }

    /// What home has to say after a key. The session picks it up after
    /// every gesture and shows it as a toast: **every notification is a
    /// toast** (Joel, 10/09/2026), the bottom line only carries the input
    /// and the keys.
    pub fn take_said(&mut self) -> Option<String> {
        if self.said.is_empty() {
            None
        } else {
            Some(std::mem::take(&mut self.said))
        }
    }

    /// Draw home. `bar` is the playback footer, when a session plays
    /// underneath; `live` says whether there is a session to go back to.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        catalog: &Catalog,
        learned: &Learned,
        tail: &Tail,
        comfort: Comfort,
        comfort_mode: bool,
        status: &[(String, bool)],
        bar: Option<crate::tui::Bar<'_>>,
        live: bool,
        finder: Option<crate::tui::FinderView>,
        explore: Option<&crate::explore::Explore>,
        overlay: Option<(&str, &[String], usize)>,
        toast: Option<crate::tui::Toast>,
        tui: &mut Tui,
    ) {
        let listing = collection(catalog, learned, self.sort, self.scope, &self.filter);
        let shelf: Vec<CollectionRow> = listing.iter().map(|(_, row)| row.clone()).collect();
        let carded = listing.iter().filter(|(slug, _)| slug.is_some()).count();
        let blocks = doors::doors(catalog, learned, comfort, self.regulars(catalog, learned));
        let (rows, count) = rows_of(learned, &blocks);
        let _ = tui.draw_home(&HomeView {
            status: status.to_vec(),
            census: format!(
                "local catalog — {} cards · {} ranked artists · {} discography(ies) cached",
                catalog.cards.len(),
                learned.seeded(),
                tail.known()
            ),
            rows: &rows,
            prompt: if !self.typed.is_empty() {
                self.typed.clone()
            } else if !self.filter.is_empty() {
                format!(
                    "[filter \"{}\" — {} artist(s) · ↑↓ enter · esc clears · :search <text> searches]",
                    self.filter,
                    listing.len()
                )
            } else if live {
                format!(
                    "[1-{count} to start · r back to playing · /filter · :search · enter random · c<n> · q quit]"
                )
            } else {
                format!(
                    "[1-{count} to start · r resume · /filter · :search · enter random · c<n> · q]"
                )
            },
            comfort: comfort.value(),
            comfort_mode,
            comfort_word: crate::listen::comfort_word(comfort.value()),
            collection: Some(Collection {
                rows: &shelf,
                total: listing.len(),
                carded,
                cursor: self.cursor,
                sort: self.sort.label(),
                scope: self.scope.label(),
            }),
            bar,
            finder,
            explore,
            overlay,
            toast,
        });
    }

    /// A key on home. The lists are recomputed on every key: they are
    /// small, and that is what guarantees we choose among what is shown.
    pub fn on_cmd(
        &mut self,
        cmd: Cmd,
        catalog: &Catalog,
        learned: &Learned,
        comfort: &mut Comfort,
        live: bool,
    ) -> Outcome {
        match &cmd {
            Cmd::Pending(seq) => {
                self.typed = seq.clone();
                return Outcome::Stay;
            }
            Cmd::Typing(line) => {
                self.typed = line.clone().unwrap_or_default();
                return Outcome::Stay;
            }
            Cmd::Unknown(seq) => {
                self.typed.clear();
                self.said = format!("(unknown: {seq})");
                return Outcome::Stay;
            }
            _ => {
                self.typed.clear();
                self.said.clear();
            }
        }
        let listing = collection(catalog, learned, self.sort, self.scope, &self.filter);
        let blocks = doors::doors(catalog, learned, *comfort, self.regulars(catalog, learned));
        let flat: Vec<&Door> = blocks.iter().flat_map(|(_, b)| b.iter()).collect();
        let pick = |entry: &Door| match &entry.seed {
            Choice::Artist(slug) => Choice::Artist(slug.clone()),
            Choice::Track { slug, title, uri } => Choice::Track { slug: slug.clone(), title: title.clone(), uri: uri.clone() },
        };
        match cmd {
            Cmd::Quit => Outcome::Quit,
            Cmd::Digit(n) => match flat.get(n - 1) {
                Some(entry) => Outcome::Start(pick(entry)),
                None => {
                    self.said = format!("(no entry {n})");
                    Outcome::Stay
                }
            },
            // `r` goes back to the current listening; without one, it resumes
            // the last session
            Cmd::Resume if live => Outcome::Back,
            Cmd::Resume => match recall() {
                Some(last) => Outcome::Resume(last),
                None => {
                    self.said = "(no journey to resume)".into();
                    Outcome::Stay
                }
            },
            // the collection cursor takes precedence: enter starts what is
            // under it, otherwise it keeps its usual meaning
            Cmd::Auto if self.cursor.is_some() => {
                let index = self.cursor.unwrap();
                match listing.get(index) {
                    Some((Some(slug), _)) => Outcome::Start(Choice::Artist(slug.clone())),
                    // no card: the session generates it, then starts from the
                    // artist — landing on an artist means making them a card
                    // (0016; Joel, 10/09/2026, on Kanye West)
                    Some((None, row)) => Outcome::Generate(row.name.clone()),
                    None => Outcome::Stay,
                }
            }
            // al / as / ab on the highlighted line — 0020: on home, the
            // highlighted line, or nothing. `as` takes the artist out of the
            // liked and writes it in learned/, where it overrides Spotify
            // (Joel, 09/09/2026)
            // ad: the discography of the highlighted line, if it has a card
            Cmd::Artist('d') => {
                let Some(index) = self.cursor else {
                    self.said = "(nothing highlighted — ↑↓ to choose)".into();
                    return Outcome::Stay;
                };
                match listing.get(index) {
                    Some((Some(slug), row)) => Outcome::Explore { slug: slug.clone(), name: row.name.clone() },
                    // no card: the session generates it, then opens (0016)
                    Some((None, row)) => Outcome::Artist { key: 'd', slug: None, name: row.name.clone() },
                    None => Outcome::Stay,
                }
            }
            Cmd::Artist(key) if !matches!(key, 'l' | 's' | 'x' | 'a') => {
                let Some(index) = self.cursor else {
                    self.said = "(nothing highlighted — ↑↓ to choose)".into();
                    return Outcome::Stay;
                };
                match listing.get(index) {
                    Some((slug, row)) => Outcome::Artist { key, slug: slug.clone(), name: row.name.clone() },
                    None => Outcome::Stay,
                }
            }
            // `x` — out of the liked, without the weight `as` also moves
            Cmd::Remove => {
                let Some(index) = self.cursor else {
                    self.said = "(nothing highlighted — ↑↓ to choose)".into();
                    return Outcome::Stay;
                };
                let Some((slug, row)) = listing.get(index) else { return Outcome::Stay };
                let slug = slug.clone().unwrap_or_else(|| crate::generate::slugify(&row.name));
                Outcome::Measure { slug, name: row.name.clone(), gesture: forkstify_core::frontier::ArtistGesture::Unlike }
            }
            Cmd::Artist(key @ ('l' | 's' | 'x' | 'a')) => {
                let Some(index) = self.cursor else {
                    self.said = "(nothing highlighted — ↑↓ to choose)".into();
                    return Outcome::Stay;
                };
                let Some((slug, row)) = listing.get(index) else { return Outcome::Stay };
                let slug = slug.clone().unwrap_or_else(|| crate::generate::slugify(&row.name));
                let gesture = match key {
                    'l' => forkstify_core::frontier::ArtistGesture::Like,
                    's' => forkstify_core::frontier::ArtistGesture::Skip,
                    'a' => forkstify_core::frontier::ArtistGesture::Add,
                    _ => forkstify_core::frontier::ArtistGesture::Exclude,
                };
                Outcome::Measure { slug, name: row.name.clone(), gesture }
            }
            // enter, nothing highlighted: "choose for me" — a draw over
            // every door on the page, weighted by the dial: the familiar
            // in the cocoon, the unknown wide open (ecran-d-accueil.md).
            // It took the first line until 11/09/2026 (Joel: "c'est faux").
            Cmd::Auto => match doors::draw(&flat, catalog, learned, *comfort, &mut rand::thread_rng()) {
                Some(entry) => Outcome::Start(pick(entry)),
                None => Outcome::Stay,
            },
            // `/` filters the collection; searching is `:search`
            Cmd::Search(query) => {
                self.filter = query.trim().to_string();
                self.cursor = if self.filter.is_empty() { None } else { Some(0) };
                Outcome::Stay
            }
            Cmd::Comfort(n) => {
                *comfort = Comfort::new(n);
                self.said = format!("comfort {n} — {}", crate::listen::comfort_word(n));
                Outcome::Stay
            }
            Cmd::Up => {
                let here = self.cursor.unwrap_or(0);
                self.cursor = Some(here.saturating_sub(1));
                Outcome::Stay
            }
            Cmd::Down => {
                let here = self.cursor.map_or(0, |i| i + 1);
                self.cursor = Some(here.min(listing.len().saturating_sub(1)));
                Outcome::Stay
            }
            // both ends, as in vim
            Cmd::Top => {
                self.cursor = Some(0);
                Outcome::Stay
            }
            Cmd::Bottom => {
                self.cursor = Some(listing.len().saturating_sub(1));
                Outcome::Stay
            }
            // esc clears the filter, then gives up the cursor; with neither,
            // it gives back the session screen
            Cmd::Escape if !self.filter.is_empty() => {
                self.filter.clear();
                self.cursor = None;
                Outcome::Stay
            }
            Cmd::Escape if self.cursor.is_some() => {
                self.cursor = None;
                Outcome::Stay
            }
            Cmd::Escape if live => Outcome::Back,
            Cmd::Sort => {
                self.sort = self.sort.next();
                Outcome::Stay
            }
            Cmd::Filter => {
                self.scope = self.scope.next();
                self.cursor = None;
                Outcome::Stay
            }
            _ => Outcome::Stay,
        }
    }
}

/// What the terminal says of the phone's reach while it waits (0083),
/// each line with whether it stands out. Nothing seen yet: the plain
/// help, the firewall named as one possible reason.
pub fn reach_lines(reach: Option<&forkstify_core::reach::Reach>) -> Vec<(String, bool)> {
    use forkstify_core::reach::{Firewall, Reach};
    let port = crate::sound::DISCOVERY_PORT;
    match reach {
        None => vec![
            ("… waiting for the phone".into(), true),
            (format!("not in the list? same wi-fi as this computer? a firewall may also drop the phone: allow tcp port {port} from the local network."), false),
        ],
        Some(Reach::Seen { from }) => vec![(format!("… a device is looking ({from}) — waiting for it to connect"), true)],
        Some(Reach::Reached { from }) => vec![(format!("✓ your phone sees this computer ({from}) — pick \"{}\" in the list", crate::sound::device_name()), true)],
        Some(Reach::Blocked { from, firewall, command }) => {
            let which = match firewall {
                Firewall::Ufw => "ufw, this computer's firewall,",
                Firewall::Firewalld => "firewalld, this computer's firewall,",
                Firewall::Unknown => "something on this computer",
            };
            let mut lines = vec![(format!("⏹ a device ({from}) found forkstify but cannot reach it: {which} turns it away."), true)];
            lines.push(match command {
                Some(command) => (format!("let the local network in, once, in a terminal:\n{command}"), false),
                None => (format!("let tcp port {port} in from the local network, in your firewall."), false),
            });
            lines
        }
    }
}

/// The discovery loop, shown while the not-connected screen waits; the
/// phone's reach told as it goes.
pub fn ask_phone(tell: impl FnMut(forkstify_core::reach::Reach)) -> Result<String, String> {
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|e| e.to_string())?;
    rt.block_on(crate::sound::discover_watched(tell)).map_err(|e| e.to_string())
}

pub fn reader() -> tokio::sync::mpsc::UnboundedReceiver<Cmd> {
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel::<Cmd>();
    keys::spawn_reader(tx);
    rx
}

/// "2 days ago", from the moment a journey was kept (0061).
fn ago(paused: Option<i64>) -> String {
    let Some(paused) = paused else { return "a while ago".into() };
    let minutes = (forkstify_core::journey::now() - paused).max(0) / 60;
    match minutes {
        0 => "just now".into(),
        1..=59 => format!("{minutes} min ago"),
        60..=1439 => format!("{} h ago", minutes / 60),
        1440..=2879 => "yesterday".into(),
        _ => format!("{} days ago", minutes / 1440),
    }
}

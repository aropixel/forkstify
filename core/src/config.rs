//! User configuration, read from `$XDG_CONFIG_HOME/forkstify/config.toml`
//! (or `~/.config/forkstify/config.toml`). Missing file or fields fall back
//! to defaults; a commented default file is written on first run so the
//! options are discoverable.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::{Arc, RwLock};

#[derive(Deserialize, Default)]
pub struct Config {
    #[serde(default)]
    pub playback: Playback,
    #[serde(default)]
    pub journey: Journey,
    #[serde(default, alias = "catalogue")]
    pub catalog: Catalogue,
    /// Every number the engine and the learned layer reason with — the
    /// dials behind the dial ([0023](../docs/decisions/0023-engine-numbers-are-tunable.md)).
    #[serde(default)]
    pub tuning: Tuning,
    /// The desktop app's own settings (0058): its language.
    #[serde(default)]
    pub interface: Interface,
    /// Where MusicBrainz is read (0091, 0093).
    #[serde(default)]
    pub musicbrainz: MusicBrainz,
}

/// `[musicbrainz]`: the address of the hub's MusicBrainz files (0093 §4).
#[derive(Deserialize, Default)]
pub struct MusicBrainz {
    /// Empty = the profile's hub's `/mb/`, else forkstify's hub's;
    /// `off` = no MusicBrainz at all: no card drafted (0096, 5).
    #[serde(default)]
    pub files: String,
}

/// `[interface]`: what only the desktop app reads.
#[derive(Deserialize, Default)]
pub struct Interface {
    /// `en` (the default, the words the code is written in) or `fr`.
    #[serde(default)]
    pub language: String,
}

/// The app's languages (0058): English, the original, then translations.
pub const LANGUAGES: &[&str] = &["en", "fr"];

/// The language the app speaks for this profile: `en` when unset or unknown.
pub fn language() -> String {
    let asked = Config::load().interface.language;
    if LANGUAGES.contains(&asked.as_str()) { asked } else { "en".to_string() }
}

/// Write `[interface] language`, as `[catalog]` is written: the file's
/// comments stay.
pub fn set_language(code: &str) -> Result<(), String> {
    if !LANGUAGES.contains(&code) {
        return Err(format!("no such language: {code}"));
    }
    let _ = Config::load();
    let text = std::fs::read_to_string(path()).unwrap_or_default();
    write(set_line(&text, &["[interface]"], "language", format!("language = \"{code}\"")))
}

/// The engine's numbers, all of them, so "taking back the algorithm" goes
/// down to its coefficients: what a like weighs, how long a track or an
/// artist steps back after playing, how far the adventurous branch may
/// leap. The defaults are the values the code shipped with; the section
/// `[tuning]` of the configuration overrides any of them. Read through
/// [`tuning()`]: the file is loaded at start, and the values move only
/// when the engine page applies new ones ([0051](../docs/decisions/0051-the-engine-page-applies-at-once.md)).
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default)]
pub struct Tuning {
    // --- the cooldowns (0012 §2) ---
    /// A track played today keeps this share of its weight.
    pub track_cooldown_floor: f32,
    /// In days: how long the track takes to get half of the rest back.
    pub track_cooldown_half_life: f32,
    /// An artist heard today keeps this share of their pull as a branch head.
    pub artist_cooldown_floor: f32,
    /// In days: how long the artist takes to get half of the rest back.
    pub artist_cooldown_half_life: f32,

    // --- the taste (0018): al / as, tl / ts ---
    /// "less often" multiplies the artist's weight by this.
    pub less_often: f32,
    /// "more often" multiplies it by this; 0 = the mirror of `less_often`
    /// (1 / less_often), so one gesture undoes the other.
    pub more_often: f32,
    /// The artist's weight never goes under this…
    pub weight_floor: f32,
    /// …nor over this: one key cannot run away.
    pub weight_ceiling: f32,

    // --- the familiarity (0001, 0014) ---
    /// Plays (decayed) at which familiarity reaches one half.
    pub plays_reference: f64,
    /// In days: the half-life of the play counters (0014: six months).
    pub plays_half_life: f64,

    // --- the reservoir (0012 §1) ---
    /// A top's weight: the norm the others are read against.
    pub top_weight: f32,
    /// A liked track's weight at comfort 5…
    pub liked_weight_cocoon: f32,
    /// …and at comfort 0; in between, the dial slides from one to the other.
    pub liked_weight_open: f32,
    /// A door's weight on its own.
    pub door_weight: f32,
    /// What a door is multiplied by when the branch heads its way.
    pub door_bonus: f32,
    /// One track of the long tail, before the dial and the familiarity
    /// scale it down.
    pub tail_weight: f32,

    // --- where the journey stands ---
    /// In artists: how far back the "stay in the universe" branch has to
    /// look for a played artist to count half as much as the last one.
    pub universe_half_life: f32,

    // --- the home's regulars ---
    /// How many of the most familiar artists "your regulars" draws its two
    /// from. Wide enough for a surprise, narrow enough that they really
    /// are regulars — raise it for more variety, lower it to keep the very
    /// closest (Joel, 2026-09-30: it was always the same two).
    pub regulars_pool: f32,

    // --- the app's home doors (0061) ---
    /// From this familiarity (0 to 1), an artist counts as known well: the
    /// place "far from your habits" counts its links from.
    pub far_known: f32,
    /// Under this familiarity (0 to 1), an artist is little known: what
    /// "far from your habits" may propose.
    pub far_little: f32,
    /// In links: how far from an artist known well "far from your habits"
    /// still looks.
    pub far_hops: f32,
    /// In days: how long an artist added stays "new in my catalog".
    pub new_days: f32,

    // --- the journey by album (0063) ---
    /// The share of an album's tracks that must play to their end for it
    /// to count as listened to whole.
    pub album_heard_share: f32,
    /// What an album listened to today keeps of its weight at the fork…
    pub album_cooldown_floor: f32,
    /// …and the half-life, in days, it gets the rest back with.
    pub album_cooldown_half_life: f32,
    /// What a liked album is multiplied by at the fork.
    pub album_liked_weight: f32,

    // --- the artists to discover (0053, 0054) ---
    /// What an artist "to discover" (a card nobody added nor excluded) is
    /// multiplied by when the engine draws — at comfort 5…
    pub discover_weight_cocoon: f32,
    /// …and at comfort 0.
    pub discover_weight_open: f32,

    // --- a journey framed by a patch (0073) ---
    /// The chance that an artist's place in a branch goes to one from
    /// outside the patch — at comfort 5…
    pub patch_outside_cocoon: f32,
    /// …and at comfort 0; never above 0.5, whatever is written.
    pub patch_outside_open: f32,
    /// In links: how far from the patch artist before it one from outside
    /// may be.
    pub patch_outside_hops: f32,

    // --- the adventurous leap (cosine in the vector space) ---
    /// Under this closeness, no leap outside the graph — at comfort 5…
    pub leap_floor_cocoon: f32,
    /// …and at comfort 0.
    pub leap_floor_open: f32,
    /// Above this closeness, a leap needs no shared genre tag — at comfort 5…
    pub leap_trust_cocoon: f32,
    /// …and at comfort 0.
    pub leap_trust_open: f32,

    // --- the Spotify match of the discographies (0028 §6) ---
    /// In days: how long an artist's match with Spotify is kept before it
    /// is made again — Spotify's terms forbid keeping its content for good.
    pub spotify_match_days: f32,
    /// In seconds: the pause between two artists the background warm-up
    /// prepares — under the shared client id's pace (about one call every
    /// 20 s, a match being two to five).
    pub warm_pause_seconds: f32,
}

impl Default for Tuning {
    fn default() -> Self {
        Tuning {
            track_cooldown_floor: 0.1,
            track_cooldown_half_life: 7.0,
            artist_cooldown_floor: 0.3,
            artist_cooldown_half_life: 4.0,
            less_often: 0.7,
            more_often: 0.0,
            weight_floor: 0.1,
            weight_ceiling: 3.0,
            plays_reference: 5.0,
            plays_half_life: 182.5,
            top_weight: 1.0,
            liked_weight_cocoon: 10.0,
            liked_weight_open: 2.0,
            door_weight: 0.4,
            door_bonus: 2.5,
            tail_weight: 0.25,
            universe_half_life: 5.0,
            regulars_pool: 12.0,
            far_known: 0.6,
            far_little: 0.2,
            far_hops: 3.0,
            new_days: 30.0,
            album_heard_share: 0.6,
            album_cooldown_floor: 0.05,
            album_cooldown_half_life: 30.0,
            album_liked_weight: 2.0,
            discover_weight_cocoon: 0.5,
            discover_weight_open: 1.0,
            patch_outside_cocoon: 0.10,
            patch_outside_open: 0.35,
            patch_outside_hops: 1.0,
            leap_floor_cocoon: 0.80,
            leap_floor_open: 0.60,
            leap_trust_cocoon: 0.86,
            leap_trust_open: 0.70,
            spotify_match_days: 30.0,
            warm_pause_seconds: 120.0,
        }
    }
}

impl Tuning {
    /// The value of "more often" as the engine uses it: the mirror of
    /// "less often" unless the file says otherwise.
    pub fn more_often(&self) -> f32 {
        if self.more_often > 0.0 { self.more_often } else { 1.0 / self.less_often }
    }

    /// A number out of its range would not make the engine explainable,
    /// it would make it absurd (a negative weight, a share above one).
    /// Each odd value is said and put back to its default — the others
    /// stay as written.
    fn sane(self) -> Tuning {
        self.checked(true)
    }

    /// The same, said or not: the settings' page checks a value before
    /// writing it, and says nothing on the terminal.
    fn checked(mut self, say: bool) -> Tuning {
        let default = Tuning::default();
        macro_rules! check {
            ($field:ident, $ok:expr, $range:literal) => {
                let value = self.$field;
                if !$ok(value) {
                    if say { eprintln!(
                        "config: tuning.{} = {} is out of range ({}), using {}",
                        stringify!($field), value, $range, default.$field
                    ); }
                    self.$field = default.$field;
                }
            };
        }
        let share = |v: f32| v.is_finite() && (0.0..=1.0).contains(&v);
        let days = |v: f32| v.is_finite() && v > 0.0;
        let days64 = |v: f64| v.is_finite() && v > 0.0;
        let weight = |v: f32| v.is_finite() && v > 0.0;
        let cosine = |v: f32| v.is_finite() && (-1.0..=1.0).contains(&v);
        check!(track_cooldown_floor, share, "0 to 1");
        check!(track_cooldown_half_life, days, "days, above 0");
        check!(artist_cooldown_floor, share, "0 to 1");
        check!(artist_cooldown_half_life, days, "days, above 0");
        check!(less_often, |v: f32| v.is_finite() && v > 0.0 && v <= 1.0, "above 0, up to 1");
        check!(more_often, |v: f32| v.is_finite() && (v == 0.0 || v >= 1.0), "0, or 1 and above");
        check!(weight_floor, weight, "above 0");
        check!(weight_ceiling, weight, "above 0");
        check!(plays_reference, days64, "above 0");
        check!(plays_half_life, days64, "days, above 0");
        check!(top_weight, weight, "above 0");
        check!(liked_weight_cocoon, weight, "above 0");
        check!(liked_weight_open, weight, "above 0");
        check!(door_weight, weight, "above 0");
        check!(door_bonus, weight, "above 0");
        check!(tail_weight, weight, "above 0");
        check!(universe_half_life, days, "artists, above 0");
        check!(regulars_pool, |v: f32| v.is_finite() && v >= 2.0, "artists, 2 and above");
        check!(far_known, share, "0 to 1");
        check!(far_little, share, "0 to 1");
        check!(far_hops, |v: f32| v.is_finite() && v >= 1.0, "links, 1 and above");
        check!(new_days, days, "days, above 0");
        check!(album_heard_share, |v: f32| v.is_finite() && v > 0.0 && v <= 1.0, "above 0, up to 1");
        check!(album_cooldown_floor, share, "0 to 1");
        check!(album_cooldown_half_life, days, "days, above 0");
        check!(album_liked_weight, |v: f32| v.is_finite() && v >= 1.0, "1 and above");
        check!(discover_weight_cocoon, |v: f32| v.is_finite() && v >= 0.0, "0 and above");
        check!(discover_weight_open, |v: f32| v.is_finite() && v >= 0.0, "0 and above");
        check!(patch_outside_cocoon, |v: f32| v.is_finite() && (0.0..=0.5).contains(&v), "0 to 0.5");
        check!(patch_outside_open, |v: f32| v.is_finite() && (0.0..=0.5).contains(&v), "0 to 0.5");
        check!(patch_outside_hops, |v: f32| v.is_finite() && v >= 1.0, "links, 1 and above");
        check!(leap_floor_cocoon, cosine, "-1 to 1");
        check!(leap_floor_open, cosine, "-1 to 1");
        check!(leap_trust_cocoon, cosine, "-1 to 1");
        check!(leap_trust_open, cosine, "-1 to 1");
        check!(spotify_match_days, |v: f32| v.is_finite() && v >= 1.0, "days, 1 and above");
        check!(warm_pause_seconds, |v: f32| v.is_finite() && v >= 20.0, "seconds, 20 and above");
        if self.weight_floor > self.weight_ceiling {
            if say {
                eprintln!("config: tuning.weight_floor is above weight_ceiling, using the defaults for both");
            }
            self.weight_floor = default.weight_floor;
            self.weight_ceiling = default.weight_ceiling;
        }
        self
    }
}

static TUNING: RwLock<Option<Arc<Tuning>>> = RwLock::new(None);

/// The numbers in force: those of the configuration once it is loaded,
/// the defaults before that (and in the tests, which load nothing), and
/// those the engine page applied since (0051).
pub fn tuning() -> Arc<Tuning> {
    if let Some(t) = TUNING.read().unwrap_or_else(|e| e.into_inner()).as_ref() {
        return t.clone();
    }
    TUNING.write().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(|| Arc::new(Tuning::default())).clone()
}

/// Put numbers in force at once: the next draw, the next cooldown, the
/// next gesture use them (0051).
fn put_in_force(tuning: Tuning) {
    *TUNING.write().unwrap_or_else(|e| e.into_inner()) = Some(Arc::new(tuning));
}

#[derive(Deserialize)]
pub struct Catalogue {
    /// The active catalog: a clone of the reference repository, or of its
    /// fork ([0004](../docs/decisions/0004-two-repositories-targetable-catalog.md):
    /// importing is cloning). Empty = `~/Work/forkstify-catalog`.
    #[serde(default)]
    pub path: String,
    /// Where the catalog is kept (0037, 0045): `git` (the default) or
    /// `hub`.
    #[serde(default)]
    pub store: String,
    /// The hub's address, with the hub store.
    #[serde(default)]
    pub hub: String,
}

impl Default for Catalogue {
    fn default() -> Self {
        Catalogue { path: String::new(), store: String::new(), hub: String::new() }
    }
}

#[derive(Deserialize)]
pub struct Journey {
    /// Comfort zone (0001): 5 = cocoon, 0 = exploration. Set at opening,
    /// adjustable in the journey with `:comfort`.
    #[serde(default = "three")]
    pub comfort: u8,
}

fn three() -> u8 {
    3
}

impl Default for Journey {
    fn default() -> Self {
        Journey { comfort: three() }
    }
}

#[derive(Deserialize)]
pub struct Playback {
    /// Prefer studio versions over live ones when resolving a title.
    #[serde(default = "yes")]
    pub prefer_studio: bool,
}

fn yes() -> bool {
    true
}

impl Default for Playback {
    fn default() -> Self {
        Playback { prefer_studio: yes() }
    }
}

const TEMPLATE: &str = "\
# forkstify — configuration

[playback]
# Prefer studio versions over live ones when resolving a track.
prefer_studio = true

[journey]
# Comfort zone, from 0 to 5: 5 = cocoon (stay with what you know),
# 0 = exploration (head for what you don't). Adjustable while listening
# with c or :comfort 4. This is the value for the first ever run: once you
# change it, forkstify remembers your last choice from one launch to the next.
comfort = 3

[catalog]
# The active catalog: a clone of the reference repository, or of your fork
# of it. Empty = ~/Work/forkstify-catalog. The command-line argument
# overrides it.
# path = \"/home/me/Work/forkstify-catalog\"
# Where it is kept: \"git\" (the default) or \"hub\", an account on a
# forkstify hub at the address below — `forkstify hub sign-in`
# writes both.
# store = \"git\"
# hub = \"https://…\"

[musicbrainz]
# Where MusicBrainz is read — forkstify never calls its API: the static
# files a forkstify hub serves, built from its dump. Empty = your hub's
# /mb/ with the hub store, else https://hub.forkstify.app/mb/. \"off\" =
# no MusicBrainz: no card nor discography is made.
# files = \"https://…/mb/\"

[tuning]
# Every number the engine reasons with. Taking back the algorithm goes
# down to here: change one, relaunch, and the journey follows. The values
# below are the defaults — a line you remove falls back to it.
# Each one is explained, with its default, in docs/tuning.md of the
# forkstify repository.

# The cooldowns. A track played today keeps track_cooldown_floor of its
# weight in the draw and gets the rest back with a half-life in days: at
# 0.1 and 7, a week later it is at 55 %, a month later at 94 %. An artist
# heard today steps back the same way as a branch head.
track_cooldown_floor = 0.1
track_cooldown_half_life = 7.0
artist_cooldown_floor = 0.3
artist_cooldown_half_life = 4.0

# The taste. as / ts \"less often\" multiplies the artist's weight by
# less_often, al / tl \"more often\" by more_often (0 = 1 / less_often, so
# one gesture undoes the other). The weight stays between floor and
# ceiling: a key discourages or favours, it never forbids.
less_often = 0.7
more_often = 0
weight_floor = 0.1
weight_ceiling = 3.0

# The familiarity. Plays decay with a half-life in days (six months), and
# familiarity reaches one half at plays_reference decayed plays.
plays_reference = 5.0
plays_half_life = 182.5

# The reservoir of an artist: each source's weight in the draw. A top is
# the norm. A liked track weighs liked_weight_cocoon at comfort 5 and
# liked_weight_open at comfort 0. A door weighs door_weight, times
# door_bonus when the branch heads its way. A track of the long tail
# weighs tail_weight, scaled down by the dial and by how familiar the
# artist is.
top_weight = 1.0
liked_weight_cocoon = 10.0
liked_weight_open = 2.0
door_weight = 0.4
door_bonus = 2.5
tail_weight = 0.25

# Where the journey stands. The \"stay in the universe\" branch follows the
# drift: an artist played universe_half_life artists ago counts half as
# much as the last one. Very large = the whole journey weighs the same, as
# it did before.
universe_half_life = 5.0

# The home's \"your regulars\": the two doors are drawn, at each launch,
# among the regulars_pool most familiar artists, weighted by familiarity.
# Raise it for more surprise, lower it to keep the very closest. 2 = the
# two most familiar, every time.
regulars_pool = 12.0

# The artists to discover (0053, 0054): the cards you neither added nor
# excluded — the reference's new ones among them. When the engine draws
# a branch or its next artist, one of them is multiplied by this: 1 =
# like any other, 0.5 = half as often, 0 = never. It slides from its
# cocoon value (comfort 5) to its open value (comfort 0), on top of the
# lean towards the unknown that comfort already gives.
discover_weight_cocoon = 0.5
discover_weight_open = 1.0

# Listening to a patch (0073): in every branch, each artist's place may
# go to an artist from outside the patch, tied to the patch artist just
# before it, so that one never feels shut in. The chance slides from its
# cocoon value (comfort 5) to its open value (comfort 0), never above
# 0.5; patch_outside_hops says how many links away one may be.
patch_outside_cocoon = 0.10
patch_outside_open = 0.35
patch_outside_hops = 1.0

# The adventurous leap, in closeness (cosine) in the vector space. Under
# the floor, no leap outside the graph; above the trust, a leap needs no
# shared genre tag. Each slides from its cocoon value (comfort 5) to its
# open value (comfort 0).
leap_floor_cocoon = 0.80
leap_floor_open = 0.60
leap_trust_cocoon = 0.86
leap_trust_open = 0.70

# What plays an artist's discography is matched with Spotify on this
# machine, then kept spotify_match_days days and matched again the next
# time the artist is needed — Spotify's terms forbid keeping it for good.
spotify_match_days = 30.0

# In the background, while forkstify runs, the discographies of the artists
# you listened to are matched ahead — the most familiar first — one artist,
# then warm_pause_seconds of rest, and never while the player itself is
# asking Spotify. Higher = gentler on the shared client id.
warm_pause_seconds = 120.0
";

/// The active profile's configuration (0034).
fn path() -> PathBuf {
    crate::profile::config_dir().join("config.toml")
}

impl Config {
    pub fn load() -> Config {
        let file = path();
        let mut config = match std::fs::read_to_string(&file) {
            Ok(text) => toml::from_str(&text).unwrap_or_else(|e| {
                eprintln!("config unreadable ({e}), using defaults");
                Config::default()
            }),
            Err(_) => {
                // first run: drop a commented default so it's discoverable
                if let Some(dir) = file.parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                let _ = std::fs::write(&file, TEMPLATE);
                Config::default()
            }
        };
        config.tuning = config.tuning.sane();
        // the engine reads its numbers from here on; the first load of the
        // process wins, and every load reads the same file — only the
        // engine page moves them afterwards (0051)
        TUNING.write().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(|| Arc::new(config.tuning.clone()));
        config
    }
}

/// Where the setup clones the active profile's catalog (0034):
/// `$XDG_DATA_HOME/forkstify/profiles/<name>/catalog`.
pub fn default_catalog_dir() -> PathBuf {
    crate::profile::data_dir().join("catalog")
}

/// Write `[catalog] path` into the configuration file, textually: the
/// file is the user's, its comments stay. A `path =` line of the section,
/// commented or not, is replaced; otherwise one is added under the header.
pub fn set_catalog_path(dir: &std::path::Path) -> Result<(), String> {
    set_catalog_key("path", &dir.display().to_string())
}

/// Write one key of `[catalog]` the same way: `path`, `store`, `hub`.
pub fn set_catalog_key(key: &str, value: &str) -> Result<(), String> {
    let _ = Config::load();
    let line = format!("{key} = \"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""));
    let text = std::fs::read_to_string(path()).unwrap_or_default();
    write(set_line(&text, &["[catalog]", "[catalogue]"], key, line))
}

/// The numbers the file holds now, checked as at launch — what the
/// settings' page shows; `tuning()` holds those in force.
pub fn tuning_on_disk() -> Tuning {
    let text = std::fs::read_to_string(path()).unwrap_or_default();
    toml::from_str::<Config>(&text).map(|c| c.tuning.checked(false)).unwrap_or_default()
}

/// Write numbers of `[tuning]` (the settings' page), each line in place,
/// the file's comments kept. Refused whole when a name is unknown or a
/// value out of its range: nothing absurd is written. Once written, the
/// file's numbers are put in force at once (0051).
pub fn set_tuning(values: &[(String, f64)]) -> Result<(), String> {
    let _ = Config::load();
    let mut text = std::fs::read_to_string(path()).unwrap_or_default();
    let mut table = toml::from_str::<toml::Table>(&text).map_err(|e| format!("config unreadable ({e})"))?;
    let section = table.entry("tuning").or_insert_with(|| toml::Value::Table(toml::Table::new()));
    let toml::Value::Table(section) = section else { return Err("config: [tuning] is not a section".to_string()) };
    let known = toml::Value::try_from(Tuning::default()).map_err(|e| e.to_string())?;
    for (key, value) in values {
        if known.get(key).is_none() {
            return Err(format!("no such setting: {key}"));
        }
        section.insert(key.clone(), toml::Value::Float(*value));
    }
    let tuning: Tuning = toml::Value::Table(section.clone()).try_into().map_err(|e: toml::de::Error| e.to_string())?;
    if tuning.clone().checked(false) != tuning {
        return Err("a value is out of its range".to_string());
    }
    for (key, value) in values {
        let mut shown = format!("{value}");
        if !shown.contains(['.', 'e', 'i', 'N']) {
            shown.push_str(".0");
        }
        text = set_line(&text, &["[tuning]"], key, format!("{key} = {shown}"));
    }
    write(text)?;
    put_in_force(tuning_on_disk());
    Ok(())
}

fn write(text: String) -> Result<(), String> {
    let file = path();
    if let Some(parent) = file.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::write(&file, text).map_err(|e| format!("config not written ({e})"))
}

/// The file with `key`'s line of one of `sections` replaced — commented
/// or not — or added at the section's end, the section made if missing.
fn set_line(text: &str, sections: &[&str], key: &str, line: String) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut in_section = false;
    let mut written = false;
    for row in text.lines() {
        let trimmed = row.trim();
        if trimmed.starts_with('[') {
            if in_section && !written {
                out.push(line.clone());
                written = true;
            }
            in_section = sections.contains(&trimmed);
        } else if in_section && !written && is_key(trimmed.trim_start_matches('#').trim_start(), key) {
            out.push(line.clone());
            written = true;
            continue;
        }
        out.push(row.to_string());
    }
    if !written {
        if !in_section {
            out.push(String::new());
            out.push(sections[0].to_string());
        }
        out.push(line);
    }
    let mut joined = out.join("\n");
    joined.push('\n');
    joined
}

/// `path = …` or `path=…`, not `paths`.
fn is_key(line: &str, key: &str) -> bool {
    line.strip_prefix(key).is_some_and(|rest| rest.trim_start().starts_with('='))
}

/// Where the active profile's tokens and state live (0034):
/// `$XDG_STATE_HOME/forkstify/profiles/<name>`. They sat in `target/` once,
/// relative to the directory the binary was launched from — which a launch
/// from the desktop's bar does not have (0021).
pub fn state_dir() -> PathBuf {
    crate::profile::state_dir()
}

/// The comfort to open with: the last one chosen, if forkstify remembers
/// one, else the config default. The state file wins so an adjustment made
/// while listening survives the next launch (Joel, 14/09/2026).
pub fn comfort_at_start() -> u8 {
    let default = Config::load().journey.comfort;
    std::fs::read_to_string(state_dir().join("comfort"))
        .ok()
        .and_then(|s| s.trim().parse::<u8>().ok())
        .filter(|n| *n <= 5)
        .unwrap_or(default)
}

/// Remember the comfort just chosen, so the next launch opens on it.
pub fn remember_comfort(value: u8) {
    let _ = std::fs::write(state_dir().join("comfort"), value.to_string());
}

/// A state file, taken over from its old place under `target/` the first
/// time — so nobody has to authorize Spotify again after the move.
pub fn state_file(name: &str, legacy: &str) -> PathBuf {
    let path = state_dir().join(name);
    if !path.exists() {
        if let Ok(bytes) = std::fs::read(legacy) {
            let _ = std::fs::write(&path, bytes);
        }
    }
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0023: a `[tuning]` line overrides one number and leaves the others
    /// at their default; a missing section is the defaults entire.
    #[test]
    fn a_tuning_line_overrides_one_number() {
        let config: Config = toml::from_str("[tuning]\nless_often = 0.5\ndoor_bonus = 4\n").unwrap();
        assert_eq!(config.tuning.less_often, 0.5);
        assert_eq!(config.tuning.door_bonus, 4.0);
        assert_eq!(config.tuning.track_cooldown_floor, Tuning::default().track_cooldown_floor);
        assert_eq!(config.tuning.more_often(), 2.0, "the mirror of less_often");
        let bare: Config = toml::from_str("[journey]\ncomfort = 4\n").unwrap();
        assert_eq!(bare.tuning, Tuning::default());
    }

    /// An absurd number is put back to its default, the others stay.
    #[test]
    fn an_absurd_number_falls_back_alone() {
        let tuning = Tuning { track_cooldown_floor: 3.0, top_weight: 2.0, ..Tuning::default() }.sane();
        assert_eq!(tuning.track_cooldown_floor, Tuning::default().track_cooldown_floor);
        assert_eq!(tuning.top_weight, 2.0);
        let tuning = Tuning { more_often: 1.5, ..Tuning::default() }.sane();
        assert_eq!(tuning.more_often(), 1.5, "a value of its own is kept");
    }

    /// A line is replaced where it stands, commented or not, in its own
    /// section only; a missing one is added at the section's end.
    #[test]
    fn a_line_is_set_in_its_section() {
        let text = "# head\n[catalog]\n# path = \"x\"\n\n[tuning]\n# the cooldowns\nless_often = 0.7\ntop_weight = 1.0\n";
        let set = set_line(text, &["[tuning]"], "less_often", "less_often = 0.5".to_string());
        assert_eq!(set, "# head\n[catalog]\n# path = \"x\"\n\n[tuning]\n# the cooldowns\nless_often = 0.5\ntop_weight = 1.0\n");
        let added = set_line(text, &["[tuning]"], "tail_weight", "tail_weight = 0.3".to_string());
        assert!(added.ends_with("top_weight = 1.0\ntail_weight = 0.3\n"));
        let path = set_line(text, &["[catalog]"], "path", "path = \"y\"".to_string());
        assert!(path.contains("[catalog]\npath = \"y\"\n"));
    }
}

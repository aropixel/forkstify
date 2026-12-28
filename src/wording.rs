//! The terminal's words for what the core says (0033 §4): a notice is a
//! code and its parameters; here is how the terminal puts it, in English,
//! one line per entry.
use forkstify_core::notice::{Notice, Short, Skip, Skipped};
use forkstify_core::doors::{Block, Why};
use forkstify_core::frontier::CatalogGesture;
use forkstify_core::reason::Reason;

/// The words for a link type — the catalog keeps the type, the terminal
/// says it.
const LABELS: [(&str, &str); 8] = [
    (forkstify_core::catalog::MINE, "your link"),
    ("member", "shared members"),
    ("collab", "collaboration"),
    ("similar", "similar"),
    ("family", "family ties"),
    ("scene", "same scene"),
    ("influence", "influence"),
    (forkstify_core::catalog::AUDIENCE, "same listeners"),
];

/// A link type in words.
pub fn label(kind: &str) -> &str {
    LABELS.iter().find(|(k, _)| *k == kind).map(|(_, l)| *l).unwrap_or(kind)
}

/// A search result's glyph and note.
pub fn found(note: &forkstify_core::search::Note) -> (char, String) {
    use forkstify_core::search::Note;
    match note {
        Note::Card { links, tops } => ('♪', format!("{links} links · {tops} tops")),
        Note::Known { liked, plays } => {
            let played = match plays {
                Some(n) => format!("{n} play{}", if *n > 1 { "s" } else { "" }),
                None => "never played".to_string(),
            };
            if *liked {
                ('♥', format!("♥ liked · {played}"))
            } else {
                ('♪', played)
            }
        }
        Note::Spotify { album, year, duration_ms, carded } => {
            let mut note: Vec<String> = Vec::new();
            if !album.is_empty() {
                note.push(album.clone());
            }
            if !year.is_empty() {
                note.push(year.clone());
            }
            if *duration_ms > 0 {
                let secs = duration_ms / 1000;
                note.push(format!("{}:{:02}", secs / 60, secs % 60));
            }
            note.push(if *carded { "branches next" } else { "⏎ generates the card" }.to_string());
            ('~', note.join(" · "))
        }
    }
}

/// A block of the home, as its rule says it.
pub fn block(block: Block) -> &'static str {
    match block {
        Block::Regulars => "your regulars",
        Block::NeverPlayed => "never played",
        Block::Neglected => "neglected",
    }
}

/// Why a door of the home is there.
pub fn door(why: &Why) -> String {
    match why {
        Why::Familiarity(f) => format!("familiarity {:.0}%", f * 100.0),
        Why::TrackSeed { artist } => format!("a track, not an artist: it plays, then the branches fork from {artist}"),
        Why::NeverPlayed => "in the catalog, never played".to_string(),
        Why::Neglected { months } => format!("last played {months} months ago"),
        // the app's doors (0061): the terminal does not show them, but the
        // words are the same
        Why::Far { hops: 1, from } => format!("little known, one link from {from}"),
        Why::Far { hops, from } => format!("little known, {hops} links from {from}"),
        Why::Added { days: 0 } => "added today".to_string(),
        Why::Added { days } => format!("added {days} days ago"),
        Why::ToDiscover => "nobody decided on it yet".to_string(),
    }
}

/// A reason, in one sentence (the project's rule).
pub fn reason(reason: &Reason) -> String {
    let tags = |shared: &[String]| {
        if shared.is_empty() {
            String::new()
        } else {
            format!(" · shared tags: {}", shared.join(", "))
        }
    };
    let note = |note: &Option<String>| note.as_ref().map(|n| format!(" — {n}")).unwrap_or_default();
    match reason {
        // a patch's link with no type says only where it comes from
        Reason::Link { kind, note: n, shared_tags, patch: Some(p) } if kind == forkstify_core::patch::KIND => {
            format!("via the patch {p}{}{}", note(n), tags(shared_tags))
        }
        Reason::Link { kind, note: n, shared_tags, patch } => {
            let via = patch.as_ref().map(|p| format!(" · via the patch {p}")).unwrap_or_default();
            format!("{}{}{}{via}", label(kind), note(n), tags(shared_tags))
        }
        Reason::Via { artist, reason: inner } => format!("via {artist}: {}", self::reason(inner)),
        Reason::Backed { reason: inner, artists } => {
            format!("{} · linked to {artists} artists of the branch", self::reason(inner))
        }
        Reason::Close { score, shared_tags } => format!("close to the branch's center ({score:.2}){}", tags(shared_tags)),
        Reason::Universe => "stay within the journey's universe".to_string(),
        Reason::InPatch => "in the patch".to_string(),
        Reason::WanderTo { artist } => format!("wander — to {artist}, as asked"),
        Reason::WanderFar { score } => format!("wander — far from the journey ({score:.2})"),
        Reason::Gap { kind, note: n, around } => format!("{}{} · around {around}", label(kind), note(n)),
        Reason::Inserted => "inserted (ti)".to_string(),
        Reason::Album { from, kind, days, liked } => {
            let whose = match (from, kind) {
                (Some(from), Some(kind)) => format!("tied to {from} ({})", label(kind)),
                (Some(from), None) => format!("tied to {from}"),
                _ => "another album of the artist".to_string(),
            };
            let when = match (liked, days) {
                (true, _) => "liked".to_string(),
                (false, None) => "never listened to whole".to_string(),
                (false, Some(0)) => "listened to today".to_string(),
                (false, Some(d)) => format!("listened to {d} days ago"),
            };
            format!("{whose} · {when}")
        }
    }
}

pub fn notice(notice: &Notice) -> Vec<String> {
    match notice {
        Notice::Skipped { source, title, artist, why } => {
            let heading = format!("▶ {} {title} — {artist}", source.mark());
            vec![match why {
                Skip::UnreadableUri => format!("{heading} — unreadable uri, skipping"),
                Skip::NotOnSpotify => format!("{heading} — not found on Spotify, skipping"),
                Skip::Refused => format!("\n⏹ {title} — {artist}: Spotify would not play it here, skipped"),
                Skip::Silent => format!("\n⏹ {title} — {artist}: nothing came out, skipped"),
            }]
        }
        Notice::Interrupted { why, sound_alive } => {
            let mut lines = vec![
                format!("\n⏹ playback interrupted: {why}."),
                "   The track stays at the head of the queue — j to retry.".to_string(),
            ];
            if *sound_alive {
                lines.push("   If it persists: q then relaunch — the Spotify".to_string());
                lines.push("   authorization is asked again by itself if it expired.".to_string());
            } else {
                lines.push("   The session opens again by itself and the walk".to_string());
                lines.push("   picks up here — nothing to relaunch.".to_string());
            }
            lines
        }
        Notice::AtFirstTrack => vec!["(already at the first track)".to_string()],
        Notice::NothingWouldPlay { branches } => vec![
            format!("\n(nothing would play — {branches} branches in a row went silent."),
            "   Tracks may be unavailable in your region. f<n> to pick, or q.)".to_string(),
        ],
        Notice::DeadEnd => vec!["\n(dead end — u to go back, q to quit)".to_string()],
        Notice::OnlyGaps { count } => {
            vec![format!("\n(nothing to play right away — {count} card(s) to generate, f1 to f{count})")]
        }
        Notice::SoundLost => vec!["\n⟳ librespot — session lost, opening it again…".to_string()],
        Notice::SoundRetry { why, wait_secs } => {
            vec![format!("⏹ librespot — {why}; trying again in {wait_secs}s")]
        }
        Notice::SoundBack { paused: true } => vec!["✓ librespot — session back (paused: p starts again)".to_string()],
        Notice::SoundBack { paused: false } => vec!["✓ librespot — session back".to_string()],
        Notice::BranchesAlwaysShown => vec!["the branches are always shown, on the right".to_string()],
        Notice::UnreadableUri => vec!["unreadable uri, not playing".to_string()],
        Notice::Playing { source, title, artist } => vec![format!("\n▶ {} {title} — {artist}", source.mark())],
        Notice::Stopped => vec!["\n⏹ stopped".to_string()],
        Notice::OnlyQueuedMoves => vec!["(only what is up next can be moved)".to_string()],
        Notice::OnlyQueuedRemoves => vec!["(only what is up next can be removed)".to_string()],
        Notice::NothingPlaying => vec!["(nothing playing)".to_string()],
        Notice::NoCardYet { artist } => vec![format!("({artist} has no card yet — its own is on its way, or :generate {artist})")],
        Notice::EncoreShort { served, name, why } => {
            let why = match why {
                Short::TailComing => "its tail is coming — redo e<n> in a moment".to_string(),
                Short::TailFailed(why) => why.clone(),
                Short::CocoonClosed => "the tail is closed in cocoon (:comfort)".to_string(),
                Short::TailExhausted => "its tail is exhausted".to_string(),
            };
            vec![match served {
                0 => format!("(nothing unplayed left from {name} — {why})"),
                n => format!("(only {n} from {name} — {why})"),
            }]
        }
        Notice::ChoiceNotUnderstood => vec!["choice not understood".to_string()],
        Notice::GapHasCard { n } => vec![format!("(branch {n} has a card already — f{n} takes it)")],
        Notice::NothingToPlayFrom { name } => vec![format!("(nothing to play from {name})")],
        Notice::WanderNoJourney => vec!["(nothing is playing — fw wanders from a journey)".to_string()],
        Notice::WanderUnknown { target } => vec![format!("(no \"{target}\" in the catalog — :generate {target} brings them in)")],
        Notice::WanderNothingOf { name } => vec![format!("(nothing of {name} left to play — the branches stay as they were)")],
        Notice::WanderNowhere => vec!["(nowhere far enough to wander — everything near is played)".to_string()],
        Notice::Wandering { to: Some(name) } => vec![format!("\n↝ wander to {name} — f<n> takes it, fr comes back")],
        Notice::Wandering { to: None } => vec!["\n↝ wander — f<n> takes one, fr comes back to the playlist".to_string()],
        Notice::Rerolled { from_playlist: true } => vec!["\n↻ branches from the playlist again:".to_string()],
        Notice::Rerolled { from_playlist: false } => vec!["\n↻ other branches:".to_string()],
        Notice::AtSeed => vec!["\n(already at the seed)".to_string()],
        Notice::CardExists { name } => vec![format!("({name} already has a card)")],
        Notice::CardUnderway { name } => vec![format!("(the card of {name} is already underway)")],
        Notice::GeneratingCard { name, was: Some(old) } => {
            vec![format!("… card of {name} — regenerating (was {old}) from musicbrainz")]
        }
        Notice::GeneratingCard { name, was: None } => vec![format!("… card of {name} from musicbrainz, a few seconds")],
        Notice::NothingUnderNeedle => vec!["\n(nothing playing)".to_string()],
        Notice::CardUnderwayRetry { artist } => vec![format!("\n({artist} — its card is underway, retry in a moment)")],
        Notice::NothingToLearn { artist } => vec![format!("\n({artist} — off-catalog, nothing to learn)")],
        Notice::TrackLiked { title } => vec![format!("\n♥ {title} — more often")],
        Notice::TrackUnliked { title } => vec![format!("\n♡ {title} — like removed")],
        Notice::TrackSkipped { title, then: Skipped::MovedOn } => vec![format!("\n↷ {title} — less often, skipped")],
        Notice::TrackSkipped { title, then: Skipped::Dequeued } => {
            vec![format!("\n↷ {title} — less often, removed from the queue")]
        }
        Notice::TrackSkipped { title, then: Skipped::Measured } => vec![format!("\n↷ {title} — less often")],
        Notice::TrackBanned { title } => vec![format!("\n⊘ {title} — never again")],
        Notice::TrackMarked { title } => vec![format!("\n⚑ {title} — set aside")],
        Notice::MarkFailed { why } => vec![format!("\n(mark not written: {why})")],
        Notice::ArtistMore { artist, weight } => vec![format!("\n↑ {artist} — more often (weight {weight:.2})")],
        Notice::ArtistLess { artist, weight } => vec![format!("\n↓ {artist} — less often (weight {weight:.2})")],
        Notice::ArtistExcluded { artist, removed } => {
            vec![format!("\n⊘ {artist} — excluded: out of your forkstify ({removed} track(s) removed from the queue)")]
        }
        Notice::ArtistIncluded { artist } => vec![format!("\n↺ {artist} — included again, proposed and played again")],
        Notice::ArtistAdded { artist } => vec![format!("\n+ {artist} — added to your forkstify")],
        Notice::ArtistWithdrawn { artist } => vec![format!("\n- {artist} — out of your forkstify, back to discover")],
        Notice::SpotifyIdNotFound { name, .. } => {
            vec![format!("\n{name}: no Spotify id found for sure — its albums cannot be matched; set it on its card")]
        }
        Notice::IdNotUnderstood { what, text } => vec![format!("\nnot a {what} link nor id: {text}")],
        Notice::AlbumIdNotUnderstood { text } => vec![format!("\nnot a Spotify album link nor id: {text}")],
        Notice::RecordIdNotUnderstood { text } => vec![format!("\nnot a MusicBrainz page of a record: {text}")],
        Notice::RecordNotAdded { name, why } => vec![format!("\n{name}: record not added — {why}")],
        Notice::ReleaseUnknown { name } => vec![format!("\n{name}'s discography has no such release")],
        Notice::Edited { summary, not_committed } => vec![
            match not_committed {
                None => format!("✓ {summary} — committed"),
                Some(why) => format!("✓ {summary} — written, but not committed ({why})"),
            },
            "  (the engine will take it into account next launch)".to_string(),
        ],
        Notice::NothingDone { why } => vec![format!("(nothing done: {why})")],
        Notice::Queued { title, count, next } => {
            let more = if *count > 1 { format!(" and {} more", count - 1) } else { String::new() };
            vec![format!("→ {title}{more} — {}", if *next { "next" } else { "queued" })]
        }
        Notice::Synced { word } => vec![format!("⇅ {word}")],
        Notice::SyncFailed { why } => vec![crate::sync::failed(why)],
        Notice::NothingToSuggest { name } => vec![format!("({name}: every artist you like is already tied to it, or declined)")],
        Notice::Suggested { name, count: 0 } => vec![format!("(nothing close enough for {name} among your artists, says Claude Code)")],
        Notice::Suggested { name, count } => vec![format!("✓ {count} suggestion(s) for {name} — :suggest to see them")],
        Notice::SuggestFailed { name, why } => vec![format!("⏹ suggest — {name}: {why}")],
        Notice::Linked { from, to, strength } => vec![format!("✓ {from} → {to} — your link, strength {strength}")],
        Notice::Unlinked { from, to } => vec![format!("✕ {from} → {to} — unlinked, for you")],
        Notice::LinkReset { from, to } => vec![format!("↺ {from} → {to} — back to the shared catalog's link")],
        Notice::TopsSet { name, added, removed } => vec![format!("✓ {name} — your tops: +{added} −{removed}")],
        Notice::TopsReset { name } => vec![format!("↺ {name} — back to the shared catalog's tops")],
        Notice::CardEdited { name, not_committed: None } => vec![format!("✓ {name} — edited by hand, committed")],
        Notice::CardEdited { name, not_committed: Some(why) } => vec![format!("⏹ {name} — edited, not committed: {why}")],
        Notice::CardUnreadable { name, why } => {
            vec![format!("⏹ {name} — the card does not read: {why} — ae again to fix it, nothing committed")]
        }
        Notice::CatalogBusy => vec!["(the catalog is busy — one gesture at a time)".to_string()],
        Notice::CatalogWorking { gesture } => vec![match gesture {
            CatalogGesture::Diff => "… C diff — fetch upstream, comparing to the reference",
            CatalogGesture::Propose => "… C propose — fetch upstream, worktree proposal, commit, push",
            CatalogGesture::Update => "… C update — learned committed, fetch upstream, merge, index",
        }
        .to_string()],
        Notice::GenerateUsage => vec!["usage: :generate <artist name> [mbid] [spotify-id]".to_string()],
        Notice::CardExistsRegenerate { name, asked } => {
            vec![format!("({name} already has a card — :generate {asked} <mbid> [spotify-id] regenerates it)")]
        }
        Notice::WholeAlbum { name } => vec![format!("▶ {name} — the whole album")],
        Notice::AlbumFailed { title, why } => vec![format!("⏹ the album of {title} — {why}")],
        Notice::AlbumEmpty { title } => vec![format!("(the album of {title} — nothing playable)")],
        Notice::DiscographyMatched { name, count } => vec![format!("✓ discography of {name} — {count} tracks matched on Spotify")],
        Notice::DiscographyNoMatch { name } => {
            vec![format!("⚑ discography of {name} — nothing matched on Spotify: its Spotify id may be wrong in the card")]
        }
        Notice::DiscographyFailed { name, why } => vec![format!("⏹ discography of {name} — {why}")],
        Notice::NothingPlayable { name } => vec![format!("⚑ {name} — nothing playable on Spotify")],
        Notice::GenerationFailed { name, why } => vec![format!("⏹ {name} — {why}")],
        Notice::ModelDownloading { name } => vec![format!("… vector of {name} — first run: the model is downloading (241 MB)")],
        Notice::AdoptFailed { name, why } => vec![format!("⏹ card of {name} — {why}")],
        Notice::CardGenerated { name, was, tops, links, releases, caveats, no_vector, learned_dropped } => {
            let mut done = match was {
                Some(old) => format!("✓ {name} — card regenerated (was {old}): {tops} top(s), {links} link(s)"),
                None => format!("✓ {name} — generated card: {tops} top(s), {links} link(s)"),
            };
            if *releases > 0 {
                done.push_str(&format!(", {releases} release(s)"));
            }
            if !caveats.is_empty() {
                done.push_str(&format!(" ({})", caveats.join(" · ")));
            }
            match no_vector {
                None => done.push_str(" · vector computed"),
                Some(why) => done.push_str(&format!(" · no vector ({why}): navigating by the graph")),
            }
            if *learned_dropped {
                done.push_str(" · learned of the old artist dropped");
            }
            vec![done]
        }
        Notice::CardReadyBranch { name, n } => vec![format!("✓ {name} — card ready · branch {n}")],
        Notice::CardReadyNothing { name } => vec![format!("✓ {name} — card ready, but nothing of it plays yet")],
        Notice::CatalogFailed { gesture, why } => vec![format!(
            "⏹ {}: {why}",
            match gesture {
                CatalogGesture::Diff => "diff",
                CatalogGesture::Propose => "propose",
                CatalogGesture::Update => "update",
            }
        )],
        Notice::ProposalUpdated { url } => vec![format!("↻ proposal updated — {url}")],
        Notice::ProposalInBrowser { count, head, upstream } => vec![format!(
            "→ gh not found or not logged in: the comparison page opened in the browser — {count} cards, {head} → {upstream}: read, then click"
        )],
        Notice::PullRequestOpened { url } => vec![format!("✓ pull request opened — {url}")],
        Notice::PullRequestFailed { why } => vec![format!("⏹ pull request: {why}")],
        Notice::CatalogUpdated { word } => vec![format!("⇅ {word}")],
        Notice::CatalogNotReloaded { why } => vec![format!("⏹ catalog not reloaded: {why} — relaunch")],
        Notice::ReleasesCommitted { name, n } => {
            vec![format!("✓ discography of {name} — {n} release(s) from MusicBrainz, committed")]
        }
        Notice::NoReleases { name } => vec![format!("(discography of {name} — MusicBrainz keeps no release: tops only)")],
        Notice::ReleasesFailed { name, why } => vec![format!("⏹ discography of {name} (MusicBrainz) — {why}")],
        Notice::Failed { why } => vec![format!("⏹ {why}")],
        Notice::ArtistUnliked { artist } => vec![format!("✕ {artist} — out of the liked · al to come back")],
        Notice::PatchApplied { name, aside: 0 } => vec![format!("✓ patch {name} applied")],
        Notice::PatchApplied { name, aside } => {
            vec![format!("✓ patch {name} applied — {aside} link(s) left aside, an artist having no card here")]
        }
        Notice::PatchRemoved { name } => vec![format!("✕ patch {name} taken off")],
        Notice::PatchMissingCards { name, missing } => {
            vec![format!("⏹ patch {name} not applied — no card here for {}", missing.join(", "))]
        }
        Notice::PatchUpdated { name, version } => vec![format!("✓ patch {name} at version {version}")],
        Notice::PatchLatest { name } => vec![format!("patch {name}: already the latest version")],
        Notice::PatchMade { name, version, only_here: 0 } => vec![format!("✓ patch {name} written, version {version}")],
        Notice::PatchMade { name, version, only_here } => {
            vec![format!("✓ patch {name} written, version {version} — {only_here} of its cards only here: proposed with it")]
        }
        Notice::PatchUnchanged { name } => vec![format!("patch {name}: nothing changed, its version stays")],
        Notice::OffCatalog => {
            vec!["(off-catalog — the branches will start again from the last known artist)".to_string()]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use forkstify_core::engine::Source;

    /// The terminal says what it said before the notices were structured.
    #[test]
    fn the_terminal_keeps_its_words() {
        let skipped = Notice::Skipped { source: Source::Top, title: "A Forest".into(), artist: "The Cure".into(), why: Skip::NotOnSpotify };
        assert_eq!(notice(&skipped), ["▶ ♪ A Forest — The Cure — not found on Spotify, skipping"]);
        let lost = notice(&Notice::Interrupted { why: "timeout".into(), sound_alive: false });
        assert_eq!(lost.len(), 4);
        assert_eq!(lost[0], "\n⏹ playback interrupted: timeout.");
        assert!(lost[2].contains("opens again by itself"));
        assert_eq!(notice(&Notice::OnlyGaps { count: 2 }), ["\n(nothing to play right away — 2 card(s) to generate, f1 to f2)"]);
    }

    /// A reason is a value; the terminal words it as the engine used to.
    #[test]
    fn reasons_read_as_before() {
        let link = Reason::Link {
            kind: "member".into(),
            note: Some("Sumner, Hook and Morris".into()),
            shared_tags: vec!["uk".into(), "80s".into()],
            patch: None,
        };
        assert_eq!(reason(&link), "shared members — Sumner, Hook and Morris · shared tags: uk, 80s");
        let via = Reason::Via { artist: "King Hannah".into(), reason: Box::new(Reason::Link { kind: "similar".into(), note: None, shared_tags: vec![], patch: None }) };
        assert_eq!(reason(&via), "via King Hannah: similar");
        let backed = Reason::Backed { reason: Box::new(link), artists: 2 };
        assert!(reason(&backed).ends_with(" · linked to 2 artists of the branch"));
        assert_eq!(reason(&Reason::Close { score: 0.78, shared_tags: vec![] }), "close to the branch's center (0.78)");
        assert_eq!(reason(&Reason::Gap { kind: "scene".into(), note: None, around: "Joy Division".into() }), "same scene · around Joy Division");
    }
}

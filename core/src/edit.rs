//! The **edits** (0013): they change a card and produce a readable commit.
//! That is what sets them apart from measures — those write to `learned/`
//! without a word, these leave a trace that can be reread and undone,
//! "the fork is the overlay" ([0008]) taken at its word.
//!
//! **Cards are patched textually, never rewritten.** A round trip through
//! serde would lose everything the code does not model — `format`,
//! `mbid`, `spotify`, `begin`, `origin`, `description`, the
//! key order and the quotes chosen by hand. A card is a file a human reads
//! and corrects ([0002]: "the card format is a public interface"); a line
//! is inserted into it, the whole is not regenerated.

use std::path::{Path, PathBuf};

pub fn card_path(catalog_dir: &Path, slug: &str) -> PathBuf {
    catalog_dir.join("cards").join(format!("{slug}.toml"))
}

/// Escape a value for a basic TOML string.
fn quoted(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Find the array `<key> = [` … `]` and return the bounds of its content.
fn array_span(text: &str, key: &str) -> Option<(usize, usize)> {
    let head = format!("\n{key} = [");
    let start = if text.starts_with(&format!("{key} = [")) {
        0
    } else {
        text.find(&head)? + 1
    };
    let open = text[start..].find('[')? + start;
    let close = text[open..].find("\n]")? + open + 1;
    Some((open + 1, close))
}

/// The whole `key = [ … ]` block, from its line to the line after `]`.
fn array_block(text: &str, key: &str) -> Option<(usize, usize)> {
    let (open, close) = array_span(text, key)?;
    let start = text[..open].rfind(&format!("{key} = ["))?;
    let end = text[close..].find('\n').map_or(text.len(), |n| close + n + 1);
    Some((start, end))
}

/// A card with the reference's links in place of its own (0055, 7): when
/// the links were all that differed, the reference's text as is; else its
/// `links` array put in place of mine, the rest of the card kept.
pub fn links_as_reference(mine: &str, reference: &str) -> String {
    array_as_reference(mine, reference, "links")
}

/// A card with the reference's array `key` in place of its own — links
/// (0055), tops (0057): what is mine never goes to the reference.
pub fn array_as_reference(mine: &str, reference: &str, key: &str) -> String {
    let without = |text: &str| match array_block(text, key) {
        Some((a, b)) => format!("{}{}", &text[..a], &text[b..]).trim().to_string(),
        None => text.trim().to_string(),
    };
    if without(mine) == without(reference) {
        return reference.to_string();
    }
    let theirs = array_block(reference, key).map(|(a, b)| &reference[a..b]);
    match (array_block(mine, key), theirs) {
        (Some((a, b)), Some(block)) => format!("{}{block}{}", &mine[..a], &mine[b..]),
        (Some((a, b)), None) => format!("{}{}", &mine[..a], &mine[b..]),
        (None, Some(block)) => format!("{}\n\n{block}", mine.trim_end()),
        (None, None) => mine.to_string(),
    }
}

/// Insert a line just before an array closes. If the array does not
/// exist, it is created at the end of the card.
fn insert_into_array(text: &str, key: &str, line: &str) -> String {
    match array_span(text, key) {
        Some((_, close)) => format!("{}{line}\n{}", &text[..close], &text[close..]),
        None => {
            let mut out = text.trim_end().to_string();
            out.push_str(&format!("\n\n{key} = [\n{line}\n]\n"));
            out
        }
    }
}

/// The note says **where the line comes from**, and since when. 0010 wants
/// a note to explain the link; a line written during a listen cannot claim
/// a learned explanation, but it can state its origin — which lets whoever
/// rereads it, later or upstream, weigh it.
fn provenance(what: &str) -> String {
    quoted(&format!("{what} while listening, {}", crate::learned::today_iso()))
}

fn door_line(title: &str, tags: &[String]) -> String {
    let list: Vec<String> = tags.iter().map(|tag| quoted(tag)).collect();
    format!(
        "  {{ track = {}, to = [{}], note = {} }},",
        quoted(title),
        list.join(", "),
        provenance("set")
    )
}

/// What an edit changed, said in one sentence — it is the commit message
/// and also what shows on screen. One wording for both: what the user reads
/// is what git will keep.
pub struct Edit {
    pub summary: String,
    /// The detail, when an edit carries several: the commit body says what
    /// the subject counts. A batch of tops has one, a lone gesture does not
    /// need it.
    pub body: Option<String>,
    pub path: PathBuf,
    /// What else the same edit touched — the index, when a card comes with
    /// its vector (0019): one thought, one commit.
    pub also: Vec<PathBuf>,
    /// What the same edit deleted — the learned file of an artist a
    /// regeneration replaced (Joel, 23/09/2026). Already gone from disk;
    /// the commit records the removal.
    pub removed: Vec<PathBuf>,
    /// The trailer's kind (0017): `edit` for a gesture, `generate` for a
    /// card the pipeline wrote (0025).
    pub kind: &'static str,
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("card unreadable ({e})"))
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    std::fs::write(path, text).map_err(|e| format!("card not written ({e})"))
}

/// `td` — make a track a **door** towards a direction ([0011]: `to` points
/// to tags, never to an artist).
pub fn add_door(
    dir: &Path,
    slug: &str,
    name: &str,
    title: &str,
    tags: &[String],
) -> Result<Edit, String> {
    if tags.is_empty() {
        return Err("no direction to give this door".into());
    }
    let path = card_path(dir, slug);
    let text = read(&path)?;
    if let Some((from, to)) = array_span(&text, "doors") {
        if text[from..to].contains(&format!("track = {}", quoted(title))) {
            return Err(format!("\"{title}\" is already a door"));
        }
    }
    let updated = insert_into_array(&text, "doors", &door_line(title, tags));
    write(&path, &updated)?;
    Ok(Edit {
        summary: format!("{name} — door: {title} → {}", tags.join(", ")),
        body: None,
        path,
        also: Vec::new(),
        removed: Vec::new(),
        kind: "edit",
    })
}

/// `ae`: the card was edited by hand, in `$EDITOR`; what changed is the
/// diff, the commit only says who and how.
pub fn edited_by_hand(dir: &Path, slug: &str, name: &str) -> Edit {
    Edit { summary: format!("{name} — edited by hand"), body: None, path: card_path(dir, slug), also: Vec::new(), removed: Vec::new(), kind: "edit" }
}

/// The card's Spotify id, written or replaced — found from its tops, or
/// pasted by hand (Joel, 2026-12-04): without it the discography cannot be
/// matched, and its albums do not play. Beside `mbid`, as the generator
/// writes it.
pub fn set_spotify(dir: &Path, slug: &str, name: &str, id: &str, how: &str) -> Result<Edit, String> {
    let path = card_path(dir, slug);
    let text = read(&path)?;
    let line = format!("spotify = {}", quoted(id));
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    if lines.iter().any(|l| l == &line) {
        return Err(format!("{name}'s card already has this Spotify id"));
    }
    match lines.iter().position(|l| l.starts_with("spotify = ")) {
        Some(at) => lines[at] = line,
        None => {
            let at = lines.iter().position(|l| l.starts_with("mbid = ")).map_or(lines.len(), |at| at + 1);
            lines.insert(at, line);
        }
    }
    write(&path, &(lines.join("\n") + "\n"))?;
    Ok(Edit {
        summary: format!("{name} — Spotify id {how}"),
        body: None,
        path,
        also: Vec::new(),
        removed: Vec::new(),
        kind: "edit",
    })
}

/// A release's Spotify album, pasted by hand (0059): written into the
/// release's `spotify` field of `discography/<slug>.toml` — 0028 §1's
/// place, after `date` and before `tracks` —, replacing the one there.
/// Patched as a card is, line by line: nothing else of the file moves.
pub fn set_release_spotify(dir: &Path, slug: &str, name: &str, release: &str, id: &str) -> Result<Edit, String> {
    let path = crate::releases::path_of(dir, slug);
    let text = std::fs::read_to_string(&path).map_err(|_| format!("{name} has no discography in the catalog"))?;
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    let head = format!("mbid = {}", quoted(release));
    // the release's own `mbid` line: the first of its `[[release]]` table
    let start = (1..lines.len())
        .find(|&i| lines[i - 1].trim() == "[[release]]" && lines[i].trim() == head)
        .ok_or_else(|| format!("{name}'s discography has no release {release}"))?;
    let end = (start..lines.len()).find(|&i| lines[i].trim_start().starts_with("[[")).unwrap_or(lines.len());
    let title = lines[start..end]
        .iter()
        .find_map(|l| l.strip_prefix("title = "))
        .and_then(|v| toml::from_str::<toml::Value>(&format!("v = {v}")).ok())
        .and_then(|t| t.get("v").and_then(|v| v.as_str()).map(String::from))
        .unwrap_or_else(|| release.to_string());
    let line = format!("spotify = {}", quoted(id));
    match (start..end).find(|&i| lines[i].starts_with("spotify = ")) {
        Some(at) if lines[at] == line => return Err(format!("{title} already plays this Spotify album")),
        Some(at) => lines[at] = line,
        None => {
            let at = (start..end)
                .find(|&i| lines[i].starts_with("tracks = "))
                .unwrap_or_else(|| (start..end).rev().find(|&i| !lines[i].trim().is_empty()).map_or(end, |i| i + 1));
            lines.insert(at, line);
        }
    }
    write(&path, &(lines.join("\n") + "\n"))?;
    Ok(Edit {
        summary: format!("{name} — {title}: Spotify album set by hand"),
        body: Some(format!("spotify:album:{id} for the release {release} (0059).")),
        path,
        also: Vec::new(),
        removed: Vec::new(),
        kind: "edit",
    })
}

/// A record added by hand (0101), written where its date puts it; the
/// discography fetched with it when the card had no file.
pub fn add_record(dir: &Path, slug: &str, name: &str, found: &crate::record::Found) -> Result<Edit, String> {
    let path = crate::releases::path_of(dir, slug);
    let text = match (std::fs::read_to_string(&path), &found.discography) {
        (Ok(text), _) => text,
        (Err(_), Some(discography)) => crate::releases::to_toml(discography),
        (Err(_), None) => return Err("its discography file is gone".into()),
    };
    let text = crate::releases::insert(&text, &found.release)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    write(&path, &text)?;
    Ok(Edit {
        summary: format!("{name} — {}: record added by hand", found.release.title),
        body: Some(format!("https://musicbrainz.org/release-group/{} (0101).", found.release.mbid)),
        path,
        also: Vec::new(),
        removed: Vec::new(),
        kind: "edit",
    })
}

/// **Generating a card** ([0016]): the only edit that *creates* a file
/// instead of patching one. The text comes from `generate`, which composes
/// it like the 316 reference cards — it is not serialized here, for the
/// same reason nothing is rewritten elsewhere.
///
/// It refuses to overwrite an existing card: a generation is an addition.
/// Replacing one is a separate, explicit act — `regenerate_card`.
pub fn create_card(
    dir: &Path,
    slug: &str,
    name: &str,
    text: &str,
    tops: usize,
    links: usize,
) -> Result<Edit, String> {
    let path = card_path(dir, slug);
    if path.exists() {
        return Err(format!("{name} already has a card"));
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("no cards/ folder ({e})"))?;
    }
    write(&path, text)?;
    Ok(Edit {
        summary: format!("{name} — card generated"),
        body: Some(format!(
            "{tops} top(s), {links} link(s) — MusicBrainz, born raw (0085)."
        )),
        path,
        also: Vec::new(),
        removed: Vec::new(),
        kind: "generate",
    })
}

/// One link, on one line, as 0010 writes them: the closeness only when it
/// differs from the grid's, the note last.
pub fn link_line(to: &str, kind: &str, proximity: Option<u8>, note: &str) -> String {
    let mut parts = vec![format!("to = {}", quoted(to)), format!("type = {}", quoted(kind))];
    if let Some(proximity) = proximity {
        parts.push(format!("proximity = {proximity}"));
    }
    if !note.is_empty() {
        parts.push(format!("note = {}", quoted(note)));
    }
    format!("{{ {} }},", parts.join(", "))
}

/// `:suggest` — a proposal accepted as a **card link** (2026-10-07): the
/// line goes into the artist's card, and the commit says where it came
/// from, so the history can always tell it apart. `summary` is what the
/// screen previewed.
///
/// When the card already links there as `audience` — a service's word
/// nothing confirmed (0026) —, the new line **replaces** it: that is the
/// promotion 0026 foresaw, not a duplicate (Joel, 2026-10-07, Spook and
/// the Guay → Massilia Sound System). Any other link there is refused.
pub fn add_link(
    dir: &Path,
    slug: &str,
    to: &str,
    kind: &str,
    proximity: Option<u8>,
    note: &str,
    summary: String,
    body: String,
) -> Result<Edit, String> {
    let path = card_path(dir, slug);
    let text = read(&path)?;
    let line = format!("  {}", link_line(to, kind, proximity, note));
    let head = format!("{{ to = {},", quoted(to));
    let audience = format!("type = {}", quoted(crate::catalog::AUDIENCE));
    let mut promoted = false;
    if let Some((from, end)) = array_span(&text, "links") {
        for existing in text[from..end].lines().filter(|l| l.trim_start().starts_with(&head)) {
            if !existing.contains(&audience) {
                return Err(format!("the card already links to {to}"));
            }
            promoted = true;
        }
    }
    let updated = if promoted {
        let lines: Vec<String> = text
            .lines()
            .map(|l| if l.trim_start().starts_with(&head) && l.contains(&audience) { line.clone() } else { l.to_string() })
            .collect();
        lines.join("\n") + "\n"
    } else {
        insert_into_array(&text, "links", &line)
    };
    write(&path, &updated)?;
    Ok(Edit { summary, body: Some(body), path, also: Vec::new(), removed: Vec::new(), kind: "edit" })
}

/// A card's link to `to` changed in place — its type, closeness or note
/// (the app's card, 3.3b): the line rewritten, nothing else moves. An
/// `audience` line is a service's word, promoted by `add_link`, not
/// edited here.
pub fn replace_link(
    dir: &Path,
    slug: &str,
    to: &str,
    kind: &str,
    proximity: Option<u8>,
    note: &str,
    summary: String,
) -> Result<Edit, String> {
    let path = card_path(dir, slug);
    let text = read(&path)?;
    let head = format!("{{ to = {},", quoted(to));
    let line = link_line(to, kind, proximity, note);
    let mut found = false;
    let lines: Vec<String> = text
        .lines()
        .map(|l| {
            if !found && l.trim_start().starts_with(&head) {
                found = true;
                let indent = &l[..l.len() - l.trim_start().len()];
                format!("{indent}{line}")
            } else {
                l.to_string()
            }
        })
        .collect();
    if !found {
        return Err(format!("the card has no one-line link to {to}"));
    }
    let updated = lines.join("\n") + "\n";
    if updated == text {
        return Err("the card already said so".into());
    }
    write(&path, &updated)?;
    Ok(Edit { summary, body: None, path, also: Vec::new(), removed: Vec::new(), kind: "edit" })
}

/// A card's link to `to` taken out (the app's card, 3.3b).
pub fn remove_link(dir: &Path, slug: &str, to: &str, summary: String) -> Result<Edit, String> {
    let path = card_path(dir, slug);
    let text = read(&path)?;
    let head = format!("{{ to = {},", quoted(to));
    let kept: Vec<&str> = text.lines().filter(|l| !l.trim_start().starts_with(&head)).collect();
    if kept.len() == text.lines().count() {
        return Err(format!("the card has no one-line link to {to}"));
    }
    write(&path, &(kept.join("\n") + "\n"))?;
    Ok(Edit { summary, body: None, path, also: Vec::new(), removed: Vec::new(), kind: "edit" })
}

/// **0026, at a card's birth**: the `audience` links pointing at it had no
/// card to be compared with; now they do. Those whose card shares a genre
/// tag with the newborn become `similar`, patched line by line into their
/// own cards — which go into the birth commit, `edit` — and in memory, so
/// the session walks them as they now are. Returns the slugs retyped.
pub fn confirm_audience(
    dir: &Path,
    edit: &mut Edit,
    slug: &str,
    tags: &[String],
    cards: &mut std::collections::HashMap<String, crate::catalog::Card>,
) -> Result<Vec<String>, String> {
    let mut sources: Vec<String> = cards
        .iter()
        .filter(|(from, card)| {
            from.as_str() != slug
                && card.links.iter().any(|l| l.to == slug && l.kind == crate::catalog::AUDIENCE)
                && crate::catalog::neighbour_kind(&card.tags, Some(tags)) == "similar"
        })
        .map(|(from, _)| from.clone())
        .collect();
    sources.sort();
    let head = format!("{{ to = {},", quoted(slug));
    let (from_kind, to_kind) = (format!("type = {}", quoted(crate::catalog::AUDIENCE)), "type = \"similar\"");
    for from in &sources {
        let path = card_path(dir, from);
        let text = read(&path)?;
        let patched: Vec<String> = text
            .lines()
            .map(|line| {
                if line.trim_start().starts_with(&head) && line.contains(&from_kind) {
                    line.replace(&from_kind, to_kind)
                } else {
                    line.to_string()
                }
            })
            .collect();
        write(&path, &(patched.join("\n") + "\n"))?;
        edit.also.push(path);
        for link in cards.get_mut(from).into_iter().flat_map(|c| c.links.iter_mut()) {
            if link.to == slug && link.kind == crate::catalog::AUDIENCE {
                link.kind = "similar".to_string();
            }
        }
    }
    if !sources.is_empty() {
        let names: Vec<&str> = sources.iter().map(|s| cards[s].name.as_str()).collect();
        let line = format!("audience → similar, a genre in common: {}", names.join(", "));
        edit.body = Some(match edit.body.take() {
            Some(body) => format!("{body}\n{line}"),
            None => line,
        });
    }
    Ok(sources)
}

/// Rewrite an existing card from the sources — `:generate <name> <mbid>`
/// over a card that exists (Joel, 23/09/2026). The whole text goes, hand
/// edits included: that is what you want when the card was born under the
/// wrong artist, and the commit is the undo when it was not. `was` names
/// who the card used to be, for the commit. The second value says whether
/// the identity moved — another MBID — which is when the learned file of
/// the old artist has to go with it.
pub fn regenerate_card(
    dir: &Path,
    slug: &str,
    name: &str,
    text: &str,
    tops: usize,
    links: usize,
    was: &str,
) -> Result<(Edit, bool), String> {
    let path = card_path(dir, slug);
    if !path.exists() {
        return Err(format!("{name} has no card to regenerate"));
    }
    // the old identity, for the record: the commit says who this was
    let before = read(&path)?;
    let old_mbid = mbid_in(&before).unwrap_or("no mbid");
    let identity_changed = mbid_in(text) != Some(old_mbid);
    let was = format!("{was} ({old_mbid})");
    write(&path, text)?;
    let edit = Edit {
        summary: format!("{name} — card regenerated"),
        body: Some(format!(
            "Was {was}.\n{tops} top(s), {links} link(s) — MusicBrainz, born raw (0085)."
        )),
        path,
        also: Vec::new(),
        removed: Vec::new(),
        kind: "generate",
    };
    Ok((edit, identity_changed))
}

/// The `mbid = "…"` line of a card's text, as the generator writes it.
fn mbid_in(text: &str) -> Option<&str> {
    text.lines().find_map(|line| line.strip_prefix("mbid = ").map(|v| v.trim_matches('"')))
}

/// The commit. An edit that leaves no readable trace is not one (0013);
/// no push, though — that is `:sync`'s business.
pub fn commit(dir: &Path, edit: &Edit) -> Result<(), String> {
    // the hub store commits nothing: the next round sends the file (0045)
    if !crate::store::commits() {
        return Ok(());
    }
    let relative = |path: &Path| -> String {
        path.strip_prefix(dir).unwrap_or(path).to_string_lossy().to_string()
    };
    // the edited files, and those already deleted from disk — their
    // removal committed whether git tracked them or not
    let paths: Vec<String> = std::iter::once(&edit.path).chain(&edit.also).chain(&edit.removed).map(|p| relative(p)).collect();
    let message = crate::git::message(&edit.summary, edit.body.as_deref(), &crate::sync::trailer(edit.kind));
    crate::git::commit_paths(dir, &paths, &message).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0055, 7: my card goes back to the reference's links, and only them.
    #[test]
    fn a_card_takes_the_reference_links_back() {
        let reference = "format = 1\nname = \"A\"\ntags = [\"rock\"]\n\nlinks = [\n  { to = \"b\", type = \"similar\" },\n]\n";
        let mine = "format = 1\nname = \"A\"\ntags = [\"rock\"]\n\nlinks = [\n  { to = \"c\", type = \"scene\" },\n]\n";
        assert_eq!(links_as_reference(mine, reference), reference);
        let retagged = mine.replace("[\"rock\"]", "[\"rock\", \"fr\"]");
        let back = links_as_reference(&retagged, reference);
        assert!(back.contains("\"fr\"") && back.contains("to = \"b\"") && !back.contains("to = \"c\""), "{back}");
    }

    const CARD: &str = "format = 1\nname = \"The Cure\"\nmbid = \"abc\"\n\ntags = [\"post-punk\"]\n\ntops = [\n  \"A Forest\",\n  \"Lullaby\",\n]\n\nlinks = [\n  { to = \"joy-division\", type = \"scene\" },\n]\n";

    /// The rest of the card must survive intact: it is a public interface,
    /// not a data structure of ours.
    #[test]
    fn a_spotify_id_goes_beside_the_mbid_then_replaces_itself() {
        let dir = std::env::temp_dir().join(format!("forkstify-spotify-id-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("cards")).unwrap();
        std::fs::write(card_path(&dir, "the-cure"), CARD).unwrap();
        set_spotify(&dir, "the-cure", "The Cure", "1P6U1dCeHxPui5pIrGmndZ", "found").expect("written");
        let text = std::fs::read_to_string(card_path(&dir, "the-cure")).unwrap();
        assert!(text.contains("mbid = \"abc\"\nspotify = \"1P6U1dCeHxPui5pIrGmndZ\"\n"), "{text}");
        assert!(set_spotify(&dir, "the-cure", "The Cure", "1P6U1dCeHxPui5pIrGmndZ", "found").is_err(), "the same id twice");
        set_spotify(&dir, "the-cure", "The Cure", "4ddg7PH5OuSossiSBWgueu", "set by hand").expect("replaced");
        let text = std::fs::read_to_string(card_path(&dir, "the-cure")).unwrap();
        assert_eq!(text.matches("spotify = ").count(), 1);
        assert!(toml::from_str::<crate::catalog::Card>(&text).is_ok(), "still a card");
        let _ = std::fs::remove_dir_all(&dir);
    }

    const DISCOGRAPHY: &str = "format = 1\n\n[[release]]\nmbid = \"r-baiser\"\ntitle = \"Baiser\"\ntype = \"album\"\ndate = \"1997-04-17\"\ntracks = [\n  { n = 1, title = \"Le Cul des filles\", mbid = \"t1\" },\n]\n\n[[release]]\nmbid = \"r-boire\"\ntitle = \"Boire\"\ntype = \"album\"\ndate = \"1995\"\nspotify = \"0000000000000000000001\"\ntracks = [\n  { n = 1, title = \"Regarde un peu la France\", mbid = \"r-baiser\" },\n]\n";

    /// 0059: the pasted id goes in the release's table, after `date` and
    /// before `tracks`, then replaces itself; the rest does not move.
    #[test]
    fn a_release_takes_its_spotify_album_in_its_own_table() {
        let dir = std::env::temp_dir().join(format!("forkstify-release-album-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("discography")).unwrap();
        let path = crate::releases::path_of(&dir, "miossec");
        std::fs::write(&path, DISCOGRAPHY).unwrap();
        let edit = set_release_spotify(&dir, "miossec", "Miossec", "r-baiser", "6ZXjvcWZlVuR3QffDcdjvh").expect("written");
        assert_eq!(edit.summary, "Miossec — Baiser: Spotify album set by hand");
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text, DISCOGRAPHY.replace("date = \"1997-04-17\"\n", "date = \"1997-04-17\"\nspotify = \"6ZXjvcWZlVuR3QffDcdjvh\"\n"));
        let releases = crate::releases::read(&dir, "miossec").expect("still a discography");
        assert_eq!(releases[0].spotify.as_deref(), Some("6ZXjvcWZlVuR3QffDcdjvh"));
        assert_eq!(releases[1].spotify.as_deref(), Some("0000000000000000000001"), "the other release untouched");
        assert!(set_release_spotify(&dir, "miossec", "Miossec", "r-baiser", "6ZXjvcWZlVuR3QffDcdjvh").is_err(), "the same id twice");
        set_release_spotify(&dir, "miossec", "Miossec", "r-boire", "0000000000000000000002").expect("replaced");
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text.matches("spotify = ").count(), 2);
        assert!(text.contains("spotify = \"0000000000000000000002\"") && !text.contains("0000000000000000000001"));
        let unknown = set_release_spotify(&dir, "miossec", "Miossec", "t1", "6ZXjvcWZlVuR3QffDcdjvh").err();
        assert_eq!(unknown.as_deref(), Some("Miossec's discography has no release t1"), "a track's mbid is no release");
        assert!(set_release_spotify(&dir, "nobody", "Nobody", "r-baiser", "6ZXjvcWZlVuR3QffDcdjvh").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_insertion_touches_nothing_else() {
        let out = insert_into_array(CARD, "tops", "  \"Push\",");
        assert!(out.contains("format = 1"));
        assert!(out.contains("mbid = \"abc\""));
        assert!(out.contains("  \"A Forest\",\n  \"Lullaby\",\n  \"Push\",\n]"));
        // and the other arrays do not move
        assert!(out.contains("{ to = \"joy-division\", type = \"scene\" },"));
    }

    #[test]
    fn a_missing_array_is_created_at_the_end_of_the_card() {
        let out = insert_into_array(CARD, "doors", "  { track = \"A Forest\" },");
        assert!(out.trim_end().ends_with("doors = [\n  { track = \"A Forest\" },\n]"));
        assert!(out.contains("tops = ["));
    }

    #[test]
    fn the_bounds_of_the_right_array() {
        let (from, to) = array_span(CARD, "tops").expect("tops");
        assert!(CARD[from..to].contains("A Forest"));
        assert!(!CARD[from..to].contains("joy-division"));
    }

    /// The real risk of a textual patch: producing a TOML nobody can read
    /// back. After every insertion, the card must still load as a card.
    #[test]
    fn the_card_stays_readable_after_each_edit() {
        let mut text = CARD.to_string();
        text = insert_into_array(&text, "tops", "  \"Push\",");
        text = insert_into_array(
            &text,
            "doors",
            &door_line("A Forest", &["post-punk".into(), "atmospherique".into()]),
        );
        text = insert_into_array(&text, "links", "  { to = \"siouxsie\", type = \"member\" },");

        let card: crate::catalog::Card =
            toml::from_str(&text).expect("the card must still parse");
        assert_eq!(card.name, "The Cure");
        assert!(card.tops.contains(&"Push".to_string()));
        assert!(card.tops.contains(&"A Forest".to_string()));
        assert_eq!(card.doors.len(), 1);
        assert_eq!(card.doors[0].track, "A Forest");
        assert_eq!(card.doors[0].to, vec!["post-punk", "atmospherique"]);
        assert_eq!(card.links.len(), 2);
        assert!(card.links.iter().any(|l| l.to == "siouxsie" && l.kind == "member"));
    }

    /// Regenerating under another MBID says so; under the same one — a
    /// re-harvest — the learned of the artist has no reason to go.
    #[test]
    fn a_regeneration_knows_whether_the_identity_moved() {
        let dir = std::env::temp_dir().join(format!("forkstify-regen-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("cards")).expect("temp dir");
        std::fs::write(card_path(&dir, "the-cure"), CARD).expect("card");
        let other = CARD.replace("mbid = \"abc\"", "mbid = \"def\"");
        let (edit, moved) = regenerate_card(&dir, "the-cure", "The Cure", &other, 2, 1, "The Cure").expect("edit");
        assert!(moved);
        assert!(edit.body.as_deref().unwrap_or("").contains("Was The Cure (abc)"), "{:?}", edit.body);
        // the same MBID again: a re-harvest, the identity stands
        let (_, moved) = regenerate_card(&dir, "the-cure", "The Cure", &other, 2, 1, "The Cure").expect("edit");
        assert!(!moved);
        assert!(regenerate_card(&dir, "nobody", "Nobody", CARD, 0, 0, "x").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 0026 at a birth: the `audience` link from a card sharing a genre
    /// with the newborn becomes `similar`, on disk and in memory, and the
    /// commit says so; the one from a card that shares none stays.
    #[test]
    fn a_birth_confirms_the_audience_that_shares_a_genre() {
        let dir = std::env::temp_dir().join(format!("forkstify-audience-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("cards")).expect("temp dir");
        let card = |name: &str, tags: &str| {
            format!("format = 1\nname = \"{name}\"\nmbid = \"x\"\n\ntags = [{tags}]\n\nlinks = [\n  {{ to = \"duster\", type = \"audience\" }},\n  {{ to = \"low\", type = \"audience\" }},\n]\n")
        };
        let codeine = card("Codeine", "\"slowcore\", \"us\"");
        let zebda = card("Zebda", "\"ska\", \"fr\"");
        std::fs::write(card_path(&dir, "codeine"), &codeine).expect("card");
        std::fs::write(card_path(&dir, "zebda"), &zebda).expect("card");
        let mut cards = std::collections::HashMap::from([
            ("codeine".to_string(), toml::from_str::<crate::catalog::Card>(&codeine).expect("card")),
            ("zebda".to_string(), toml::from_str::<crate::catalog::Card>(&zebda).expect("card")),
        ]);
        let mut edit = create_card(&dir, "duster", "Duster", "format = 1\nname = \"Duster\"\nmbid = \"y\"\n", 0, 0).expect("born");
        let tags = vec!["slowcore".to_string(), "us".to_string()];
        let retyped = confirm_audience(&dir, &mut edit, "duster", &tags, &mut cards).expect("confirmed");

        assert_eq!(retyped, vec!["codeine".to_string()]);
        let on_disk = std::fs::read_to_string(card_path(&dir, "codeine")).expect("card");
        assert!(on_disk.contains("{ to = \"duster\", type = \"similar\" },"), "{on_disk}");
        assert!(on_disk.contains("{ to = \"low\", type = \"audience\" },"), "the other link moves not: {on_disk}");
        assert_eq!(std::fs::read_to_string(card_path(&dir, "zebda")).expect("card"), zebda);
        assert!(cards["codeine"].links.iter().any(|l| l.to == "duster" && l.kind == "similar"));
        assert!(cards["zebda"].links.iter().all(|l| l.kind == "audience"));
        assert_eq!(edit.also, vec![card_path(&dir, "codeine")]);
        // a card the pipeline wrote is committed as such (0025)
        assert_eq!(edit.kind, "generate");
        assert!(edit.body.as_deref().unwrap_or("").contains("audience → similar, a genre in common: Codeine"), "{:?}", edit.body);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// `:suggest`, accepted as a card link: one line, as 0010 writes them,
    /// the note last; a second link to the same artist is refused.
    #[test]
    fn a_suggested_link_is_one_line_in_the_card() {
        let dir = std::env::temp_dir().join(format!("forkstify-add-link-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("cards")).expect("temp dir");
        std::fs::write(card_path(&dir, "the-cure"), CARD).expect("card");
        let edit = add_link(&dir, "the-cure", "siouxsie", "influence", Some(3), "Gothic post-punk, \"dark\" guitars.", "s".into(), "b".into())
            .expect("written");
        assert_eq!(edit.body.as_deref(), Some("b"));
        let text = std::fs::read_to_string(card_path(&dir, "the-cure")).expect("card");
        assert!(
            text.contains("  { to = \"joy-division\", type = \"scene\" },\n  { to = \"siouxsie\", type = \"influence\", proximity = 3, note = \"Gothic post-punk, \\\"dark\\\" guitars.\" },\n]"),
            "{text}"
        );
        assert!(toml::from_str::<crate::catalog::Card>(&text).is_ok(), "{text}");
        assert!(add_link(&dir, "the-cure", "siouxsie", "scene", None, "", "s".into(), "b".into()).is_err());

        // an `audience` line there is promoted in place, not duplicated
        let with_audience = CARD.replace("{ to = \"joy-division\", type = \"scene\" }", "{ to = \"joy-division\", type = \"audience\" }");
        std::fs::write(card_path(&dir, "the-cure"), &with_audience).expect("card");
        add_link(&dir, "the-cure", "joy-division", "scene", Some(4), "Same Manchester gloom.", "s".into(), "b".into()).expect("promoted");
        let text = std::fs::read_to_string(card_path(&dir, "the-cure")).expect("card");
        assert_eq!(text.matches("joy-division").count(), 1, "{text}");
        assert!(text.contains("  { to = \"joy-division\", type = \"scene\", proximity = 4, note = \"Same Manchester gloom.\" },"), "{text}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The app's card edits a link in place, or takes it out: one line
    /// each time, the card still reads.
    #[test]
    fn a_link_is_edited_or_removed_in_place() {
        let dir = std::env::temp_dir().join(format!("forkstify-edit-link-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("cards")).expect("temp dir");
        std::fs::write(card_path(&dir, "the-cure"), CARD).expect("card");
        replace_link(&dir, "the-cure", "joy-division", "influence", Some(4), "Same gloom.", "s".into()).expect("edited");
        let text = std::fs::read_to_string(card_path(&dir, "the-cure")).expect("card");
        assert!(text.contains("  { to = \"joy-division\", type = \"influence\", proximity = 4, note = \"Same gloom.\" },"), "{text}");
        assert!(toml::from_str::<crate::catalog::Card>(&text).is_ok(), "{text}");
        remove_link(&dir, "the-cure", "joy-division", "s".into()).expect("removed");
        let text = std::fs::read_to_string(card_path(&dir, "the-cure")).expect("card");
        assert!(!text.contains("joy-division"), "{text}");
        assert!(toml::from_str::<crate::catalog::Card>(&text).is_ok(), "{text}");
        assert!(remove_link(&dir, "the-cure", "joy-division", "s".into()).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A title with quotes or an apostrophe must not break the card.
    #[test]
    fn a_tricky_title_still_goes_through() {
        let text = insert_into_array(CARD, "tops", &format!("  {},", quoted("L'\"autre\" titre")));
        let card: crate::catalog::Card = toml::from_str(&text).expect("lisible");
        assert!(card.tops.contains(&"L'\"autre\" titre".to_string()));
    }

    #[test]
    fn quotes_are_escaped() {
        assert_eq!(quoted("A \"Forest\""), "\"A \\\"Forest\\\"\"");
    }
}

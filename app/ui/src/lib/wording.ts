// The app's words for what the core says (0033 §4): reasons and notices
// are values; here is how the app puts them, in English. The terminal has
// its own (`src/wording.rs`): the same sense, without the keys. Every
// sentence goes through `t()` (0058): what these return is already in the
// listener's language — callers do not wrap it again.
import { t, plural, fill } from "./i18n/index.svelte";
import type { Notice } from "./bindings/Notice";
import type { Reason } from "./bindings/Reason";
import type { Source } from "./bindings/Source";
import type { Why } from "./bindings/Why";

const LABELS: Record<string, string> = {
  mine: "your link",
  member: "shared members",
  collab: "collaboration",
  similar: "similar",
  family: "family ties",
  scene: "same scene",
  influence: "influence",
  audience: "same listeners",
};

const PATCH_KINDS: Record<string, string> = {
  label: "a label",
  scene: "a scene",
  era: "an era",
  "family-tree": "a family tree",
  style: "a style",
};

/** A patch's kind (0069), in words: "a family tree". */
export function patchKind(kind: string): string {
  return PATCH_KINDS[kind] ? t(PATCH_KINDS[kind]) : kind;
}

/** A link type in words. */
export function label(kind: string): string {
  return LABELS[kind] ? t(LABELS[kind]) : kind;
}

const tags = (shared: string[]) => (shared.length ? ` · ${t("shared tags: {tags}", { tags: shared.join(", ") })}` : "");
const note = (n: string | null) => (n ? ` — ${n}` : "");

/** A reason, in one sentence (the project's rule). */
export function reason(r: Reason): string {
  if (r === "Universe") return t("stay within the journey's universe");
  if (r === "Inserted") return t("inserted by you");
  if (r === "InPatch") return t("in the patch");
  if ("Link" in r && r.Link.kind === "patch" && r.Link.patch)
    return `${t("via the patch {name}", { name: r.Link.patch })}${note(r.Link.note)}${tags(r.Link.shared_tags)}`;
  if ("Link" in r) {
    const via = r.Link.patch ? ` · ${t("via the patch {name}", { name: r.Link.patch })}` : "";
    return `${label(r.Link.kind)}${note(r.Link.note)}${tags(r.Link.shared_tags)}${via}`;
  }
  if ("Via" in r) return t("via {artist}: {reason}", { artist: r.Via.artist, reason: reason(r.Via.reason) });
  if ("Backed" in r) return `${reason(r.Backed.reason)} · ${t("linked to {n} artists of the branch", { n: r.Backed.artists })}`;
  if ("Close" in r) return `${t("close to the branch's center ({score})", { score: r.Close.score.toFixed(2) })}${tags(r.Close.shared_tags)}`;
  if ("WanderTo" in r) return t("wander — to {artist}, as asked", { artist: r.WanderTo.artist });
  if ("WanderFar" in r) return t("wander — far from the journey ({score})", { score: r.WanderFar.score.toFixed(2) });
  if ("Album" in r) {
    // a journey by album (0063): whose album, then how it stands with you
    const a = r.Album;
    const whose = a.from
      ? a.kind ? t("tied to {artist} ({kind})", { artist: a.from, kind: label(a.kind) }) : t("tied to {artist}", { artist: a.from })
      : t("another album of the artist");
    const when = a.liked ? t("liked")
      : a.days === null ? t("never listened to whole")
      : a.days === 0 ? t("listened to today")
      : t("listened to {n} days ago", { n: a.days });
    return `${whose} · ${when}`;
  }
  return `${label(r.Gap.kind)}${note(r.Gap.note)} · ${t("around {artist}", { artist: r.Gap.around })}`;
}

/** Where a reason comes from: a written link, the vectors, or what a
 * service reports (0026) — the colour of its gauge. */
export function nature(r: Reason): "cat" | "vec" | "aud" {
  if (typeof r === "string") return "cat";
  if ("Via" in r) return nature(r.Via.reason);
  if ("Backed" in r) return nature(r.Backed.reason);
  if ("Close" in r || "WanderFar" in r) return "vec";
  if ("Link" in r && r.Link.kind === "audience") return "aud";
  if ("Gap" in r && r.Gap.kind === "audience") return "aud";
  return "cat";
}

/** A source's glyph, as the terminal prints it. */
export function mark(source: Source): string {
  return { Top: "♪", Liked: "♥", Door: "↳", Outside: "+", Tail: "·", Offmap: "~" }[source];
}

/** The comfort dial's words, as the terminal says them (0001): 5 is the
 * cocoon, 0 exploration. The English words: shown through `t()`. */
export const COMFORT = ["exploration", "adventurous", "curious", "balanced", "careful", "cocoon"];

/** A notice in one line — the app's words, no keys. */
export function notice(n: Notice): string {
  if (typeof n === "string") {
    const said = ({
      AtFirstTrack: "already at the first track",
      DeadEnd: "dead end — go back a branch, or start somewhere else",
      SoundLost: "Spotify's session was lost — opening it again…",
      BranchesAlwaysShown: "the branches are always shown",
      UnreadableUri: "unreadable Spotify address — not playing",
      OffCatalog: "off the catalog — the branches start again from the last artist it knows",
      Stopped: "stopped",
      OnlyQueuedMoves: "only what is up next can be moved",
      OnlyQueuedRemoves: "only what is up next can be removed",
      NothingPlaying: "nothing is playing",
      ChoiceNotUnderstood: "no such branch",
      WanderNoJourney: "a wander starts from a journey",
      WanderNowhere: "nowhere far enough to wander — everything near is played",
      AtSeed: "already at the seed",
      NothingUnderNeedle: "nothing is playing",
      CatalogBusy: "the catalog is busy — one gesture at a time",
      GenerateUsage: "give an artist's name to make their card",
    } as Record<string, string>)[n];
    return said ? t(said) : n;
  }
  const [kind, v] = Object.entries(n)[0] as [string, any];
  switch (kind) {
    case "Skipped": {
      const why = { UnreadableUri: "unreadable address", NotOnSpotify: "not on Spotify", Refused: "Spotify would not play it here", Silent: "nothing came out" }[v.why as string];
      return t("{title} — {artist}: {why}, skipped", { title: v.title, artist: v.artist, why: why ? t(why) : v.why });
    }
    case "Interrupted":
      return t(v.sound_alive
        ? "playback interrupted: {why}. The track stays first in line — it will be tried again."
        : "playback interrupted: {why}. The track stays first in line — the session opens again by itself.", { why: v.why });
    case "NothingWouldPlay": return t("nothing would play — {n} branches in a row went silent; tracks may be unavailable in your region", { n: v.branches });
    case "OnlyGaps": return plural(v.count, "nothing to play right away — {n} card to make", "nothing to play right away — {n} cards to make");
    case "SoundRetry": return t("Spotify's session — {why}; trying again in {n}s", { why: v.why, n: v.wait_secs });
    case "SoundBack": return v.paused ? t("Spotify's session is back (paused)") : t("Spotify's session is back");
    case "Playing": return `${v.title} — ${v.artist}`;
    case "NoCardYet": return t("{artist} has no card yet — its card is on its way", { artist: v.artist });
    case "EncoreShort": {
      const why = v.why === "TailComing" ? t("its discography is coming, ask again in a moment")
        : v.why === "CocoonClosed" ? t("the long tail is closed at this comfort")
        : v.why === "TailExhausted" ? t("everything has played")
        : v.why.TailFailed;
      return v.served === 0
        ? t("nothing unplayed left from {name} — {why}", { name: v.name, why })
        : t("only {n} from {name} — {why}", { n: v.served, name: v.name, why });
    }
    case "GapHasCard": return t("branch {n} already has its card", { n: v.n });
    case "NothingToPlayFrom": return t("nothing to play from {name}", { name: v.name });
    case "WanderUnknown": return t("no \"{target}\" in the catalog", { target: v.target });
    case "WanderNothingOf": return t("nothing of {name} left to play — the branches stay as they were", { name: v.name });
    case "Wandering": return v.to ? t("wandering to {artist}", { artist: v.to }) : t("wandering far from the journey");
    case "Rerolled": return v.from_playlist ? t("branches from the journey again") : t("other branches");
    case "CardExists": return t("{name} already has a card", { name: v.name });
    case "CardUnderway": return t("{name}'s card is already being made", { name: v.name });
    case "GeneratingCard": return v.was
      ? t("remaking {name}'s card (was {was})…", { name: v.name, was: v.was })
      : t("making {name}'s card — a few seconds…", { name: v.name });
    case "CardUnderwayRetry": return t("{artist}'s card is being made — try again in a moment", { artist: v.artist });
    case "NothingToLearn": return t("{artist} is off the catalog — nothing to learn", { artist: v.artist });
    case "TrackLiked": return `♥ ${v.title} — ${t("more often")}`;
    case "TrackUnliked": return `♡ ${v.title} — ${t("like removed")}`;
    case "TrackSkipped": return `${v.title} — ${v.then === "MovedOn" ? t("less often, skipped") : v.then === "Dequeued" ? t("less often, out of the queue") : t("less often")}`;
    case "TrackBanned": return `${v.title} — ${t("never again")}`;
    case "TrackMarked": return `${v.title} — ${t("set aside")}`;
    case "MarkFailed": return t("not set aside: {why}", { why: v.why });
    case "ArtistMore": return `${v.artist} — ${t("more often")}`;
    case "ArtistLess": return `${v.artist} — ${t("less often")}`;
    case "ArtistExcluded": return `${v.artist} — ${plural(v.removed, "excluded: out of your forkstify ({n} track out of the queue)", "excluded: out of your forkstify ({n} tracks out of the queue)")}`;
    case "ArtistIncluded": return `${v.artist} — ${t("included again, proposed and played again")}`;
    case "ArtistAdded": return `${v.artist} — ${t("added to your forkstify")}`;
    case "ArtistWithdrawn": return `${v.artist} — ${t("out of your forkstify, back to discover")}`;
    case "SpotifyIdNotFound": return t("{name}: no Spotify id found for sure — its albums cannot be matched; paste its Spotify link on its card", { name: v.name });
    case "IdNotUnderstood": return t("not a {what} link nor id: {text}", { what: v.what, text: v.text });
    case "AlbumIdNotUnderstood": return t("not a Spotify album link nor id: {text}", { text: v.text });
    case "RecordIdNotUnderstood": return t("not a MusicBrainz page of a record: {text}", { text: v.text });
    case "RecordNotAdded": return t("{name}: record not added — {why}", { name: v.name, why: t(v.why) });
    case "ReleaseUnknown": return t("{name}'s discography has no such release", { name: v.name });
    case "ArtistUnliked": return `${v.artist} — ${t("out of the liked")}`;
    case "PatchApplied": return v.aside === 0
      ? t("patch {name} applied", { name: v.name })
      : `${t("patch {name} applied", { name: v.name })} — ${plural(v.aside, "{n} link left aside, an artist having no card here", "{n} links left aside, an artist having no card here")}`;
    case "PatchRemoved": return t("patch {name} taken off", { name: v.name });
    case "PatchMissingCards": return t("patch {name} not applied — no card here for {missing}", { name: v.name, missing: v.missing.join(", ") });
    case "PatchUpdated": return t("patch {name} at version {version}", { name: v.name, version: v.version });
    case "PatchLatest": return t("patch {name}: already the latest version", { name: v.name });
    case "PatchMade": return v.only_here === 0
      ? t("patch {name} written, version {version}", { name: v.name, version: v.version })
      : `${t("patch {name} written, version {version}", { name: v.name, version: v.version })} — ${plural(v.only_here, "{n} of its cards is only here: it goes with the patch when proposed", "{n} of its cards are only here: they go with the patch when proposed")}`;
    case "PatchUnchanged": return t("patch {name}: nothing changed, its version stays", { name: v.name });
    case "Edited": return v.not_committed
      ? `${v.summary} — ${t("written, not committed ({why})", { why: v.not_committed })}`
      : `${v.summary} — ${t("saved")}`;
    case "NothingDone": return t("nothing done: {why}", { why: v.why });
    case "Queued": {
      const what = v.count > 1 ? fill(plural(v.count - 1, "{title} and {n} more|one", "{title} and {n} more"), { title: v.title }) : v.title;
      return `${what} — ${v.next ? t("plays next") : t("added to the queue")}`;
    }
    case "Synced": return t("synced: {word}", { word: v.word });
    case "SyncFailed": return t("not synced: {why} — tried again later", { why: v.why });
    case "NothingToSuggest": return t("{name}: every artist you like is already tied to it, or dismissed", { name: v.name });
    case "Suggested": return v.count
      ? fill(plural(v.count, "{n} suggestion from Claude for {name}", "{n} suggestions from Claude for {name}"), { name: v.name })
      : t("nothing close enough for {name} among your artists, says Claude", { name: v.name });
    case "SuggestFailed": return t("Claude could not suggest for {name}: {why}", { name: v.name, why: v.why });
    case "Linked": return `${v.from} → ${v.to} — ${t("your link, strength {n}", { n: v.strength })}`;
    case "Unlinked": return `${v.from} → ${v.to} — ${t("unlinked, for you")}`;
    case "LinkReset": return `${v.from} → ${v.to} — ${t("back to the shared catalog's link")}`;
    case "TopsSet": return `${v.name} — ${t("your top tracks: {what}", { what: [v.added ? t("{n} added", { n: v.added }) : "", v.removed ? t("{n} taken out", { n: v.removed }) : ""].filter(Boolean).join(", ") })}`;
    case "TopsReset": return `${v.name} — ${t("back to the shared catalog's top tracks")}`;
    case "WholeAlbum": return `${v.name} — ${t("the whole album")}`;
    case "DiscographyMatched": return t("{name}'s discography — {n} tracks found on Spotify", { name: v.name, n: v.count });
    case "NothingPlayable": return t("{name} — nothing playable on Spotify", { name: v.name });
    case "DiscographyNoMatch": return t("{name}'s discography — nothing found on Spotify", { name: v.name });
    case "DiscographyFailed": return t("{name}'s discography — {why}", { name: v.name, why: v.why });
    case "ReleasesFailed": return t("{name}'s discography could not be fetched: {why}", { name: v.name, why: t(v.why) });
    case "ReleasesCommitted": return t(plural(v.n, "{name}'s discography — {n} release from MusicBrainz", "{name}'s discography — {n} releases from MusicBrainz"), { name: v.name });
    case "NoReleases": return t("{name}'s discography — MusicBrainz has no release, only the top tracks play", { name: v.name });
    case "AlbumFailed": return t("the album of {title} — {why}", { title: v.title, why: v.why });
    case "AlbumEmpty": return t("the album of {title} — nothing playable", { title: v.title });
    case "CardEdited": return v.not_committed
      ? t("{name}'s card is edited, but not saved in git: {why}", { name: v.name, why: v.not_committed })
      : t("{name}'s card is edited", { name: v.name });
    case "CardUnreadable": return t("{name}'s card does not read: {why}", { name: v.name, why: v.why });
    case "CardExistsRegenerate": return t("{name} already has a card", { name: v.name });
    case "CatalogNotReloaded": return t("the catalog could not be read again: {why} — relaunch forkstify", { why: v.why });
    case "GenerationFailed": return `${v.name} — ${v.why}`;
    case "ModelDownloading": return t("first card: the model is downloading (241 MB)…");
    case "AdoptFailed": return t("{name}'s card — {why}", { name: v.name, why: v.why });
    case "CardGenerated": return v.was ? t("{name}'s card remade", { name: v.name }) : t("{name}'s card is ready", { name: v.name });
    case "CardReadyBranch": return t("{name}'s card is ready — branch {n}", { name: v.name, n: v.n });
    case "CardReadyNothing": return t("{name}'s card is ready, but nothing of it plays yet", { name: v.name });
    case "CatalogWorking": {
      const said = ({ Diff: "comparing with the shared catalog…", Propose: "proposing to the shared catalog…", Update: "bringing the shared catalog's changes in…" } as Record<string, string>)[v.gesture];
      return t(said ?? "the catalog is working…");
    }
    case "CatalogFailed": return v.why;
    case "CatalogUpdated": return v.word;
    case "ProposalUpdated": return t("your proposal is updated — {url}", { url: v.url });
    case "ProposalInBrowser": return plural(v.count, "{n} card pushed — finish the pull request in your browser", "{n} cards pushed — finish the pull request in your browser");
    case "PullRequestOpened": return t("pull request opened — {url}", { url: v.url });
    case "PullRequestFailed": return t("the pull request was not opened: {why}", { why: v.why });
    case "Failed": return v.why;
    default: return kind;
  }
}


/** The kind of a door of the home (0061), as its reason says. */
export function doorKind(why: Why): string {
  if (why === "ToDiscover") return t("to discover");
  if (why === "NeverPlayed") return t("never played");
  if ("Familiarity" in why) return t("a regular");
  if ("Neglected" in why) return t("not played for a while");
  if ("Added" in why) return t("new in my catalog");
  if ("Far" in why) return t("far from your habits");
  return t("a track to start from");
}

/** Why a door is on the home. */
export function door(why: Why): string {
  if (why === "NeverPlayed") return t("in the catalog, never played");
  if (why === "ToDiscover") return t("nobody decided on it yet");
  if ("Far" in why)
    return why.Far.hops === 1
      ? t("little known, one link from {from}", { from: why.Far.from })
      : t("little known, {n} links from {from}", { n: why.Far.hops, from: why.Far.from });
  if ("Added" in why) return why.Added.days === 0 ? t("added today") : plural(why.Added.days, "added {n} day ago", "added {n} days ago");
  if ("Familiarity" in why) return t("familiarity {n}%", { n: Math.round(why.Familiarity * 100) });
  if ("TrackSeed" in why) return t("a track: it plays, then the branches fork from {artist}", { artist: why.TrackSeed.artist });
  return t("last played {n} months ago", { n: why.Neglected.months });
}

export function plays(n: number): string {
  return n === 0 ? t("never played") : plural(n, "{n} play", "{n} plays");
}

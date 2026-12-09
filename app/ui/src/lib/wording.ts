// The app's words for what the core says (0033 §4): reasons and notices
// are values; here is how the app puts them, in English. The terminal has
// its own (`src/wording.rs`): the same sense, without the keys.
import type { Notice } from "./bindings/Notice";
import type { Reason } from "./bindings/Reason";
import type { Source } from "./bindings/Source";
import type { Why } from "./bindings/Why";
import type { Block } from "./bindings/Block";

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

/** A link type in words. */
export function label(kind: string): string {
  return LABELS[kind] ?? kind;
}

const tags = (shared: string[]) => (shared.length ? ` · shared tags: ${shared.join(", ")}` : "");
const note = (n: string | null) => (n ? ` — ${n}` : "");

/** A reason, in one sentence (the project's rule). */
export function reason(r: Reason): string {
  if (r === "Universe") return "stay within the journey's universe";
  if (r === "Inserted") return "inserted by you";
  if ("Link" in r) return `${label(r.Link.kind)}${note(r.Link.note)}${tags(r.Link.shared_tags)}`;
  if ("Via" in r) return `via ${r.Via.artist}: ${reason(r.Via.reason)}`;
  if ("Backed" in r) return `${reason(r.Backed.reason)} · linked to ${r.Backed.artists} artists of the branch`;
  if ("Close" in r) return `close to the branch's center (${r.Close.score.toFixed(2)})${tags(r.Close.shared_tags)}`;
  if ("WanderTo" in r) return `wander — to ${r.WanderTo.artist}, as asked`;
  if ("WanderFar" in r) return `wander — far from the journey (${r.WanderFar.score.toFixed(2)})`;
  return `${label(r.Gap.kind)}${note(r.Gap.note)} · around ${r.Gap.around}`;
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
 * cocoon, 0 exploration. */
export const COMFORT = ["exploration", "adventurous", "curious", "balanced", "careful", "cocoon"];

/** A notice in one line — the app's words, no keys. */
export function notice(n: Notice): string {
  if (typeof n === "string") {
    return ({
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
    } as Record<string, string>)[n] ?? n;
  }
  const [kind, v] = Object.entries(n)[0] as [string, any];
  switch (kind) {
    case "Skipped": {
      const why = { UnreadableUri: "unreadable address", NotOnSpotify: "not on Spotify", Refused: "Spotify would not play it here", Silent: "nothing came out" }[v.why as string];
      return `${v.title} — ${v.artist}: ${why}, skipped`;
    }
    case "Interrupted":
      return `playback interrupted: ${v.why}. The track stays first in line — ${v.sound_alive ? "it will be tried again" : "the session opens again by itself"}.`;
    case "NothingWouldPlay": return `nothing would play — ${v.branches} branches in a row went silent; tracks may be unavailable in your region`;
    case "OnlyGaps": return `nothing to play right away — ${v.count} card(s) to make`;
    case "SoundRetry": return `Spotify's session — ${v.why}; trying again in ${v.wait_secs}s`;
    case "SoundBack": return v.paused ? "Spotify's session is back (paused)" : "Spotify's session is back";
    case "Playing": return `${v.title} — ${v.artist}`;
    case "NoCardYet": return `${v.artist} has no card yet — its card is on its way`;
    case "EncoreShort": {
      const why = v.why === "TailComing" ? "its discography is coming, ask again in a moment"
        : v.why === "CocoonClosed" ? "the long tail is closed at this comfort"
        : v.why === "TailExhausted" ? "everything has played"
        : v.why.TailFailed;
      return v.served === 0 ? `nothing unplayed left from ${v.name} — ${why}` : `only ${v.served} from ${v.name} — ${why}`;
    }
    case "GapHasCard": return `branch ${v.n} already has its card`;
    case "NothingToPlayFrom": return `nothing to play from ${v.name}`;
    case "WanderUnknown": return `no "${v.target}" in the catalog`;
    case "WanderNothingOf": return `nothing of ${v.name} left to play — the branches stay as they were`;
    case "Wandering": return v.to ? `wandering to ${v.to}` : "wandering far from the journey";
    case "Rerolled": return v.from_playlist ? "branches from the journey again" : "other branches";
    case "CardExists": return `${v.name} already has a card`;
    case "CardUnderway": return `${v.name}'s card is already being made`;
    case "GeneratingCard": return v.was ? `remaking ${v.name}'s card (was ${v.was})…` : `making ${v.name}'s card — a few seconds…`;
    case "CardUnderwayRetry": return `${v.artist}'s card is being made — try again in a moment`;
    case "NothingToLearn": return `${v.artist} is off the catalog — nothing to learn`;
    case "TrackLiked": return `♥ ${v.title} — more often`;
    case "TrackUnliked": return `♡ ${v.title} — like removed`;
    case "TrackSkipped": return `${v.title} — less often${v.then === "MovedOn" ? ", skipped" : v.then === "Dequeued" ? ", out of the queue" : ""}`;
    case "TrackBanned": return `${v.title} — never again`;
    case "TrackMarked": return `${v.title} — set aside`;
    case "MarkFailed": return `not set aside: ${v.why}`;
    case "ArtistMore": return `${v.artist} — more often`;
    case "ArtistLess": return `${v.artist} — less often`;
    case "ArtistExcluded": return `${v.artist} — excluded: out of your forkstify (${v.removed} track(s) out of the queue)`;
    case "ArtistIncluded": return `${v.artist} — included again, proposed and played again`;
    case "ArtistAdded": return `${v.artist} — added to your forkstify`;
    case "SpotifyIdNotFound": return `${v.name}: no Spotify id found for sure — its albums cannot be matched; paste its Spotify link on its card`;
    case "IdNotUnderstood": return `not a ${v.what} link nor id: ${v.text}`;
    case "ArtistUnliked": return `${v.artist} — out of the liked`;
    case "Edited": return v.not_committed ? `${v.summary} — written, not committed (${v.not_committed})` : `${v.summary} — saved`;
    case "NothingDone": return `nothing done: ${v.why}`;
    case "Queued": return `${v.title}${v.count > 1 ? ` and ${v.count - 1} more` : ""} — ${v.next ? "plays next" : "added to the queue"}`;
    case "Synced": return `synced: ${v.word}`;
    case "SyncFailed": return `not synced: ${v.why} — tried again later`;
    case "NothingToSuggest": return `${v.name}: every artist you like is already tied to it, or dismissed`;
    case "Suggested": return v.count ? `${v.count} suggestion(s) from Claude for ${v.name}` : `nothing close enough for ${v.name} among your artists, says Claude`;
    case "SuggestFailed": return `Claude could not suggest for ${v.name}: ${v.why}`;
    case "Linked": return `${v.from} → ${v.to} — your link, strength ${v.strength}`;
    case "Unlinked": return `${v.from} → ${v.to} — unlinked, for you`;
    case "LinkReset": return `${v.from} → ${v.to} — back to the shared catalog's link`;
    case "TopsSet": return `${v.name} — your top tracks: ${[v.added ? `${v.added} added` : "", v.removed ? `${v.removed} taken out` : ""].filter(Boolean).join(", ")}`;
    case "TopsReset": return `${v.name} — back to the shared catalog's top tracks`;
    case "WholeAlbum": return `${v.name} — the whole album`;
    case "DiscographyMatched": return `${v.name}'s discography — ${v.count} tracks found on Spotify`;
    case "DiscographyNoMatch": return `${v.name}'s discography — nothing found on Spotify`;
    case "DiscographyFailed": return `${v.name}'s discography — ${v.why}`;
    case "GenerationFailed": return `${v.name} — ${v.why}`;
    case "ModelDownloading": return `first card: the model is downloading (241 MB)…`;
    case "AdoptFailed": return `${v.name}'s card — ${v.why}`;
    case "CardGenerated": return v.was ? `${v.name}'s card remade` : `${v.name}'s card is ready`;
    case "CardReadyBranch": return `${v.name}'s card is ready — branch ${v.n}`;
    case "CardReadyNothing": return `${v.name}'s card is ready, but nothing of it plays yet`;
    case "CatalogWorking": return ({ Diff: "comparing with the shared catalog…", Propose: "proposing to the shared catalog…", Update: "bringing the shared catalog's changes in…" } as Record<string, string>)[v.gesture] ?? "the catalog is working…";
    case "CatalogFailed": return v.why;
    case "ProposalUpdated": return `your proposal is updated — ${v.url}`;
    case "ProposalInBrowser": return `${v.count} card(s) pushed — finish the pull request in your browser`;
    case "PullRequestOpened": return `pull request opened — ${v.url}`;
    case "PullRequestFailed": return `the pull request was not opened: ${v.why}`;
    case "Failed": return v.why;
    default: return kind;
  }
}


/** A home block's title and what it means. */
export function block(b: Block): [string, string] {
  return {
    Regulars: ["your regulars", "what you play most"],
    NeverPlayed: ["never played", "cards in the catalog you have not heard here yet"],
    Neglected: ["neglected", "you played them a lot, a while ago"],
  }[b] as [string, string];
}

/** Why a door is on the home. */
export function door(why: Why): string {
  if (why === "NeverPlayed") return "in the catalog, never played";
  if ("Familiarity" in why) return `familiarity ${Math.round(why.Familiarity * 100)}%`;
  if ("TrackSeed" in why) return `a track: it plays, then the branches fork from ${why.TrackSeed.artist}`;
  return `last played ${why.Neglected.months} months ago`;
}

/** Familiarity 0–5 as a bar. */
export function bar(n: number): [string, string] {
  return ["▮".repeat(n), "▯".repeat(5 - n)];
}

export function plays(n: number): string {
  return n === 0 ? "never played" : `${n} play${n > 1 ? "s" : ""}`;
}

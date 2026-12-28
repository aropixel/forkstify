// What the session says, kept for the corner and the history (mockup
// "Notices", Joel, 2026-12-09): a gesture done shows a moment then goes,
// something under way stays until it ends, a failure stays until closed;
// the history keeps the session's last 50, and the sync is a state of the
// header rather than a line.
import type { Command } from "./bindings/Command";
import type { Notice } from "./bindings/Notice";

export type Tone = "done" | "work" | "bad" | "info";
export type Said = {
  id: number;
  /** kept as said, worded when shown: the language may change */
  notice: Notice;
  tone: Tone;
  at: Date;
  /** in the corner now */
  shown: boolean;
  /** what takes it back, when the core offered it */
  undo: Command | null;
  /** a work under way: the notice that ends it carries the same key */
  key: string | null;
};

const BAD = new Set(["Failed", "CatalogFailed", "PullRequestFailed", "GenerationFailed", "AdoptFailed", "DiscographyFailed",
  "SuggestFailed", "MarkFailed", "SyncFailed", "NothingWouldPlay", "Interrupted", "UnreadableUri", "SpotifyIdNotFound",
  "CatalogNotReloaded", "IdNotUnderstood", "AlbumIdNotUnderstood", "RecordIdNotUnderstood", "RecordNotAdded", "ReleaseUnknown", "CardUnreadable", "AlbumFailed", "ReleasesFailed", "Skipped", "PatchMissingCards"]);
/** said but not worth the corner: the history only */
const QUIET = new Set(["Playing", "Synced"]);
const CATALOG_ENDS = new Set(["CatalogFailed", "CatalogUpdated", "CatalogNotReloaded", "ProposalUpdated", "ProposalInBrowser",
  "PullRequestOpened", "PullRequestFailed"]);
const CARD_ENDS = new Set(["CardGenerated", "CardReadyBranch", "CardReadyNothing", "GenerationFailed", "AdoptFailed", "CardExists"]);

/** The card a notice is about, when it names one: it can be opened
 * from the notice (Joel, 2026-12-18). */
export function cardOf(n: Notice): string | null {
  const [, v] = kindOf(n);
  return v && typeof v.slug === "string" ? v.slug : null;
}

const kindOf = (n: Notice): [string, any] => (typeof n === "string" ? [n, null] : (Object.entries(n)[0] as [string, any]));

/** What starts a work, by its key. */
function starts(kind: string, v: any): string | null {
  if (kind === "GeneratingCard" || kind === "CardUnderway") return `card:${v.name}`;
  if (kind === "ModelDownloading") return "model";
  if (kind === "CatalogWorking") return "catalog";
  if (kind === "SoundLost" || kind === "SoundRetry") return "sound";
  return null;
}

/** The works a notice ends. */
function ends(kind: string, v: any): string[] {
  if (CARD_ENDS.has(kind)) return [`card:${v.name}`, "model"];
  if (CATALOG_ENDS.has(kind)) return ["catalog"];
  if (kind === "SoundBack") return ["sound"];
  return [];
}

const LAST = 50;
const SHOWN = 3;
const LINGER = 5000;
const WORK_MAX = 120_000;
let next = 1;

// unseen: the corner's new lines since the history was last opened; unseenBad:
// those among them that failed — only they make the header's badge red
export const said = $state<{ all: Said[]; unseen: number; unseenBad: number; sync: { ok: boolean; notice: Notice; at: Date } | null }>({
  all: [],
  unseen: 0,
  unseenBad: 0,
  sync: null,
});

function hide(id: number) {
  const s = said.all.find((x) => x.id === id);
  if (s) s.shown = false;
}

export function close(id: number) {
  hide(id);
}

export function hear(n: Notice) {
  const [kind, v] = kindOf(n);
  if (kind === "Synced") said.sync = { ok: true, notice: n, at: new Date() };
  if (kind === "SyncFailed") said.sync = { ok: false, notice: n, at: new Date() };
  // what this one ends leaves the corner
  const over = ends(kind, v);
  if (over.length) for (const s of said.all) if (s.shown && s.key && over.includes(s.key)) s.shown = false;
  const key = starts(kind, v);
  // a work said again (a retry) replaces itself
  // (the braces matter: without them the `else` went to the inner `if`,
  // and the failures piled up — Joel, 2026-12-28)
  if (key) {
    for (const s of said.all) if (s.key === key && s.shown) s.shown = false;
  }
  // one of a kind in the corner: the same message again replaces the
  // last rather than stacking on it — the history keeps them all (2026-12-19)
  else {
    for (const s of said.all) if (s.shown && !s.key && kindOf(s.notice)[0] === kind) s.shown = false;
  }
  const tone: Tone = BAD.has(kind) ? "bad" : key ? "work" : kind === "Playing" || kind === "Synced" ? "info" : "done";
  const s: Said = { id: next++, notice: n, tone, at: new Date(), shown: !QUIET.has(kind), undo: null, key };
  said.all = [s, ...said.all].slice(0, LAST);
  if (s.shown && tone !== "info") said.unseen++;
  if (s.shown && tone === "bad") said.unseenBad++;
  // the corner holds a few, failures included: the oldest goes, the
  // history keeps it
  const up = said.all.filter((x) => x.shown);
  for (const x of up.slice(SHOWN)) x.shown = false;
  if (tone === "done") setTimeout(() => hide(s.id), LINGER);
  if (tone === "work") setTimeout(() => hide(s.id), WORK_MAX);
}

/** The core's way back from the gesture just told: beside the last notice. */
export function offer(undo: Command) {
  const last = said.all[0];
  if (last && last.tone === "done") last.undo = undo;
}

export function seen() {
  said.unseen = 0;
  said.unseenBad = 0;
}

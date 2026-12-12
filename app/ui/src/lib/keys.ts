// The keyboard, as the terminal reads it (0015, `docs/keybindings.md`):
// `f` the branch, `e` encore, `t` the track, `a` the artist — the first
// key says what you act on, the next what you do. The app has no
// highlighted row: every gesture aims at what plays (0020's fallback).
// Space plays and pauses here, as it did from the first app (3.2); `?`
// opens this table.
import { searchWeb, send } from "./frontier";
import { go, route } from "./route.svelte";
import type { Command } from "./bindings/Command";
import type { State } from "./bindings/State";

/** One row of the table: the keys as typed, and what they do. The words
 * stay English here: `Shortcuts.svelte` shows them through `t()` (0058). */
export type Key = { keys: string; does: string };
export type Group = { title: string; word: string; keys: Key[] };

/** What the home answers to while it is up (0061): a door, the draw,
 * the journey to resume. */
export type HomeKeys = { door: (n: number) => void; pick: () => void; resume: () => void };
let homeKeys: HomeKeys | null = null;
export function onHomeKeys(keys: HomeKeys | null) {
  homeKeys = keys;
}

export const TABLE: Group[] = [
  { title: "", word: "home", keys: [
    { keys: "1 … 5", does: "start from that door" },
    { keys: "enter", does: "let forkstify pick" },
    { keys: "r", does: "resume the last journey, or back to listening" },
  ] },
  { title: "f", word: "the branch", keys: [
    { keys: "1 … 9", does: "take branch n, after what is already decided" },
    { keys: "fn<n>", does: "…right after this track, the rest kept" },
    { keys: "f!<n>", does: "…right after this track, the rest dropped" },
    { keys: "fg<n>", does: "make the card of a gap, without taking it" },
    { keys: "fr", does: "other branches" },
    { keys: "fw", does: "wander: directions far from the journey" },
    { keys: "fu", does: "back a branch" },
    { keys: "enter", does: "let forkstify choose" },
  ] },
  { title: "e", word: "encore", keys: [
    { keys: "e<n>", does: "n more by this artist, at the end of the queue" },
    { keys: "en<n>", does: "…right after this track, the rest kept" },
    { keys: "e!<n>", does: "…right after this track, the rest dropped" },
  ] },
  { title: "t", word: "the track", keys: [
    { keys: "tl", does: "like — or take the like back" },
    { keys: "ts", does: "less often, and move on" },
    { keys: "tb", does: "never again" },
    { keys: "tm", does: "set aside" },
    { keys: "td", does: "make it a door" },
    { keys: "tA", does: "its album" },
    { keys: "tg", does: "search it on the web" },
  ] },
  { title: "a", word: "the artist", keys: [
    { keys: "al", does: "more often" },
    { keys: "as", does: "less often" },
    { keys: "aa", does: "add to your forkstify" },
    { keys: "ax", does: "exclude from your forkstify" },
    { keys: "ad", does: "its card" },
    { keys: "ag", does: "search them on the web" },
  ] },
  { title: "", word: "playback and screens", keys: [
    { keys: "space  p", does: "pause or play" },
    { keys: "h  l", does: "previous, next track" },
    { keys: "c<0–5>", does: "the comfort zone" },
    { keys: "/", does: "search" },
    { keys: "q", does: "the home" },
    { keys: "r", does: "back to listening" },
    { keys: "alt ←", does: "back to the screen before" },
    { keys: "?", does: "this table" },
    { keys: "esc", does: "forget the keys typed" },
  ] },
];

/** What a complete sequence does; `null` when it is only a prefix, and
 * `undefined` when it means nothing. */
function action(seq: string, view: State | null): (() => void) | null | undefined {
  const cmd = (c: Command) => () => void send(c);
  const digit = (s: string) => (/^[1-9]$/.test(s) ? Number(s) : 0);
  const now = view?.current ?? null;
  const at = view?.past.length ?? 0;
  if (seq === "f" || seq === "fn" || seq === "f!" || seq === "fg" || seq === "e" || seq === "en" || seq === "e!"
    || seq === "t" || seq === "a" || seq === "c") return null;
  // on the home, the digits are its doors, enter its draw, r its journey
  const home = route.screen.name === "home" ? homeKeys : null;
  if (home) {
    if (/^[1-5]$/.test(seq)) return () => home.door(Number(seq));
    if (seq === "Enter") return home.pick;
    // a session playing: back to it, as anywhere else
    if (seq === "r" && !now) return home.resume;
  }
  const n = digit(seq.slice(-1));
  if (digit(seq)) return cmd({ Fork: { branch: n, when: "EndOfBranch" } });
  if (n && /^f\d$/.test(seq)) return cmd({ Fork: { branch: n, when: "EndOfBranch" } });
  if (n && seq.startsWith("fn")) return cmd({ Fork: { branch: n, when: "Now" } });
  if (n && seq.startsWith("f!")) return cmd({ Fork: { branch: n, when: "NowForce" } });
  if (n && seq.startsWith("fg")) return cmd({ GenerateGap: { n } });
  if (n && /^e\d$/.test(seq)) return cmd({ Encore: { row: null, count: n, when: "EndOfBranch" } });
  if (n && seq.startsWith("en")) return cmd({ Encore: { row: null, count: n, when: "Now" } });
  if (n && seq.startsWith("e!")) return cmd({ Encore: { row: null, count: n, when: "NowForce" } });
  if (/^c[0-5]$/.test(seq)) return cmd({ Comfort: { value: Number(seq[1]) } });
  const track = (gesture: "Like" | "Skip" | "Ban" | "Mark" | "Door") => cmd({ Track: { aim: { Row: null }, gesture } });
  const artist = (gesture: "Like" | "Skip" | "Exclude" | "Add") => cmd({ Artist: { aim: { Row: null }, gesture } });
  switch (seq) {
    case "fr": return cmd("Reroll");
    case "fw": return cmd({ Wander: { artist: null } });
    case "fu": return cmd("ForkUndo");
    case "Enter": return cmd("Auto");
    case "tl": return track("Like");
    case "ts": return track("Skip");
    case "tb": return track("Ban");
    case "tm": return track("Mark");
    case "td": return track("Door");
    // the discography's album, or Spotify's when it does not hold it
    case "tA": return () => now && go({ name: "album", slug: now.slug, title: view?.rows[at]?.album ?? "", row: at });
    case "tg": return () => now && searchWeb(`${now.artist} ${now.title}`);
    case "ag": return () => now && searchWeb(now.artist);
    case "al": return artist("Like");
    case "as": return artist("Skip");
    case "ax": return artist("Exclude");
    case "aa": return artist("Add");
    case "ad": return () => now?.slug && go({ name: "artist", slug: now.slug });
    case " ": case "p": return cmd("TogglePause");
    case "h": return cmd("Previous");
    case "l": return cmd("Next");
    case "q": return () => go({ name: "home" });
    case "r": return () => go({ name: "listening" });
    case "/": return () => document.getElementById("q")?.focus();
  }
  return undefined;
}

let typed = "";
let since = 0;

/** Read a key. `open` opens the table (`?`). True when the key was
 * taken, so the page does not act on it too. */
export function onKey(e: KeyboardEvent, view: State | null, open: () => void): boolean {
  const target = e.target as HTMLElement | null;
  // typing, a focused button (space presses it), an open dialog, a
  // shortcut of the system: not ours
  if (target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement) return false;
  if ((e.key === " " || e.key === "Enter") && target instanceof HTMLButtonElement) return false;
  if (e.ctrlKey || e.metaKey || e.altKey || document.querySelector("[aria-modal='true']")) return false;
  if (e.key === "Escape") { typed = ""; return false; }
  if (e.key === "?") { typed = ""; open(); return true; }
  if (e.key.length !== 1 && e.key !== "Enter") return false;
  // a sequence left half-typed is forgotten after a while
  if (Date.now() - since > 1500) typed = "";
  since = Date.now();
  const seq = typed + e.key;
  const does = action(seq, view);
  if (does === null) { typed = seq; return true; }
  typed = "";
  if (does) { does(); return true; }
  return false;
}

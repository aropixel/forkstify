// The core's frontier, seen from the page (0032, 0035): commands sent,
// state and notices received. The types are generated from the core's
// Rust (`bindings/`, ts-rs): they cannot drift from it.
import { hear } from "./notices.svelte";
import { go } from "./route.svelte";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { Applied } from "./bindings/Applied";
import type { Command } from "./bindings/Command";
import type { Notice } from "./bindings/Notice";
import type { State } from "./bindings/State";
import type { Question } from "./bindings/Question";
import type { Reply } from "./bindings/Reply";
import type { Found } from "./bindings/Found";
import type { TailTrack } from "./bindings/TailTrack";
import type { SetupState } from "./bindings/SetupState";
import type { CatalogChoice } from "./bindings/CatalogChoice";
import type { SetupProgress } from "./bindings/SetupProgress";
import type { Access } from "./bindings/Access";
import type { Imported } from "./bindings/Imported";
import type { PlaylistChoice } from "./bindings/PlaylistChoice";
import type { CoverageView } from "./bindings/CoverageView";
import type { Covered } from "./bindings/Covered";
import type { ToIdentify } from "./bindings/ToIdentify";

/** A command the session could not take — not understood by a binary
 * older than its page, or the session gone — says so as a failure
 * rather than doing nothing in silence, and counts as refused. */
export async function send(command: Command): Promise<Applied> {
  try {
    const done = await invoke<Applied>("send", { command });
    // a new journey begun, from wherever: the listening screen comes to
    // the front (Joel, 2026-12-19)
    if (done !== "Refused" && begins(command)) go({ name: "listening" });
    return done;
  } catch (e) {
    hear({ Failed: { why: String(e) } });
    return "Refused";
  }
}

export function profileName(): Promise<string> {
  return invoke<string>("profile_name");
}

/** Sync the catalog now (0058): its word comes as a notice. */
export function syncNow(): Promise<void> {
  return invoke<void>("sync_now");
}

/** Close, then open again on another profile (0034, 0058). */
export function switchProfile(name: string): Promise<void> {
  return invoke<void>("switch_profile", { name });
}

export function onState(handler: (state: State) => void): Promise<UnlistenFn> {
  return listen<State>("state", (event) => handler(event.payload));
}

export function onNotice(handler: (notice: Notice) => void): Promise<UnlistenFn> {
  return listen<Notice>("notice", (event) => handler(event.payload));
}

/** The way back from the gesture just told, when there is one. */
export function onUndo(handler: (undo: Command) => void): Promise<UnlistenFn> {
  return listen<Command>("undo", (event) => handler(event.payload));
}

export function onFailure(handler: (why: string) => void): Promise<UnlistenFn> {
  return listen<string>("failure", (event) => handler(event.payload));
}

export function ask(question: Question): Promise<Reply> {
  return invoke<Reply>("ask", { question });
}

/** An artist's discography arrived or stopped: a card on it asks again. */
export function onDiscography(handler: (slug: string) => void): Promise<UnlistenFn> {
  return listen<string>("discography", (event) => handler(event.payload));
}

/** A track put in the queue from a card: at its end, or right after what
 * plays — marked "inserted by you", as the terminal's `ti` does. */
export function queueTrack(t: { slug: string; artist: string; title: string; uri: string | null }, next: boolean): Promise<Applied> {
  return send({
    Queue: {
      stops: [{
        slug: t.slug, artist: t.artist, title: t.title, source: "Outside", encore: !next, uri: t.uri,
        head: next ? { label: t.title, reason: "Inserted" } : null,
      }],
      place: next ? "Next" : "End",
    },
  });
}

export type Searched = { query: string; found: Found[] | null; why: string | null };
/** Spotify's answer to a `Search`, for its query. */
export function onSearched(handler: (s: Searched) => void): Promise<UnlistenFn> {
  return listen<Searched>("searched", (event) => handler(event.payload));
}

/** The reference was fetched (`FetchReference`): "changed by me" asks again. */
export function onReferenceFetched(handler: () => void): Promise<UnlistenFn> {
  return listen("reference-fetched", () => handler());
}

/** A patch fetched from its address (0067): the page on it asks again. */
export function onPatchFetched(handler: (address: string) => void): Promise<UnlistenFn> {
  return listen<string>("patch-fetched", (event) => handler(event.payload));
}

/** The applied patches moved behind (a newer version fetched): ask again. */
export function onPatches(handler: () => void): Promise<UnlistenFn> {
  return listen("patches", () => handler());
}

/** A card made: where to go — the journey it started, or the card itself. */
export function onCardReady(handler: (c: { slug: string; go: "listening" | "artist" | null }) => void): Promise<UnlistenFn> {
  return listen<{ slug: string; go: "listening" | "artist" | null }>("card-ready", (event) => handler(event.payload));
}

/** Search the web for this, in the default browser (`tg`, `ag`). */
export function searchWeb(query: string): Promise<void> {
  return invoke<void>("search_web", { query });
}

/** An artist's page on MusicBrainz or Spotify, in the browser — or
 * MusicBrainz's search on a name, for an artist to identify (0097). */
export function openArtist(service: "musicbrainz" | "spotify" | "musicbrainz-search", id: string): Promise<void> {
  return invoke<void>("open_artist", { service, id });
}

export type SpotifyAlbum = { slug: string; carded: boolean; artist: string; title: string; uri: string; tracks: TailTrack[] };
/** An album as Spotify has it, outside the discography (`tA`). */
export function onSpotifyAlbum(handler: (a: SpotifyAlbum) => void): Promise<UnlistenFn> {
  return listen<SpotifyAlbum>("spotify-album", (event) => handler(event.payload));
}

// --- the getting-started assistant (0045, slice 2) ---


/** Where the assistant stands: `needed` while the profile has no catalog. */
export function setupState(): Promise<SetupState> {
  return invoke<SetupState>("setup_state");
}

/** "check access": a repository with a catalog, or an empty one. */
export function setupCheck(url: string, token: string | null): Promise<Access> {
  return invoke<Access>("setup_check", { url, token });
}

/** The catalog step, done; what it did, in a few words. */
export function setupCatalog(choice: CatalogChoice): Promise<string> {
  return invoke<string>("setup_catalog", { choice });
}

/** "open the page again": the hub's sign-in page, in the browser. */
export function setupReopen(): Promise<void> {
  return invoke<void>("setup_reopen");
}

/** The sound, the phone's way: resolves once the phone picked this
 * computer; rejects with "stopped" when another attempt began. */
export function setupSoundPhone(): Promise<string> {
  return invoke<string>("setup_sound_phone");
}

/** The sound, through Spotify's page in the browser. */
export function setupSoundBrowser(): Promise<string> {
  return invoke<string>("setup_sound_browser");
}

/** Stop what waits — the phone, the browser. */
export function setupCancel(): Promise<void> {
  return invoke<void>("setup_cancel");
}

/** Step 5: the library imported; rejects with "stopped" when cancelled. */
export function setupImport(): Promise<Imported> {
  return invoke<Imported>("setup_import");
}

/** Step 6: the playlists to tick. */
export function setupPlaylists(): Promise<PlaylistChoice[]> {
  return invoke<PlaylistChoice[]>("setup_playlists");
}

/** Step 6, done: the ticked ones counted. */
export function setupCountPlaylists(chosen: PlaylistChoice[]): Promise<number> {
  return invoke<number>("setup_count_playlists", { chosen });
}

/** Step 7: the comfort zone forkstify opens with. */
export function setupComfort(value: number): Promise<void> {
  return invoke<void>("setup_comfort", { value });
}

/** Step 8: what it would cover. */
export function setupCoverage(): Promise<CoverageView> {
  return invoke<CoverageView>("setup_coverage");
}

/** The artists of the library to identify by hand, and those set aside (0097). */
export function setupToIdentify(): Promise<ToIdentify[]> {
  return invoke<ToIdentify[]>("setup_to_identify");
}

/** Step 8: the cards made; `setupCancel` stops after the one being made. */
export function setupCover(): Promise<Covered> {
  return invoke<Covered>("setup_cover");
}

/** The assistant is over: the session opens. */
export function setupDone(): Promise<void> {
  return invoke<void>("setup_done");
}

/** Name an artist to identify while no session is open (0097, 2). */
export function setupIdentify(name: string, musicbrainz: string, spotify: string | null): Promise<void> {
  return invoke<void>("setup_identify", { name, musicbrainz, spotify });
}

/** Set one aside, or take it back, while no session is open (0097, 3). */
export function setupSetAside(name: string, aside: boolean): Promise<void> {
  return invoke<void>("setup_set_aside", { name, aside });
}

export function onSetupProgress(handler: (p: SetupProgress) => void): Promise<UnlistenFn> {
  return listen<SetupProgress>("setup-progress", (event) => handler(event.payload));
}

/** The commands that begin a journey — a new list of what plays. */
function begins(command: Command): boolean {
  if (command === "Resume") return true;
  if (typeof command !== "object") return false;
  if ("Start" in command || "StartAlbum" in command || "ListenToPatch" in command) return true;
  if ("KeepPreview" in command) return command.KeepPreview.start;
  return false;
}

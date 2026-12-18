// Which screen is up. The app's own business (0033 §5): the core knows
// nothing of screens.
import { t } from "./i18n/index.svelte";
export type Screen =
  | { name: "listening" }
  | { name: "home" }
  | { name: "catalog" }
  /** The liked albums (0063). */
  | { name: "albums" }
  | { name: "connections" }
  /** The patches (0067): the official ones, mine in their order. */
  | { name: "patches" }
  /** A patch looked inside: an official or applied one by its slug, or
   * one at an address. */
  | { name: "patch"; slug?: string; address?: string; title?: string }
  /** A patch being made from my catalog (0071): its review and its form —
   * the artists are in `lib/making.svelte.ts`. */
  | { name: "patch-make" }
  /** The settings' profile page (0058). */
  | { name: "profile" }
  /** The settings' setup page: every step redone on its own (0045, B). */
  | { name: "setup" }
  /** The settings' engine page: the numbers of `[tuning]` (0050). */
  | { name: "engine" }
  /** `hint`: the artist's name, for one without a card — what its
   * preview asks MusicBrainz for. */
  | { name: "artist"; slug: string; hint?: string }
  /** `row`: the journey's row it was opened from — when the discography
   * does not hold the album, Spotify's is fetched from that track. */
  /** `track`: a track of it, known outright (a card's top) — when the
   * discography does not hold the album, Spotify's is fetched from it. */
  | { name: "album"; slug: string; title: string; row?: number | null; track?: { title: string; uri: string } };

/** The screens left behind, each with where it was scrolled to: the way
 * back (Joel, 2026-12-04, "il manque souvent des boutons de retour"). */
type Left = { screen: Screen; y: number };

export const route = $state<{ screen: Screen; behind: Left[] }>({ screen: { name: "home" }, behind: [] });

/** The names of the cards seen, for "back to <who>". */
export const names = $state<Record<string, string>>({});

const same = (a: Screen, b: Screen) => JSON.stringify(a) === JSON.stringify(b);

/** Open a screen. `replace`: the one it takes the place of is not one to
 * come back to (the app opening on what plays). */
export function go(screen: Screen, replace = false) {
  if (same(screen, route.screen)) {
    window.scrollTo(0, 0);
    return;
  }
  if (!replace) route.behind = [...route.behind, { screen: route.screen, y: window.scrollY }].slice(-50);
  route.screen = screen;
  window.scrollTo(0, 0);
}

/** Back to the screen before, where it was scrolled to — once what it
 * shows has had time to come in (a card is asked, then answered). */
export function back() {
  const left = route.behind.at(-1);
  if (!left) return;
  route.behind = route.behind.slice(0, -1);
  route.screen = left.screen;
  window.scrollTo(0, 0);
  for (const wait of [0, 60, 200, 500]) {
    setTimeout(() => {
      if (same(route.screen, left.screen) && Math.abs(window.scrollY - left.y) > 2) window.scrollTo(0, left.y);
    }, wait);
  }
}

/** Where back leads, in words: "back to my catalog" — in the listener's
 * language, a card's or an album's name as it is. */
export function whereBack(): string | null {
  const left = route.behind.at(-1)?.screen;
  if (!left) return null;
  switch (left.name) {
    case "listening": return t("listening");
    case "home": return t("the home");
    case "catalog": return t("my catalog");
    case "albums": return t("my albums");
    case "connections": return t("the map");
    case "patches": return t("the patches");
    case "patch": return left.title ?? t("the patch");
    case "patch-make": return t("the new patch");
    case "profile": return t("the profile");
    case "setup": return t("setup");
    case "engine": return t("the engine");
    case "artist": return names[left.slug] ?? t("the card");
    case "album": return left.title || t("the album");
  }
}

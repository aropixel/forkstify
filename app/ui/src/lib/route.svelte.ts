// Which screen is up. The app's own business (0033 §5): the core knows
// nothing of screens.
export type Screen =
  | { name: "listening" }
  | { name: "home" }
  | { name: "catalog" }
  | { name: "connections" }
  | { name: "artist"; slug: string }
  /** `row`: the journey's row it was opened from — when the discography
   * does not hold the album, Spotify's is fetched from that track. */
  | { name: "album"; slug: string; title: string; row?: number | null };

export const route = $state<{ screen: Screen }>({ screen: { name: "home" } });

export function go(screen: Screen) {
  route.screen = screen;
  window.scrollTo(0, 0);
}

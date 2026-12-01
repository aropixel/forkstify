// Which screen is up. The app's own business (0033 §5): the core knows
// nothing of screens.
export type Screen =
  | { name: "listening" }
  | { name: "home" }
  | { name: "artist"; slug: string }
  | { name: "album"; slug: string; title: string };

export const route = $state<{ screen: Screen }>({ screen: { name: "home" } });

export function go(screen: Screen) {
  route.screen = screen;
  window.scrollTo(0, 0);
}

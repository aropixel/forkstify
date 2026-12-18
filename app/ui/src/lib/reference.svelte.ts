// The shared catalog's changes not taken in yet: fetched once the app
// is up, counted again after each fetch and each update — the gear shows
// a dot while there are some, the profile page brings them in.
import { ask, onNotice, onReferenceFetched, send } from "./frontier";

export const reference = $state<{ behind: number | null; updating: boolean }>({ behind: null, updating: false });

export function recount() {
  return ask("Profile").then((r) => {
    if (typeof r === "object" && "Profile" in r) reference.behind = r.Profile.behind;
  });
}

/** Fetch the reference behind, and count; listen for what follows. */
export function watchReference() {
  const offs = [
    onReferenceFetched(recount),
    onNotice((n) => {
      if (typeof n === "object" && ("CatalogUpdated" in n || ("CatalogFailed" in n && n.CatalogFailed.gesture === "Update"))) {
        reference.updating = false;
        recount();
      }
    }),
  ];
  recount();
  send("FetchReference");
  return () => offs.forEach((off) => off.then((u) => u()));
}

/** Bring the shared catalog's changes in — the terminal's `Cu`. */
export function bringIn() {
  reference.updating = true;
  return send({ Catalog: "Update" });
}

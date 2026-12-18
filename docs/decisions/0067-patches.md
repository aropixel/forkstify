# 0067 — Patches: an official list in the reference, any other from its address

- **Date**: 2026-12-18
- **Status**: accepted
- **Completes** [0037](0037-two-catalog-stores-git-or-the-service.md)
  (the patch format, left to settle), [0041](0041-the-reference-is-the-top-of-the-pyramid.md)
  (the service follows the reference for patches too),
  [0053](0053-added-to-discover-excluded.md) (a patch's new artists are *to
  discover*) and [0055](0055-links-are-mine.md) (where a patch sits among
  the layers of links)

## Context

Since 2026-11-28 the working note
[design/desktop-app-and-website.md](../design/desktop-app-and-website.md)
has carried patches as a direction: a friend's or a label's set of links
and cards, laid over one's catalog at load time and taken off at will.
0037 said they would work in both stores and left their format to settle.

Joel's mockups of 2026-12-18 (Claude Design, artifact "forkstify —
listening screen", page *App* "Patches in the desktop app", page *Website*
"My patches" and "Patch page — missing states") draw the whole experience:
a list of forkstify's own patches, sorted a to z with no ranking; a patch
added from its address; looking inside before applying, against my
catalog; following its updates or pinning a version; "yours stays" where
my own edit wins; "via the patch…" in a branch's reasons; a link of a
patch marked as such on the artist card. Joel settled the rest the same
day.

## Decision

1. **A patch is a set of cards and links that a listener lays over their
   catalog by a gesture of their own**, and takes off the same way.
   Nothing enters a listener's branches without that gesture: no patch is
   applied by default, none is sponsored, none is "recommended for you",
   and every list of patches says how it is sorted.
2. **One file, in TOML**, `format = 1` at its head (0005, 0007): a name, a
   description, a kind (a scene, an era, a family tree, a label's
   roster…), an author, an integer **version** raised by its author at
   each release; then **cards**, in the card format of the catalog, and
   **links** in the shape of 0055 — two artists by slug and MBID, a
   strength 1–5, optionally how (a type) and why (tokens), or
   `removed = true`. A link that exists already with another strength is a
   changed proximity; the file does not tell the two apart.
3. **The official list lives in the reference repository**, under
   `patches/`, one file per patch: CC0 like the rest (0031), proposed and
   changed by **pull request** (0025), checked by the catalog's CI, its
   versions kept by git. These are forkstify's own patches (scenes, eras,
   family trees), and anyone may propose one.
4. **The service follows them as the pyramid says** (0041): it fetches
   `patches/` with the reference's archive and serves it to the apps of the
   service store; the git store reads them from its clone. The reference
   wins.
5. **Any other patch comes from its address**: a TOML file at any URL — a
   friend's repository, a label's site. The app fetches it, shows what it
   would change, and applies it only when asked. An unofficial patch is
   not reviewed by anyone but the listener who applies it, and the screen
   says so.
6. **The layers, in this order**: the reference's cards and links, then
   the patches **in the order I applied them** (a later one wins over an
   earlier one, and I can reorder them), then **my own layer** (0055,
   0057), which always wins. A link I wrote that a patch removes stays:
   "yours stays".
7. **A patch's cards**: a card the reference or my catalog already has is
   left alone — a patch brings links to it, never a rewrite of it. A card
   for an artist I do not have enters as **to discover** (0053), weighed
   like the reference's new cards (0054); it is added only by a gesture of
   mine. Its vector is made on the machine, as any card's (0019, 0045).
8. **Following or pinning**: an applied patch **follows its updates** by
   default; a version can be pinned, and a new version of a pinned patch
   is announced with what it would change, never laid over without a
   choice.
9. **What I applied is mine and syncs**: the list of applied patches, their
   order, followed or pinned, and **a copy of the version I applied**, in
   `learned/` — merged between machines like the rest of it (0017, 0040).
   The copy is what the engine reads: a patch whose file disappears — the
   author takes it down, an address stops answering, an official patch is
   removed from the reference — **stays frozen** at the version I have,
   marked "no longer at its address", until I remove it.
10. **Removing a patch removes its whole layer**: its links, and its cards
    that I did not add. My plays, my likes, my own links stay (0014, 0055),
    and so does an artist it brought that I added.
11. **Explaining**: a branch that a patch's link opens says so, in one
    sentence — "*via the patch french touch family tree*" — and the artist
    card marks such a link with the patch's name and author, beside the
    reference's and mine.

## Consequences

- The core: a patch reader and its checks, a layer between the reference
  and mine in the catalog's composition, a `Reason` that carries the
  patch, the frontier's commands (look inside, apply, remove, reorder,
  follow, pin) and the state (the applied list, an update waiting).
- The app: a "patches" entry in the header (the official list and "add a
  patch from its address"), the page "look inside", the card's and the
  listening's marks — after the mockups.
- The reference gets a `patches/` folder and its CI a check of the patch
  format; the service's fetch of the reference takes it along.
- A patch carries links that 0055 keeps private: publishing them in a
  patch is the listener's own choice, never the app's. 0055's "a link
  never goes to the reference" stands for my layer; an official patch is
  a separate file, proposed on purpose.
- **To settle later**: whether the service hosts patches published from
  the website (the mockups "My patches · published by me" and "Create a
  patch" draw it) and so gives them their address; making a patch from
  "my catalog" in the app; the grid or the list for the official patches
  (two mockups).

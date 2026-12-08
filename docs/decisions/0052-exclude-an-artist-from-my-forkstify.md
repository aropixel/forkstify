# 0052 — Exclude an artist from my forkstify

- **Date**: 2026-12-08
- **Status**: accepted
- **Supersedes** the artist's "ban" (`ab`, "never again") of the key table
  that [0015](0015-keyboard-grammar-namespaces.md) settled; the track's
  ban (`tb`) is unchanged

## Context

Joel's Spotify account was used by his son: the library import brought in
artists that are not his (Mcfly & Carlito, Mastu, Squeezie…), and some
also came from the reference, called by the links of other cards. He had
banned them, but they stayed on the connections map, in the catalog list
and in the search. Asked whether he could delete their cards, Joel
(2026-12-08): the problem is the word "ban" more than the feature — what
he wants is *not to have this artist in my catalog, my map, my listening,
whether it came from my Spotify library or from the reference*.

Deleting the card is not the answer: a card of the reference stays valid
for everyone else, `Cp` would propose its deletion, links still point at
it, and a later change upstream would come back as a conflict.

## Decision

1. **The gesture is "exclude"**: an excluded artist is out of *my*
   forkstify — never played nor proposed (no branch, no gap, no
   suggestion, no guess), off the queue, the connections map, the catalog
   list, the home's collection, the search (the catalog's and the one
   that goes out), and the ties shown on other cards. Wherever it came
   from. Taken back with **include again**.
2. **The card stays** in the catalog, untouched: exclusion is taste, it
   lives in `learned/` and follows the listener between machines like
   every measure. Nothing is deleted, nothing is proposed upstream.
3. **The key is `ax`** (`ab` is withdrawn): the strong sibling of `x`,
   which only takes something out of the list it is in. "Remove" stays
   `x`'s word, so that one word does not carry two reaches.
4. **On disk nothing changes**: the field stays `blacklisted = true` in
   `learned/artists/<slug>.toml`, so that no fork needs migrating. The
   frontier says `ArtistGesture::Exclude` / `Include`,
   `Notice::ArtistExcluded` / `ArtistIncluded`, and `excluded` on the
   card, the preview and the catalog row.
5. The map and the catalog list keep a way to see them again: the map's
   **excluded (n)** toggle (greyed when shown), the list's **excluded**
   filter.

## Consequences

- An excluded artist set aside or never played is not "known" either: the
  map's default "I know" leaves it out even when it is in the library.
- The terminal has no "include again" yet; the app's card, preview and
  map have it.

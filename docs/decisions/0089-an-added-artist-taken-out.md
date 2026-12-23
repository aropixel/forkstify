# 0089 — An added artist can be taken out of my forkstify

- **Date**: 2026-12-23
- **Status**: accepted
- **Completes** [0053](0053-added-to-discover-excluded.md) — whose three
  states had only two ways out of *to discover* (add, exclude) and one
  way back from *excluded* (include), none from *added*

## Context

An artist is added by `aa`, a like, the library import or a card made
here, and stays added: the only way out was to exclude it. Joel, on
2026-12-23, after the reference's widening and the horizon (0087): on an
added artist's card, an "added" button to untick, so the artist goes
back to *to discover* — within the horizon, proposed again; beyond it,
only found — and the card shows "add to my forkstify" again.

## Decision

1. **The added state is shown on the card and can be unticked.** An
   added artist's card shows a ticked *added* button where a card to
   discover shows *add to my forkstify*; clicking it takes the artist
   out, and the card shows *add to my forkstify* again. A gesture of the
   frontier, `ArtistGesture::Withdraw`, notice `ArtistWithdrawn`.
2. **Taken out is a flag, `withdrawn = true`, in `learned/`** — like
   `unliked` (0018): explicit, because the harvested library counts as
   added without a flag and would put the artist back. It wins over the
   library; excluded still wins over everything. `added` and `added_on`
   are cleared with it; the merge between computers takes the side that
   changed, as for the other flags.
3. **Any gesture that adds clears it**: `aa`, the card's button, a like
   (0053 unchanged — a like adds), an exclusion taken back. Added again,
   the artist is dated anew for "new in my catalog" (0061).
4. **Nothing else is touched**: its likes, counters, my links and tops
   stay; the horizon is recomputed at once (it is after every command),
   so an artist taken out stops being a source of it.
5. **The app first.** The terminal words the notice; no key yet — `aa`
   adds, and a key to take out waits for a need.

## Consequences

- An artist added by mistake, or by a like long ago, leaves my forkstify
  without being excluded: still played when a branch reaches it within
  the horizon, as any artist to discover.
- A like on an artist taken out puts it back: a like is the strongest
  sign of a wish to keep it. Unliking first, then taking it out, keeps it
  out.

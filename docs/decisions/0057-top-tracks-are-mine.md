# 0057 — Top tracks are mine

- **Date**: 2026-12-09
- **Status**: accepted
- **Extends** [0055](0055-links-are-mine.md) (links are mine) to the top
  tracks; **narrows** [0056](0056-proposing-a-selection-from-my-catalog.md)
  (an edited card's tops are no longer proposed)

## Context

Since 0055, the reference's links are only where you start: what I change
stays mine. Looking at the proposal mockup (Morcheeba's line: "top tracks",
before and after), Joel (2026-12-09) wants the same for the top tracks: the
reference's tops are the defaults, my changes stay mine. Which tracks are an
artist's way in is taste as much as knowledge — 0018 already said the tops
are only the entry doors of a fresh fork, and liked tracks outrank them.

## Decision

1. **The reference's tops are the defaults.** A card's `tops` on disk is
   never rewritten for a change of mine.
2. **My changes are a layer in `learned/artists/<slug>.toml`**, on the
   track's entry already there: `top = true` (a top for me that the card
   does not have), `top = false` (one of the card's I took out). Nothing
   when it is as the card says. Deltas, not a list: a top the reference
   adds later still arrives.
3. **Laid over in memory**: the card's tops, less mine taken out, then
   mine added. Merged between machines field by field, like the rest of
   the learned layer (0017).
4. **Back to the shared catalog's**: one gesture forgets my changes to an
   artist's tops.
5. **Never proposed**: an edited card goes to the reference with the
   reference's tops, as with its links. A **new card** keeps its own tops,
   as it keeps its links (0055, 5): they are what it is born with.
6. **A one-time migration**: the tops I had changed in the cards move into
   the layer, and the cards get the reference's tops back, in one commit
   (marker `migrated-0057`).

## Consequences

- "Top tracks" is no longer a change "my catalog" proposes for an edited
  card (0056, 3): Morcheeba's line in the mockup goes.
- The terminal's tops screen (`ad`) and the album page write the layer, not
  the card.
- A card with only tops or links changed is no longer "changed by me".

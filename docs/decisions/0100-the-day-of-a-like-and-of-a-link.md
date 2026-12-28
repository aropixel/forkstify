# 0100 — The day an album was liked and a link was tied

- **Date**: 2026-12-28
- **Status**: accepted
- **Completes** [0055](0055-links-are-mine.md),
  [0063](0063-listening-by-album.md) and
  [0074](0074-a-public-profile-each-part-switched-on.md)

## Context

Joel, on the public profile's lists: can the last albums liked and the
last links tied come first? `learned/` said that an album was liked and
that a link was mine, never since when. The artists have `added_on` since
0061, the plays have `last`.

## Decision

1. **`liked_on` on a liked album, `added_on` on a link of mine**, a day
   (`YYYY-MM-DD`), written by the gesture. A link changed keeps its day;
   an album no longer liked, a link removed, lose theirs; liked or tied
   again, today.
2. **No day is ever guessed**: a like or a link from before has none, and
   changing the link gives it none.
3. **Merging two computers**: the side that has a day wins over the one
   that has none, the side that moved it over the other, the earliest
   when both did. A day alone is not a change of the link.
4. **The public profile shows the last first**, the ones with no day
   after: albums by artist, links by strength. The catalog's extract
   stays by familiarity.

## Consequences

- An older forkstify drops the days of an artist's file it writes again:
  every computer of a profile should be updated.
- The days are read by whoever reads the fork, whose git history already
  told them.
- The likes and links of before can be dated from a fork's git history;
  done once for Joel's, by a script not kept here.

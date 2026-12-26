# 0094 — Every artist of the library gets a card, its gaps filled in the background

- **Date**: 2026-12-26
- **Status**: accepted
- **Supersedes** the threshold and the ceiling of the setup's coverage
  step (score ≥ 5, at most 30 — `docs/design/before-release.md`,
  settled 2026-09-20 without a decision of its own)
- **Builds on** [0091](0091-musicbrainz-read-from-the-hub.md),
  [0093](0093-the-hub-files-in-buckets-by-build.md),
  [0092](0092-a-raw-card-goes-up-complete.md)

## Context

A friend's first run, 2026-12-24: liked tracks only, no playlist. The
import gave about thirty cards and every MusicBrainz call answered
"busy". A library artist is *added* (0053), but an artist without a card
is invisible: off the map, out of the branches. The coverage step only
proposed artists with a score of 5 or more — a liked track is worth 1 —,
thirty at most, because a card cost about three seconds of MusicBrainz's
API.

Tried on 2026-12-26 with the hub's files (build 20261216) over Joel's
library, the 194 artists the reference has no card for (145 of them at
score 1):

- 182 cards from the files alone, **no API call**, about 0.1 s each;
- 143 of them with their discography from the files too; about 40
  discographies wanted the API — 37 artists MusicBrainz knows without a
  Spotify link, 3 projects without one;
- 12 without a card: 9 not found by their name, 3 whose MusicBrainz
  entry holds another Spotify id.

The ceiling and the threshold were the API's price; the files remove it.

## Decision

1. **The coverage step covers every artist of the library** without a
   card — no threshold, no ceiling. It keeps its gesture (one button) and
   its single commit with the vectors (0019); its words change.
2. **During the setup a card is born from the hub's files only**: no
   call to MusicBrainz's API there, so the step's length does not depend
   on its mood.
3. **What the files cannot give goes into a queue** kept in the
   profile's state directory, surviving a restart:
   - a discography the files do not hold (the artist or a project
     without a Spotify link, 0091 §6);
   - an artist the files do not identify (not found, or contradicted by
     the Spotify id).
4. **The application empties the queue in the background**, at
   MusicBrainz's pace (one call a second), without blocking anything,
   and tries again later when MusicBrainz is busy, waiting longer each
   time. A discography found is written and committed like a harvest's;
   an artist found is born as in step 2, with its vector.
5. **An artist still not identified** after the API is listed as *to
   identify by hand* (`:generate <name> <mbid>`) and has no card. What
   more to do for it stays open (`docs/design/musicbrainz-dump.md`,
   point 18).
6. **0092 unchanged**: a card goes up to the reference only with its
   MBID and its discography file — a card waiting in the queue for its
   discography waits to go up too.

## Consequences

- A liker's library is on the map the first evening, every artist of it.
- The step makes hundreds of cards at once (half a minute for two
  hundred, then the vectors); the vectorizing model is downloaded the
  first time, as before.
- The queue is also where the library's next import puts its gaps, and
  where a future "complete" button can draw from.
- When no hub's files are reachable (the setting `off`, the hub down),
  the step works as before, from the API, and what fails is queued.

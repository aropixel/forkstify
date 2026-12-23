# 0087 — The horizon: to discover is what lies near my forkstify

- **Date**: 2026-12-23
- **Status**: accepted
- **Supersedes** the definition of *to discover* in
  [0053](0053-added-to-discover-excluded.md) ("anything else in the
  catalog"); completes [0054](0054-to-discover-weighed-not-filtered.md)

## Context

0085 widens the reference, and Joel wants it widened by fame: the
classics it lacks — the great names of jazz, the Doors, Michael Jackson,
Linkin Park, which a friend asked for. Fame brings Taylor Swift too,
whom Joel will never listen to. Under 0053 every card nobody added nor
excluded is *to discover*, so the wider the reference, the more the
space *to discover* fills with artists its listener has no wish to
hear — and that space is personal, while the reference is shared. Out of
millions of artists, a listener loves a few hundred.

The reference plays two roles that must part: a **shared store** — cards
already made, so what one listener paid in calls another does not pay
again; the wider the better — and a **pool of proposals**, which must
follow what I listen to.

Measured on 2026-12-23 on Joel's fork (387 artists added, his Spotify
library included), the reference widened in simulation by the 5,000
most famous artists it lacks and the widening list: *to discover* would
hold 5,434 cards under 0053, against 695, 896 and 961 within one, two
and three links of an added artist — a lower bound, the new cards not
yet qualified. Within two links: Springsteen, Kate Bush, Pink Floyd,
Michael Jackson, the Doors, Bob Marley, Pearl Jam…; outside even at
three: Linkin Park, Lady Gaga, Ed Sheeran, and Miles Davis, Coltrane —
no jazz is added. Taylor Swift came in at three links, through a
MusicBrainz "named after" relation (James Taylor) that says nothing of
the music.

## Decision

1. **The horizon**: an artist is *to discover* when its card is neither
   added nor excluded **and lies within two links of an artist I
   added**. The rest of the catalog is **beyond the horizon**.
2. **The links that count**: the catalog's links with my changes laid
   over (0055), a link I removed not counted; the walk never goes
   through an excluded artist. A MusicBrainz relation counts only when a
   card carries it as a link.
3. **Weighed by distance** inside the horizon: ×1 one link away, ×0.5
   two links away, on top of 0054's multiplier.
4. **Beyond the horizon** an artist is never proposed — not a door, not
   a branch, not a leap nor a far wander, not in the catalog list's *to
   discover* — but it is still there: found by the search, a journey
   started from it, added, with no call to any service. What the
   listener aims at explicitly is not filtered, as in 0054. Once added,
   the horizon opens around it.
5. **No fallback for an empty fork**: the setup imports the library, so
   a fork never starts empty; and if one did, adding one artist starts
   the horizon.
6. **An unwanted artist within the horizon is excluded** (`ax`, 0052),
   which also cuts the walk through it.
7. **Measured again** once the widening is qualified: the new cards'
   links among themselves will widen two links, and the distance is
   checked then.

## Consequences

- The reference can widen by fame without filling anyone's space *to
  discover*: it grows with my forkstify, not with the reference.
- A classic of a genre I never listen to is never proposed until I step
  into it myself. A rare door or leap beyond the horizon, tunable and
  off by default, may come later; not decided.
- Adding an artist must be reachable from the app for any artist, with
  a card or not: the search's results offer *add* beside *listen*.
- The engine computes the horizon from the added artists and the links;
  the catalog list, the doors, the heads, the leaps and `fw` draw from
  it.

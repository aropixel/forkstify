# 0053 — Added, to discover, excluded

- **Date**: 2026-12-08
- **Status**: accepted
- **Completes** [0052](0052-exclude-an-artist-from-my-forkstify.md);
  leaves [0016](0016-broad-base-and-on-the-fly-generation.md) and
  [0008](0008-the-fork-is-the-overlay.md) as they are on disk — every card
  of the reference stays in the fork

## Context

Joel (2026-12-08): the application mixes several states and it is
confusing — artists in my forkstify from my library, from the reference,
excluded, the reference's not added yet, liked. And: *what state are the
reference's new artists in? I do not want them added to my catalog on
their own. I want to decide what comes in. But it must differ from what I
liked.*

Until now an update (`Cu`) merged every new card of the reference into
the fork: a new artist was in "my catalog", could be drawn by the engine,
and had no state at all — neither liked, nor excluded, nor anything. The
state "not added yet" did not exist. The map's "I know" (2026-12-07) was a
view, not a state.

Three questions were mixed: **membership** (is it part of my forkstify?
mine to decide), **provenance** (my library, the reference, a card I
made: a fact) and **taste** (liked, neutral, less often; and familiarity,
measured).

## Decision

1. **An artist is in one of three states**, decided by the listener:
   - **to discover** — a card of the catalog nobody decided on yet. Every
     card the reference brings, **its new ones after an update included**,
     lands here.
   - **added** — part of my forkstify.
   - **excluded** — out of it (0052).
2. **Provenance is not a state**: once added, an artist from the library,
   the reference or a card made here is treated alike. It may be shown, it
   decides nothing.
3. **Liked is taste, not membership**: a measure on an artist, distinct
   from adding it. Adding says "it is mine", not "I love it".
4. **How an artist is added**: the gesture **add** (`aa`, a button on the
   card, its preview and the map); the **library import** (an artist of
   the harvested library is added, the exclusion catches the mistakes); a
   **card made here** (a preview kept, a card made from the search, a gap
   taken); **a like** — `al`, `tl`, a liked track — adds the artist. A
   listen alone does not. **Include again** (0052) adds.
5. **The engine draws "to discover" artists only at low comfort**: 0 is
   wide open, towards the unknown; 5 is the cocoon. From comfort 0 up to
   `discover_up_to` (`[tuning]`, default **2**) the engine may lead to an
   artist to discover — as a head or a hop, leaning by familiarity as
   before; above it, only the added ones. What the listener aims at
   explicitly (a journey started from an artist, a wander to a target, a
   gap taken) is not filtered.
6. **On disk**: the cards all stay in the fork (the vectors and the links
   need them); membership is a flag in `learned/artists/<slug>.toml`,
   `added = true`, merged between machines like the other flags (a flag
   set on either side holds). An artist of the harvested library counts as
   added without a flag — the library is a local cache (0030), the import
   is the gesture. `blacklisted` (excluded) wins over both.
7. **Once, on each machine**: the artists the map counted as known on
   2026-12-07 — played here, liked, or tied by a connection of mine — are
   written `added = true`; the library's need no flag. Everything else is
   to discover.
8. **Words**: *added*, *to discover*, *excluded*; gestures *add*,
   *exclude*, *include again*. ("Mine" stays the connections' word.)

## Consequences

- "My catalog" (the list) and the map show the **added** artists by
  default; "to discover" and "excluded" are their own filters.
- An update brings new cards that change nothing in what plays at the
  cocoon, and enrich what comfort 0–2 can reach.
- Taking an artist back to "to discover" (un-adding) is not a gesture yet:
  exclude, or leave it. To settle if the need comes.
- A connection drawn (`ac`) does not add by itself; it did count as
  "known" on 2026-12-07, hence the one-time migration.

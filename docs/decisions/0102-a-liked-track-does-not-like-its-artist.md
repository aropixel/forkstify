# 0102 — A liked track does not like its artist

- **Date**: 2026-12-28
- **Status**: accepted · **Completes**
  [0053](0053-added-to-discover-excluded.md) §3 and §4

## Context

An artist showed as liked as soon as one of its tracks was liked here.
Nothing was written on the artist: its heart was read from its tracks.
Joel (2026-12-28): liking a track must not like the artist.

## Decision

1. **An artist is liked here only by its own gesture**, "more often" on
   the artist. A track's like says nothing of it, nor does an album's.
2. **A track's like still adds the artist** (0053 §4): membership, not
   taste.
3. **The Spotify library is read as before**: a follow, a liked track or a
   liked album there makes the artist liked (Joel only spoke of the
   gesture).
4. **The link suggestions keep reading liked tracks**: they look for what
   the listener listens to, not for the artist's heart.

## Consequences

- The artists liked only through a track liked here lose their heart, and
  leave the "liked" filter; in the terminal they take the `◦`. Nothing
  changes on disk.
- What plays does not change: the engine weighs the track's like and the
  artist's weight, neither of which moves.

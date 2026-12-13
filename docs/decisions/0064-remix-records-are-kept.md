# 0064 — Remix records are kept

- **Date**: 2026-12-13
- **Status**: accepted · **Amends** the filter of
  [0029](0029-soundtracks-and-several-artists-in-a-discography.md) §1

## Context

Sébastien Tellier's *Simple Mind* (2020) is on Spotify and in
MusicBrainz, and forkstify never showed it. MusicBrainz types it as an
album with the secondary type *Remix* — the songs of *Domesticated* in
other versions — and 0029 §1 keeps only the groups with no secondary type
or `Soundtrack`. Such a record is a record: it is listened to whole, and
the journey by album (0063) is precisely where it belongs.

Remix *singles*, on the other hand, are many — *Look (Simple Mind
version)* beside the album — and would fill the files with versions of
one song.

Separately, `forkstify discography --artist <slug>` skipped a card that
already had its file: there was no way to harvest an artist again after a
change of the filter, short of regenerating the card.

## Decision

1. **`Remix` is allowed on an album or an EP**, beside `Soundtrack`. A
   single with `Remix` stays out, as do compilations, lives, DJ-mixes and
   the others.
2. **A card named to the harvest is harvested again** over its file, the
   Spotify albums the file holds kept (0059 §4), and its Spotify match on
   the machine dropped, so the new releases are matched at once rather
   than after the match's month.

## Consequences

- The existing files gain their remix records only when harvested again:
  `forkstify discography --artist <slug>` for one artist; the reference
  catalog in one pass later, if it is worth it.

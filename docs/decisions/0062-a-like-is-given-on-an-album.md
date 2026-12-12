# 0062 — A like is given on an album

- **Date**: 2026-12-12
- **Status**: accepted. It refines 0018 (one gesture for taste): the
  gesture stays, what it remembers grows.

## Context

A track's like is kept in `learned/` under its artist and its title.
Two releases of the same artist that carry the same title share it:
Joel liked "Hand in My Pocket" on *Jagged Little Pill*, and the heart
filled on *Jagged Little Pill (Original Broadway Cast Recording)* too,
a different recording (2026-12-12). The Broadway album sits in Alanis
Morissette's discography because soundtracks are kept there (0029).
And a like never chose what plays: the title resolves to the original
edition first (0028).

## Decision

1. **A like remembers the album it was given on.** `learned/` gains
   `albums` on the track, a list of release titles from the
   discography: MusicBrainz data, public, so nothing of Spotify enters
   the fork (0027, 0030).
   - From an album card, the like is that album's.
   - While listening, it is the album of the recording that plays, when
     the discography knows it.
   - Given where no album is known (a card's top, the search, a track
     outside the discography), it is the song's: every version.
2. **A like with no album is the song's, every version.** The likes
   given before this decision stay so; nothing is rewritten.
3. **Where it shows.** An album card fills the heart only on the albums
   the like names, or on every album when it names none. The heart of
   what plays follows the recording that plays.
4. **What plays.** When forkstify plays a liked title, it takes the
   recording on a liked album, ahead of the original edition.
5. **Taking it back.** From an album card, or on a recording whose
   album is known, the heart takes that album out of the like, and the
   like goes with its last album; a like with no album goes whole.
   Elsewhere, the whole like goes.
6. **The rest is the song's.** The engine's weight (0018), the glyph,
   the doors and the home read "liked on some album" — the same song,
   one weight.
7. **Merging** between machines: the albums one side added are kept,
   the ones one side took out go (as for links, 0055).

## Consequences

- `Top` gains `albums`; `like_track` and `unlike_track` take an
  optional album; `liked_on` reads a like at an album.
- `TrackAim::Named` gains an optional `album`, sent by the album card.
- `tail_uri` prefers the recording on a liked album.

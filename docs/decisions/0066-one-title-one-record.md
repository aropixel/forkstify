# 0066 — One title, one record

- **Date**: 2026-12-13
- **Status**: accepted · **Amends** the match of
  [0028](0028-the-discography-file-and-its-match.md) §5; completes
  [0065](0065-an-album-found-by-title-shares-a-track.md)

## Context

Melody Gardot's *My One and Only Thrill* showed every track twice.
MusicBrainz has a 2008 EP and the 2009 album of that title, the same
songs; Spotify has both editions (the EP with a live disc added). Each
release took its own album, rightly — and the screens, which know an
album by its title (0062, 0063), put the two together. 0065 left this
case open; it came the same day.

The same held, unseen, for a single titled like its album — *White
Light/White Heat*, whose title song came twice.

## Decision

**When an artist has an album and an EP or a single of the same title,
the album plays and the other does not.** The match leaves the EP or the
single without an album, as a release Spotify lacks.

## Consequences

- The match rule goes to 6: every cached match is made again.
- The EP or single stays in `discography/` (MusicBrainz data, 0027); it
  only does not play. Its songs, if they differ from the album's, are
  lost to the screens — rare, and better than doubles.
- Two EPs or two singles of one title still merge: left until a case.

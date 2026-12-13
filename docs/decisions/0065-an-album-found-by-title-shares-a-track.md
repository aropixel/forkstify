# 0065 — An album found by its title shares a track with its release

- **Date**: 2026-12-13
- **Status**: accepted · **Amends** the match of
  [0028](0028-the-discography-file-and-its-match.md) §5

## Context

Django Django have two release groups titled *Django Django* in
MusicBrainz: the 2012 album, linked to its Spotify album, and a 2015 EP
(*Giant*, *Shake and Tremble*…). The match by title gave the EP Spotify's
2015 edition of the album — thirteen songs and twelve dubs, not one in
common with the EP. The screens group a discography by album title, so
the two came together and every track of the album showed twice
(Joel, 2026-12-13).

## Decision

**A Spotify album found by its title plays a release only when it shares
at least one track with it** (titles normalized as the match does). An
album linked by MusicBrainz or pasted by hand (0059) is not judged, nor a
release whose tracks MusicBrainz does not list. A release left without
an album does not play, as before.

## Consequences

- The match rule goes to 5: every cached match is made again at its next
  need.
- Two releases of one artist with the same title still share one album
  on screen — the albums are known by their title (0062, 0063). Left as
  it is until a case needs both.

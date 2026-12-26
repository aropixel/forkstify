# 0098 — The hub's files hold every artist credited on a release group or linked to Spotify

- **Date**: 2026-12-26
- **Status**: accepted
- **Builds on** [0091](0091-musicbrainz-read-from-the-hub.md),
  [0094](0094-every-library-artist-gets-a-card.md),
  [0096](0096-the-application-no-longer-calls-musicbrainzs-api.md),
  [0097](0097-the-artists-to-identify-by-hand.md)

## Context

The files kept only the artists credited on a record the harvest keeps
(an official album, EP or single), plus the cards' artists. That left out
artists MusicBrainz has:

- a singer only featured on tracks: *Adriana Paz* carries the library's
  very Spotify id;
- an artist whose only record is a compilation: *Mazouni*;
- an artist whose only record is an EP the harvest does not keep:
  *Chasing Mirrors*.

For such an artist, no name matched and no Spotify id was found. Even
its MBID pasted by hand (0097) answered "not in the files". In the dump
of 2026-12-16, MusicBrainz linked 479,579 artists to Spotify; the files
held 334,229 of those links.

Joel chose on 2026-12-26 to widen the files to both families.

## Decision

1. **An artist is kept when any of these holds:**
   - it is credited on **any release group**, whatever its type and
     status (about 1.15 M artists, against 1.01 M before);
   - it is **linked to a Spotify artist**, credited or not (about 146,000
     more);
   - it has a card.

   These artists go into `artist/`, `name/` and `spotify/`.

2. **The discographies do not change** (0096): they are written for the
   artists credited on a record the harvest keeps. A newly kept artist
   gets a card and no discography file. That follows 0092: such a card
   stays in the listener's catalog and is never sent up.

3. The Spotify links are read once, before the artists, so that a link
   alone is enough to keep an artist.

## Consequences

- `artist/` and `name/` grow by about a quarter (on the order of 80 MB
  together); `discography/` stays the same. The build keeps its four
  passes.
- The first build after this decision has a long change list: every
  artist added.
- The artists to identify by hand who are in this situation (Adriana
  Paz, Mazouni, Chasing Mirrors) are found when the backlog asks again
  after that build.

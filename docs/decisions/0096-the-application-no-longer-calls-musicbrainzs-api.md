# 0096 — The application no longer calls MusicBrainz's API

- **Date**: 2026-12-26
- **Status**: accepted
- **Supersedes** [0091](0091-musicbrainz-read-from-the-hub.md) §6 (the
  discographies of the artists with a Spotify link only) and the API as
  the last resort in 0091 and in
  [0094](0094-every-library-artist-gets-a-card.md) §3–5
- **Builds on** [0093](0093-the-hub-files-in-buckets-by-build.md),
  [0095](0095-a-spotify-link-contributed-and-reviewed.md)

## Context

MusicBrainz's API allows one call a second and answers "busy" (503)
whenever its servers are loaded, for every client alike. On 2026-12-26
the backlog of a newcomer's import (0094), 51 items, was asked of it at
the pace it requires, with forkstify's own User-Agent and six tries a
call: 23 turned away, the calls that passed taking 30 to 60 seconds. A
friend's first run had met the same on 2026-12-24. Joel: its limits
make it unusable.

The hub's files (0091, 0093), built from MusicBrainz's dump, now answer
what the API answered: an artist by MBID, by Spotify id, by name, and
its discography — the discographies held back only for artists without
a Spotify link (0091 §6), a choice made while the API was thought a
fair fallback.

## Decision

1. **The listener's application never calls MusicBrainz's API.** A
   card, a discography, an identification, the free search: from the
   reference, the names index (0088) and the hub's files, nothing else.
   The maintainer's commands keep their own sources (`forkstify mb`
   reads the dump).
2. **The hub's files hold the discography of every artist** with a
   release kept (0028, 0029, 0064) — not only those with a Spotify link
   or a card. The build writes them in passes over the artists, so that
   its memory stays within a hosted runner's.
3. **The free search**: the names index first, as today, then the hub's
   `name/` files, looked up for the query's runs of words (the whole of
   it, then shorter runs), the homonyms ordered by fame. Albums are
   found through the names index only.
4. **The backlog (0094) asks the files again, never the API**: an artist
   they do not identify is tried again when the hub serves a newer
   build — MusicBrainz may have it by then —, and is listed *to identify
   by hand* meanwhile; an item is also queued when the files cannot be
   reached, and tried again with a growing wait.
5. **Without the hub's files** (the setting `off`, or nothing reachable)
   no card is drafted and no discography harvested; the application says
   so. Their address stays a setting (0093): anyone may serve a copy.
6. **0095 unchanged**: a Spotify link MusicBrainz lacks is contributed
   through the reference, reviewed by the maintainer.

## Consequences

- Nothing a listener does waits on MusicBrainz's servers; MusicBrainz
  is spared our listeners' traffic altogether.
- The hub's files grow by about half a gigabyte a build (about 1.2 GB of
  discographies instead of 0.7); the release's discography asset stays
  under GitHub's 2 GB limit, to be split if it nears it.
- What MusicBrainz learns reaches the application at the hub's next
  build — twice a week —, not at once.
- An album searched by its title alone is found only among the names
  index's artists.

# 0049 — The free search through MusicBrainz

- **Date**: 2026-12-06
- **Status**: accepted
- **Completes** [0048](0048-spotify-read-through-the-session.md), point 4

## Context

With 0048 the free search (`:search`, the app's home) looked only in the
discographies harvested on this computer — artists that already have a
card. An artist with none, Genesis Owusu say, could no longer be found,
and so no longer added from the app: the search was the app's way to an
artist without a card. Spotify has no search for forkstify; MusicBrainz
has one, public, of artists and of albums, and its artists link their
Spotify page.

## Decision

1. **The search's second half asks MusicBrainz, then Spotify through the
   session**:
   - **artists first**: the hits whose whole name the query holds; their
     Spotify id from the link on their MusicBrainz page (checked against
     Spotify's name); their tracks read through the session — the top
     tracks, or the titles the query's other words name ("genesis owusu
     gold chains");
   - **albums as the fallback**, when no artist is named or the artists
     named give nothing: MusicBrainz's release groups of a good score,
     matched in their artist's albums on Spotify by 0028's rule, their
     tracks listed.
2. **The harvested discographies come at once**, as in 0048; MusicBrainz's
   answer follows and joins them.
3. **Only the last query typed is asked**, once typing pauses (600 ms),
   three letters at least: MusicBrainz takes one request a second.
4. A track picked from it plays at once, and its artist's card is made
   behind (0016), with the Spotify id the search found.

## Consequences

- An artist known to MusicBrainz and linked to Spotify can be found,
  played and added from the search again.
- A title alone ("Gold Chains") finds nothing: the artist's name or the
  album's is needed. An artist named like the album asked is found first
  ("Struggler" the band, before the album).
- The answer takes MusicBrainz's time: two or three seconds usually, much
  more when it is busy.

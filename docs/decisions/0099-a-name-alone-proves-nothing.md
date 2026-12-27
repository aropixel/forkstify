# 0099 — A name alone proves nothing: the titles must agree

- **Date**: 2026-12-27
- **Status**: accepted
- **Completes** [0094](0094-every-library-artist-gets-a-card.md) and
  [0097](0097-the-artists-to-identify-by-hand.md)

## Context

A new profile's coverage made cards of namesakes. When MusicBrainz links
an artist to no Spotify id, the first of that name was taken: *Motivés*,
the French band, became Motives of Cleveland; *jean*, the French rapper,
became Carlos Jean. It also made a second card of an artist whose card is
spelled otherwise: *Les VRP* beside Les V.R.P. Joel, 2026-12-27: correct
both.

## Decision

1. **An artist identified by name only must share titles with the Spotify
   artist**: the top titles of its page, read through the session, against
   the titles of its MusicBrainz records. Two in common — one when either
   side has a single title. Among several namesakes, the one sharing most.
2. **None does: no card.** The artist is to identify by hand (0097), its
   reason said (`Unproven`). An artist with no record in the hub's files
   cannot be proven and goes there too.
3. **Spotify not reachable: asked again behind**, never guessed.
4. **A library artist has a card when a card holds its Spotify id**,
   whatever the spelling; and no card is made for an MBID that has one.
5. An artist MusicBrainz links to the Spotify id, or named by hand, is not
   compared: no extra call.

## Consequences

- One Spotify call for each artist MusicBrainz does not link, about one in
  six on Joel's list; the others cost nothing more.
- A wrong link in MusicBrainz still passes: *Addict*, a German band linked
  to the British one's page.
- The cards already made wrong are not looked for.

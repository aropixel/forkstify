# 0095 — An artist's Spotify link, contributed with its evidence and reviewed by the maintainer

- **Date**: 2026-12-26
- **Status**: accepted
- **Completes** [0085](0085-the-reference-process.md) §4,
  [0091](0091-musicbrainz-read-from-the-hub.md) §6,
  [0092](0092-a-raw-card-goes-up-complete.md)

## Context

The hub's files build a discography only for an artist MusicBrainz
links to Spotify, or one the reference has a card for (0091 §6). Over
Joel's library, 37 artists were identified by their name but carry no
Spotify link in MusicBrainz, and 3 carry another Spotify id than the
listener's: their discographies, and those 3 cards, come from the API or
not at all (0094).

The application holds the missing fact: the artist's Spotify id from the
listener's library, and the MBID it chose. But the choice is made by
name, so the pair can be wrong — a homonym —, and the reference cannot
trust any listener with it. Joel, 2026-12-26: the review is his.

## Decision

1. **The application notes the pair** (MBID ↔ Spotify id) when the card
   it makes has a Spotify id MusicBrainz does not link to that artist —
   no link at all, or another one.
2. **With its evidence, computed on the machine**: the artist's
   MusicBrainz releases matched against its Spotify albums by title, as
   the discography's match does (0028) — "11 of 14 releases found on this
   Spotify artist". A homonym shares almost no title. Below a floor the
   pair is not proposed; the floor is a constant, set with the code.
3. **It goes up with the raw card** on the paths of 0085 §4 and 0092 —
   the fork's standing pull request or the hub's — and **is never merged
   automatically**: unlike a pure addition, a card whose Spotify id
   MusicBrainz does not confirm waits for the maintainer's review, its
   evidence in the pull request's text. The reviewer is Joel.
4. **The reference card is where the link lives**: once merged, its
   `spotify` is the contribution. The hub's build reads the reference
   cards' Spotify ids beside MusicBrainz's links — in `spotify/`, in the
   artist file's relations —, and builds the card's discography already
   (0091 §6). Where the card and MusicBrainz disagree, the card wins in
   the files.
5. **Giving the link back to MusicBrainz is the maintainer's gesture**,
   by hand with his own account, as MusicBrainz asks of URL relationships;
   a pre-filled edit form, if MusicBrainz accepts one, is to check
   (`docs/design/musicbrainz-dump.md`). Nothing is sent to MusicBrainz by
   the application.

## Consequences

- An artist missing from the files' discographies is fixed once, for
  every listener, by a merge — without widening the files.
- The maintainer's review grows with the number of likers; the evidence
  is what keeps it quick.
- The build gains one input (the cards' Spotify ids) and one rule (the
  card wins).

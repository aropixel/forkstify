# 0092 — A raw card goes up to the reference only complete

- **Date**: 2026-12-25
- **Status**: accepted
- **Completes** [0085](0085-the-reference-process.md) §4 (what is born
  raw goes into the reference as it is)

## Context

0085 §4 sends up to the reference, automatically, every card or
discography born raw and untouched since: by a standing pull request
from the listener's GitHub fork, or by the hub's pull requests. Neither
sends cards yet — the hub proposes discographies only (0041), the
fork's standing pull request is not written.

The import of a newcomer's library is to give a card to every artist of
the library (the next step after
[0091](0091-musicbrainz-read-from-the-hub.md)), hundreds at once, some
born when MusicBrainz or the hub could not give everything. Joel,
2026-12-25: a card that is not complete is not worth sending.

## Decision

1. **A raw card goes up only when it is complete**: it has its MBID, and
   **its discography file** (`discography/<slug>.toml`, 0028) is in the
   catalog. Until then it stays in the listener's catalog, played and
   proposed there as any card, and goes up with its discography as soon
   as the file comes.
2. **An artist with no release kept has no file** (0028 §4, unchanged),
   so its card does not go up: a card with no record is of no use to
   the reference. The harvest that finds one later completes it.
3. **The same rule on both paths**: the fork's standing pull request and
   the hub's pull requests. 0085's other conditions stay — new to the
   reference, untouched since it was made.
4. **A discography alone goes up as today** (0041, 0044): it completes a
   card the reference already has.

## Consequences

- A newcomer's import does not flood the reference with cards made in
  a hurry; what reaches it carries what the reference needs to play an
  artist by album.
- The rule is to be written with the standing pull request and with the
  hub's card proposals, when they are built.

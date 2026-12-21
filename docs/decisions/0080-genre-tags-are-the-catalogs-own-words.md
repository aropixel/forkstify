# 0080 — Genre tags are the catalog's own words, and mine to change

- **Date**: 2026-12-21
- **Status**: accepted
- **Completes** [0026](0026-audience-what-the-services-report.md),
  [0031](0031-the-catalog-is-cc0.md),
  [0055](0055-links-are-mine.md) and
  [0057](0057-top-tracks-are-mine.md)

## Context

A card's tags are, since the reference was seeded, the artist's four
most-voted MusicBrainz genres, then its country and decade
(`tools/generate-cards.py`, then `core/src/generate.rs`). MusicBrainz's
list of genre names is in its CC0 core, but their association with an
artist is made through its users' tags and votes, which it publishes
under CC BY-NC-SA 3.0: not something a CC0 catalog can carry.
Relicensing the catalog, taking Wikidata's genres, or inferring a new
card's genres from its neighbours were weighed and set aside — the
first makes the catalog non-free and binds every fork, the second adds
a service, the third guesses. The study is in
[`docs/design/musicbrainz-dump.md`](../design/musicbrainz-dump.md).
Joel, 2026-12-21: the reference provides, the user can override
everything.

## Decision

1. **Tags are like links and top tracks**: the reference's are the
   defaults; what I change is a layer in `learned/`, laid over in
   memory, never proposed — as 0055 and 0057 have it.
2. **The reference's tags are its own words.** Where they are missing, an
   agent run now and then over the whole reference proposes them by pull
   request, and the review is the pull request (0025). Its first pass
   retags the reference's cards; MusicBrainz's genres are no longer read
   (`inc=genres` dropped from the generation).
3. **An artist the reference lacks is born without a genre**, with its
   country and decade (MusicBrainz's CC0 core), and says so in one
   sentence. **0026's rule applies without exception**: with no genre
   tag in common, a service's neighbour is `audience`. Nothing is
   guessed.
4. **Tagging is one gesture**: genres chosen from MusicBrainz's genre
   vocabulary (CC0), offered as completions; when a card's tags change —
   by its owner, or when the reference brings them —, 0026's rule is
   played again over its neighbours, and an `audience` that now shares a
   genre becomes `similar`.

## Consequences

- An artist outside the reference branches less until someone names its
  genre: explainable in one sentence, changeable in one gesture.
- The reference has to grow where people listen, so that this stays
  rare.
- To do: the agent and its first pass; the tags layer in `learned/`
  (both stores); the gesture in the app; dropping `inc=genres`.

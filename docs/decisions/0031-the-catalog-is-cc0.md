# 0031 — The catalog is in the public domain (CC0)

- **Date**: 2026-11-29
- **Status**: accepted

## Context

The reference catalog had no licence. Its promise — a free artist database,
shared by the Linux ecosystem, forked and taken along
([0002](0002-shared-forkable-catalog.md),
[0016](0016-broad-base-and-on-the-fly-generation.md)) — had no legal
footing: without a licence, nobody may reuse it. The hosted service
foreseen in
[design/desktop-app-and-website.md](../design/desktop-app-and-website.md)
will receive everyone's cards, notes and patches, which makes the question
pressing. Three candidates were weighed: CC0 (the public domain, MusicBrainz's
choice for its core data), CC BY-SA (attribution and share-alike, made for
works), ODbL (share-alike made for databases, OpenStreetMap's).

## Decision

1. **The reference catalog is dedicated to the public domain under CC0
   1.0** — Joel, 2026-11-29: simplicity, and the same terms as
   MusicBrainz, where most of the catalog comes from. A `LICENSE` holds the
   legal text at the root of `forkstify-catalog`.
2. **Contributions are dedicated under the same terms**: proposing a change
   dedicates what one contributes and confirms it is one's own to give —
   written by oneself, or taken from the public domain. Text copied from
   elsewhere is not taken. `CONTRIBUTING.md` says so; the hosted service
   will ask it at sign-up.
3. Anyone may reuse the catalog, closed products included: that is the
   price of CC0, accepted.

## Consequences

- The application's code stays MIT; the catalog is CC0.
- To check: what the catalog holds that is not ours to dedicate — facts
  read from Deezer (tops, `similar` and `audience` neighbours, 0026) and the
  Spotify artist id of a card. Facts are not protected by copyright, but
  the European database right and the services' terms may still say
  something; CC0 only waives the rights the contributors hold.

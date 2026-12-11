# 0060 — The compilations are matched too

- **Date**: 2026-12-11
- **Status**: accepted — extends
  [0028](0028-the-discography-file-and-its-match.md) §5 (which Spotify
  albums a release is matched against)

## Context

A discography's release plays once it is matched with one of the
artist's Spotify albums (0028 §5). The candidates were the artist's
*albums* and *singles* groups only. Spotify sorts an artist's records in
four groups — albums, singles, compilations, appears on — and files some
of an artist's own records under compilations: Laurent Voulzy's
*Recollection* (2008), in his MusicBrainz discography, sits there, so it
never matched and never played (Joel, 2026-12-11).

Looking at the same artist showed a second hole: a single Spotify only
holds on best-ofs (*Désir, désir*, 1984, is "Désir, désir, Pt. 1" on
*Florilège*, *Saisons*, *21 souvenirs*), which no album match can reach.
A track-level match for a release left without an album was proposed;
Joel kept it for later.

## Decision

1. **The artist's compilations join the candidates** of the album match,
   beside the albums and the singles. Nothing else changes: a compilation
   is taken only by the same title, under the same rule as any album
   (editions dropped, then the kind, then the nearest year). *Appears on*
   stays out: those are other artists' records.
2. **The free search by album** (0049) matches against the same three
   groups.
3. **Resolving a title** in the artist's catalogue (tops, 0048) is
   unchanged: albums and singles only.
4. The match rule goes to **4**: every cached match is due again, and
   plays meanwhile.

## Consequences

- *Recollection* plays as Voulzy's 2008 release.
- A best-of whose title MusicBrainz also lists as a release group now
  plays as it, where it did not.
- *Désir, désir* still does not play: a release whose tracks live only on
  compilations under other titles waits for the track-level match, still
  to settle (`docs/design/catalog.md`).

# 0088 — The names index: the top 50,000 and the cards, with their albums

- **Date**: 2026-12-23
- **Status**: accepted
- **Settles** [0085](0085-the-reference-process.md) §6 (the name → MBID
  index and its albums) and points 9 and 10 of
  [`docs/design/musicbrainz-dump.md`](../design/musicbrainz-dump.md)

## Context

0085 §6 decided that the app carries a name → MBID index wider than the
reference, built by the maintainer from MusicBrainz's dump and published
as a release asset of the catalog repository, so that the search finds an
artist without asking MusicBrainz — only the artist picked and its
discography are read from the API. Its threshold, its names, its albums
and how it is built were left to measure. They were measured on
2026-12-23 (*the name → MBID index* in the design note): 50,000 artists
with their Latin-script aliases weigh 3.1 MB gzipped, and hold 85 % of
the reference's cards and 89 % of the artists the qualify passes named.

## Decision

1. **Who is in it: the 50,000 most known artists, and every card of the
   reference.** Fame is the score of the design note (editions of the
   most-issued record, records reissued three times or more, external
   links). The threshold is a count, not a score: the size stays stable
   from one dump to the next. The reference's cards are added whatever
   their rank — they make up for the score's blind spots (the streaming
   era, the chanson sold in compilations). An artist outside the index
   is still found: the search goes to MusicBrainz then (0049), slower.
2. **Its names: the name, and the aliases in Latin script** of type
   *artist name* — what a European keyboard types: Molchat Doma for
   Молчат Дома, a former name, another spelling. No legal name, no
   search hint, no other script. **The disambiguation is searched too**:
   Kittin, once Miss Kittin, says so only there.
3. **Per artist**: MBID, name, aliases, disambiguation, country (the area
   climbed up to a country), type, first year, Spotify id, score.
4. **The albums in the same file**: the albums and EPs of the indexed
   artists credited to them alone, soundtracks and remixes kept (0029,
   0064), at least one official edition; per album its title, its
   artist, its type and its first year — **no MBID**: once the artist is
   picked its discography comes from the API anyway. About 9.4 MB
   gzipped in all. An album found in the index is matched in its
   artist's Spotify albums as the free search's are (0049, 0065).
5. **The format**: one gzipped text file, `names.tsv.gz`, a line per
   artist then a line per album, tab-separated — gzip because `flate2`
   is already in the workspace.
6. **Built by `forkstify index`**, a maintainer's subcommand reading the
   dump as `forkstify qualify` does, run again at each new dump; the file
   is uploaded to the release `names` of the reference's repository
   (`gh release upload names names.tsv.gz --clobber`).
7. **Fetched by the app** into the shared cache (0034: one copy for every
   profile), looked at once a week through GitHub's API, downloaded only
   when the asset changed, loaded behind the interface's back; without
   it every search goes to MusicBrainz as before.
8. **The search merges it with the cards**, one entry per MBID: an
   indexed artist without a card is listed under the cards, its card
   made from its MBID when it is opened or added; the free search takes
   its artists and its albums from the index before MusicBrainz, and the
   Spotify id it carries.

## Consequences

- A search by artist or by album no longer waits on MusicBrainz's rate
  limit when the index knows the answer; a card made from the index is
  born from its exact MBID, no homonym to break.
- The terminal benefits through the free search; its instant list stays
  the cards'.
- The score's bias stays (point 5 of the design note's list): what the
  index misses is the long tail, found by MusicBrainz.

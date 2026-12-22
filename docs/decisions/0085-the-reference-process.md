# 0085 — The reference's process: MusicBrainz in, an agent to qualify, Deezer out

- **Date**: 2026-12-22
- **Status**: accepted
- **Supersedes** in part [0016](0016-broad-base-and-on-the-fly-generation.md)
  (what a card made on the fly reads),
  [0026](0026-audience-what-the-services-report.md) (no service
  neighbours any more, so no `audience`),
  [0041](0041-the-reference-is-the-top-of-the-pyramid.md) §4 (cards go up
  too) and [0080](0080-genre-tags-are-the-catalogs-own-words.md) §3 (its
  `audience` clause)
- **Settles** the check left open by [0031](0031-the-catalog-is-cc0.md)
  on the facts read from Deezer

## Context

The study of MusicBrainz's dump
([`docs/design/musicbrainz-dump.md`](../design/musicbrainz-dump.md))
explored a light MusicBrainz on the hub, an SQLite base in the app and
MusicBrainz's replication packets, then asked how what costs once could
never cost again. Two findings on the way: MusicBrainz's genre
associations are not CC0 (0080), and **Deezer's developer terms**
(developers.deezer.com/termsofuse, last updated 2026-10-27, read
2026-12-22) count metadata as Deezer's Content, forbid making "a separate
database" of it or local copies (§III.4), limit its use to private,
non-commercial purposes (§III.1), reserve the API to approved developers
(§I–II) and forbid using it with AI (§III.8). The reference, CC0, holds
Deezer's top tracks and `similar`/`audience` neighbours for every card
generated so far, and every card made on the fly reads them again,
without a key.

Joel, 2026-12-22: everything was getting complicated; a simple process
instead, on six bases.

## Decision

1. **The current reference is qualified again by an agent**: genres
   (0080), default links, and top tracks where it can. The agent writes
   its own words from MusicBrainz's CC0 data and what it knows — it does
   not rephrase what came from Deezer: Deezer's tops and links are
   replaced, not transformed. Its work arrives by pull request and Joel
   reviews it (0025).
2. **The reference is widened** — from MusicBrainz's dump among other
   sources, as Joel picks from reduced lists — and the new cards are
   qualified the same way.
3. **Every new datum comes from MusicBrainz's API, CC0 data only.
   Deezer is no longer read**, anywhere: a card made on the fly holds the
   artist's MusicBrainz facts (name, country, years, type, aliases), its
   MusicBrainz relations as links (members, projects, collaborations),
   its Spotify id, no genre, no top; its discography as today (0027).
   Its top tracks, until it has some, are Spotify's, read through the
   session (`spotify::catalogue_of`, already there) and kept on the
   machine, never written into the catalog (0030).
4. **What is born raw goes into the reference as it is**: a card or a
   discography new to the reference and untouched since it was made —
   the app's commits carry their trailer (0017) — is sent up
   automatically: by a pull request from the listener's GitHub fork,
   kept as one standing pull request updated as `Cp` does, behind a
   setting of the profile; by the hub's pull requests for its accounts
   (0041, cards included now). On the reference, a pull request that
   only **adds** files under `cards/` and `discography/` and passes the
   catalog's CI is merged automatically; anything that changes an
   existing file waits for review. Its new artists reach every listener
   as *to discover* (0053, 0054).
5. **An agent qualifies the raw cards afterwards**, cheaply: a scheduled
   workflow on the reference takes the cards arrived raw since its last
   run, in batches, and opens a pull request with their genres, links
   and tops; Joel reviews it.
6. **The app carries a name → MBID index** wider than the reference:
   per artist its MBID, names and aliases, disambiguation, country,
   type, first year, Spotify id and fame score, built by the maintainer
   from the dump, published as a release asset of the catalog
   repository (not committed), fetched and refreshed by the app. The
   search merges it with the cards, one entry per MBID. It spares the
   searches on MusicBrainz: only an artist and its discography are read
   from the API. **The same for albums** if it stays light enough —
   albums and EPs of the indexed artists, to measure first.
7. **What a listener adds on top stays theirs**: their links, tops,
   tags, likes, exclusions — `learned/` (0014, 0055, 0057, 0080) —,
   never sent up automatically; proposing an edited card stays the
   listener's gesture (0056).

## Consequences

- No Deezer in the core: `generate.rs` loses its Deezer calls (search,
  tops, related) and the `audience` typing; `catalog.rs` and `edit.rs`
  lose their mentions. The `audience` links already in the reference go
  with the agent's first pass; the type stays readable until then.
- A new artist branches poorly until the agent's pass: MusicBrainz's
  relations and the vectors only. The pass's rhythm is that delay; the
  listener can link it in the meantime.
- The reference grows with what people listen to; a listener who does
  not want those artists has the comfort, `discover_weight_*` and `ax`.
- The light MusicBrainz on the hub, an SQLite base in the app and the
  replication packets are set aside (the note keeps their trace); no
  anonymous contribution through the hub — a git user contributes from
  their GitHub fork only, a fork elsewhere or the local mode does not.
- Opening pull requests under a listener's GitHub name is a public act:
  the setting is asked once, in plain words.
- To settle (the note): the setting's default; the agent's cost per
  card, measured on a real batch, and its rhythm; the indexes' threshold
  and real size; whether the catalog's CI checks a raw discography
  against MusicBrainz.

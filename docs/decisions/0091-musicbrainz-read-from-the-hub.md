# 0091 — MusicBrainz read from the hub: static files by key

- **Date**: 2026-12-24
- **Status**: accepted
- **Supersedes** in part [0085](0085-the-reference-process.md) (its
  consequence setting aside the light MusicBrainz on the hub)
- **Takes up** the section *Set aside — a light MusicBrainz on the hub*
  of [`docs/design/musicbrainz-dump.md`](../design/musicbrainz-dump.md),
  measured on 2026-12-21

## Context

0085 and 0088 made the reference and the names index the first answer:
when they know an artist, the app does not go out. The light MusicBrainz
on the hub was set aside on 2026-12-22 on that ground.

A friend's first run, on 2026-12-24, showed the limit. He has no
playlist, only liked tracks; the import ended with some thirty artists
added, and every call to MusicBrainz answered *busy*. The reference
covers its maintainer's tastes, not a newcomer's: most of a newcomer's
artists have no card, and each card made reads MusicBrainz several
times, at one request per second per address, with frequent 503s
(MusicBrainz_API/Rate_Limiting, read 2026-12-21). The long tail cannot
all be carried in the reference; it can be carried by the hub.

Two shapes were weighed (Joel, 2026-12-24): static files read by key,
or a copy of MusicBrainz's PostgreSQL database hosted on the hub. The
second would answer no more questions — finding which MusicBrainz artist
a Spotify artist is, is a matching problem, not a storage one — for tens
of GB, a second database server beside MariaDB (0081), an import on the
server at each dump or the replication packets (CC BY-NC-SA, a token),
and an API to write and protect.

## Decision

1. **The hub serves a light copy of MusicBrainz as static files, one
   per key**, under one path of the hub (`/mb/`), sharded by the key's
   first characters:
   - `artist/<mbid>.json` — the artist: name, sort name, type, country,
     years, aliases, disambiguation, relations (members, projects), its
     Spotify link;
   - `spotify/<id>.json` — the MBID behind a Spotify artist id;
   - `name/<key>.json` — the artists a name stands for: the key is the
     core's `match_key(slugify(…))` of their name, their sort name and
     each of their aliases; each entry carries the MBID, the
     disambiguation, the country, the years and the Spotify link if
     any — the homonyms side by side;
   - `discography/<mbid>.json` — the discography as the harvest writes
     it (0028, 0029, 0059 — the `spotify` pasted by hand excepted —,
     0060, 0064, 0065, 0066), ready.

   No code on the hub for them, no database, no account: the web server
   serves them as they are. A git profile reads them as a hub one does
   (0037). CC0 only: every table read is in the dump's CC0 core.
2. **The app reads the hub before MusicBrainz**, the reference and the
   names index still first. A card is made as `draft` makes it today,
   step by step: the MBID if known; else the Spotify id in `spotify/`;
   else the name in `name/`, the candidates linked to another Spotify id
   set aside. MusicBrainz's API stays the fallback — a file that does not
   answer, a hub out of reach, a name written otherwise with no alias to
   match it.
3. **Built from the dump by a scheduled GitHub Actions workflow** on the
   application's repository, once or twice a week: the core reads the
   dump as a stream, writes the files, a manifest (a hash per key) and
   the list of what changed since the previous build, diffed against its
   manifest. Published as release assets with their checksums. Nothing
   on the maintainer's machine.
4. **The hub fetches each build on its scheduler (0082)**, checks the
   checksums, unpacks into a new directory and switches a symbolic link:
   no secret of the server on GitHub, never a half-updated tree.
5. **What changed is published**: `changes/<build>.json` names the keys
   whose file changed — a record appeared, edited, gone (merged away,
   with its new MBID) —, `latest.json` the current build. The app reads
   the lists since the build it last read and fetches again only its own
   artists' files. A record appeared for one of them **is** the
   new-release watch ([new-releases.md](../design/new-releases.md)).
6. **In two steps**: first `artist/`, `spotify/` and `name/` — what a
   card needs to be born without MusicBrainz, about 110 MB gzipped for
   the first two (measured), `name/` to measure; then `discography/`,
   for the artists with a Spotify link (326,360 of 1.06 million), the
   tracks being 70 % of the whole.

## Consequences

- A newcomer's import no longer waits on MusicBrainz: a card is born
  from two or three small files, in the time of an HTTP request.
- The same reading of the dump serves the reference's harvest and the
  hub: the same rules, the same files everywhere.
- The hub's availability matters more, without being required: the
  API is still there behind it.
- About a million small files on the hub's hosting, more with `name/`:
  its inode limit and the unpacking time are to check before the first
  build.
- What stays unanswered stays unanswered with any store: an artist
  MusicBrainz does not know, homonyms none of which has a Spotify link.
  The lasting fix for a missing link is to add it on MusicBrainz; the
  next dump brings it to everyone.
- The names index (0088) stays as it is; the same build may write it
  later.

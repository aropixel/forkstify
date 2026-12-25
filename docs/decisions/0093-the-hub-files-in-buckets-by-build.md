# 0093 — The hub's MusicBrainz files: buckets, by build, gzipped

- **Date**: 2026-12-25
- **Status**: accepted
- **Supersedes** [0091](0091-musicbrainz-read-from-the-hub.md) §1 (one
  file per key) and §4 (the switch by a symbolic link)

## Context

0091 serves a light copy of MusicBrainz as static files, one per key.
Measured on the export of 2026-12-16 (the design note,
[`musicbrainz-dump.md`](../design/musicbrainz-dump.md)): 2.9 million
files of 50 to 250 bytes for step 1 alone. On a filesystem of 4 KB
blocks each takes a block and an inode — about 12 GB and 2.9 million
inodes for 500 MB of content, twice that while two builds coexist; on
an object store (S3, R2), as many paid writes per build. And two parts
of 0091 lean on the hub's own server: the switch by a symbolic link,
and compression left to the web server.

Joel, 2026-12-25: the decision must hold on another hosting too, a
cloud bucket included.

## Decision

1. **One file per bucket, not per key.** A bucket holds every key that
   begins with its prefix, as one JSON object key → value:
   - `artist/<4 hex>`: the MBID's first four characters — 65,536
     buckets, about 16 artists and 4 KB each;
   - `name/<4 hex>`: the first four hexadecimal characters of a hash of
     the name key (FNV-1a, 32 bits, written once in the core and shared
     by the build and the app);
   - `spotify/<3 hex>`: the first three hexadecimal characters of the
     same hash of the Spotify id — 4,096 buckets; not the id's first
     characters, which vary little (128 bits in base 62: 485 buckets on
     the first build);
   - `discography/<4 hex>`, step 2, as `artist/`.

   About 135,000 files for step 1, about 600 MB on disk, a lookup of
   about 2 KB gzipped (measured on the first build).
2. **Each build under its own path**: `<build>/artist/abcd.json.gz`…,
   the build named by the dump's date. **`latest.json`**, at the root,
   names the current build and the builds still kept (two). A path never
   changes content: cached for good by any server or CDN. Replaces the
   symbolic link: the hub unpacks a new build beside the old one, then
   rewrites `latest.json`; a bucket is written the same way by the
   workflow, the old builds removed by its lifecycle rule.
3. **The files are gzipped, `.json.gz`, and the app inflates them**
   itself: nothing asked of the server — no `gzip_static`, no
   `Content-Encoding`.
4. **The files' address is a setting**, distinct from the hub's,
   derived from it by default (`https://hub.forkstify.app/mb/`): the
   same files can move to a bucket or a CDN without touching the hub,
   and a hub hosted by someone else can point at ours.
5. **A name with no Latin letter** (49,505 artists, Молчат Дома) is keyed
   by its Unicode fold — case-folded, letters and digits kept —, the
   core's `slugify` giving it no key.

## Consequences

- The same files fit a web server, an object store or a CDN; a
  build costs about 135,000 writes, not 2.9 million.
- A lookup downloads a bucket instead of a file: a few KB more, the same
  one call.
- The manifest and the change lists (0091 §3, §5) are unchanged: by
  key, whatever the bucket.

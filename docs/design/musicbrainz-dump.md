# Harvesting from the MusicBrainz dump

Note opened on **2026-12-21** on a question from Joel: MusicBrainz
publishes its whole database; could the reference's discographies be
harvested from it, to cut the calls to the API and its limits? A second
question came with it: where do the cards' genre tags come from, and
under which licence?

Nothing is coded. **Decided** = Joel's call; **direction** = proposed,
uncontradicted; **to settle** = open question.

## Decided on 2026-12-21 (Joel)

**The dump serves the reference, on the maintainer's side, and nowhere
else for now.** Not in the app (7 GB to download is no player's
business); not on the hub (below, *what stays on the API*).

**No new service for the genres.** Wikidata was weighed and set aside:
Joel does not want forkstify to depend on one more service, and the
catalog stays CC0 — relicensing it under CC BY-NC-SA to keep
MusicBrainz's genres was weighed too and set aside (non-free for the
distributions, share-alike on every fork, the vectors drawn into it).
The tags become **the catalog's own words**: where they are missing, an
agent run now and then over the whole reference proposes them by pull
request, and the review is the pull request (0025).

## What the core asks MusicBrainz today

| Use | Calls | Who pays them |
|---|---|---|
| The discography harvest (`forkstify discography`, `core/src/releases.rs`) | two paged browses per artist — the release groups (`inc=url-rels`), then the official releases with their recordings (`inc=recordings+release-groups+url-rels`) —, by batches of 25 | mostly the maintainer, for the reference (448 files on 2026-12-21); the others receive the files through the catalog or the hub (0027, 0041) |
| A card made on the fly (`core/src/generate.rs`) | the artist (`inc=genres+artist-rels+url-rels`), a search by name, a Spotify link turned into an MBID (`url?resource=`) | each listener, now and then |
| The free search (0049) | `artist?query=`, then `release-group?query=` | each listener, at a human pace |
| The new-release watch ([new-releases.md](new-releases.md)) | one query per watched artist | each listener, in the background |

The limit (MusicBrainz_API/Rate_Limiting, read 2026-12-21): **one request
per second on average per IP address**, 503 beyond; spread the calls, do
not poll for changes. The harvest is the one use that meets the limit
head-on: hours for the reference, by batches.

## The dumps — read on 2026-12-21

- **The full PostgreSQL export**, twice a week. Its core,
  `mbdump.tar.bz2`, is **7 GB** compressed and **CC0**: one
  tab-separated file per table under `mbdump/`. The rest
  (`mbdump-derived` 513 MB, `mbdump-edit` 16 GB…) is **CC BY-NC-SA 3.0**.
- **The JSON dumps**, one `.tar.xz` per entity, in the API's shape:
  artists 2 GB, release groups 1 GB, **releases 22 GB**. Mostly CC0;
  annotations, genres, ratings and tags inside them are CC BY-NC-SA.
- **The live feed**, hourly replication packets: a token, free for
  non-commercial use, and the packets are CC BY-NC-SA. Not needed: twice
  a week is plenty for discographies.

**Every table the harvest reads is in the CC0 core.** Checked against
`@CORE_TABLE_LIST` in `lib/MusicBrainz/Server/Constants.pm` of
musicbrainz-server (2026-12-21): `artist`, `artist_alias`,
`artist_credit`, `artist_credit_name`, `release_group`,
`release_group_primary_type`, `release_group_secondary_type_join`,
`release`, `release_country`, `release_unknown_country`, `medium`,
`track`, `recording`, `url`, `l_artist_url`, `l_release_url`,
`l_release_group_url`, `l_artist_artist`, `link`, `link_type`, `genre`.
The associations of genres to artists (`artist_tag`, `tag`,
`artist_meta`) are in `mbdump-derived`.

## Direction — a harvest that reads the dump

- **What it does**: the same harvest, the same files. Every rule of
  0028, 0029, 0059, 0060, 0064, 0065 and 0066 stays — they speak of
  release groups, releases, their types and dates, which the tables hold
  as the API does. Only the source changes: one pass over the dump writes
  the discography of every card of the reference at once, instead of
  hours of batches.
- **The rest comes with it**: the artists' projects (`l_artist_artist`,
  0029), the Spotify links of releases and release groups (0059 keeps a
  pasted one), the Spotify link of each artist (`l_artist_url`, 0048) —
  all from the same pass, no call.
- **New releases**: what a dump has that the previous one did not, for
  the reference's artists. The reference gains them twice a week; the
  hub and the forks follow, as they follow the files today.
- **Where it runs**: on the maintainer's machine, in a container like
  every build; a command of the CLI beside `forkstify discography`. The
  dump is kept outside any repository, and only the files it yields are
  committed.
- **What stays on the API**: the long tail — a card made on the fly, an
  artist the reference lacks, the free search, a listener's own watch.
  A few calls per listener, at a human pace: the limit does not bite
  there. A search index on the hub was weighed and set aside: MySQL's
  fuzzy matching is far below MusicBrainz's, and git users would come to
  depend on the hub, which 0037 keeps optional.

## Direction — reading the tables as a stream

Two ways to read the dump:

1. **Stream the tables straight out of `mbdump.tar.bz2`**, in Rust
   (bzip2 and tar), keeping in memory only what touches the reference's
   artists: their `artist_credit` rows first, then the release groups
   and releases credited to them, then the mediums and tracks of those
   releases. Nothing to install, nothing left on disk but the archive;
   the cost is that the tables come in the archive's order, so it may
   take two passes.
2. **Import the needed tables into a PostgreSQL container** and query
   them. Easier to query, but an import of an hour or so and tens of GB
   of disk.

The first is proposed: the harvest stays one command, with no database
to keep.

## Genres — the cards' tags and their licence

**Where they come from** (checked 2026-12-21): a card's tags are the
artist's **four most-voted MusicBrainz genres**, then its country and
its decade. Both pipelines do it alike: `tools/generate-cards.py`, which
seeded the reference (`inc=genres`, the first four by count), and
`core/src/generate.rs` (`facts`, `compose_tags`) for every card
made since.

**Why it matters**: the *list* of genre names is in MusicBrainz's CC0
core (`genre`); their *association* with an artist is made through the
users' tags and votes, which MusicBrainz_Database lists as supplementary
data — "tags (including genre associations)" —, under **CC BY-NC-SA
3.0**. The data licence page does not say whether data read through the
API is covered the same way, but nothing says otherwise. The reference
catalog is dedicated to the public domain
([0031](../decisions/0031-the-catalog-is-cc0.md)): an attribution,
non-commercial, share-alike source does not fit under it. Whether four
genre words per artist are protectable at all — a fact, or an extraction
from a protected database — is a legal question this note does not
settle.

**The way out**, decided above: the catalog's own words, an agent
proposing the missing ones on the reference by pull request. The ways
weighed: Wikidata's genres (CC0, one more service), relicensing the
catalog (CC BY-NC-SA), asking MetaBrainz.

**What a tag does in the engine** — why missing tags are not harmless:

- **0026's rule**: a Deezer neighbour stays `similar` only when the two
  cards share a genre tag, otherwise it is `audience`; a card with no
  genre tag turns all its neighbours into `audience`.
- **The leaps** (`docs/tuning.md`): between `leap_floor_*` and
  `leap_trust_*`, a leap needs a genre tag in common with the branch.
- **The vectors** are made from the card's text, its tags with it.

So a card born without genres branches less and leaps less until it is
tagged.

## To settle

1. **When MusicBrainz's genres go**: now — the reference's 516 cards
   retagged by the agent's first pass, `inc=genres` dropped from the
   generation — or only if their licence becomes a problem. The dump
   harvest reads the CC0 core, where the genre associations are not:
   it could not carry them anyway.
2. **A card made on the fly in a fork**: born with country and decade
   only, its genres written by its owner — or by the agent once the card
   reaches the reference; and 0026's rule waiting for a genre tag rather
   than turning every neighbour into `audience` at birth.
3. **The agent**: what it reads to propose a tag (the card, its links,
   its neighbours' tags, its own knowledge), how often, and how many
   cards per pull request — beside [agent.md](agent.md).
4. **The stream's memory**: the size of `track` and `recording` for the
   reference's artists alone is to be measured on a real dump before the
   design is fixed.
5. **The new releases**: whether the listener's own watch
   ([new-releases.md](new-releases.md)) keeps asking the API for the
   artists outside the reference, or waits for the reference.
6. **How often**: every dump (twice a week), or once a week.

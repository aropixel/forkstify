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

## Widening the reference — measured on 2026-12-21

Joel: could the dump give the major artists and their discographies, to
make the reference complete — and on which criteria? MusicBrainz's
popularity data (ratings, statistics, tags, edits) is outside the CC0
core, so the criteria are what the core shows. Measured on the export
of 2026-12-16 (`mbdump.tar.bz2`, 7.9 GB): **one pass over the whole dump
takes 8 minutes** (lbzip2 then a tar stream, in a container), memory a
few GB.

- **3,072,060 artists**; 693,612 with at least one album or EP credited
  to them alone (secondary types: none, or soundtrack, remix,
  mixtape/street — 0029 and 0064 keep the first two; without mixtapes,
  Young Thug fell to rank 459,865).
- **The raw signals are noisy**: the editions count is topped by
  self-publishers with thousands of digital editions in one or two
  countries (Tôle-Ache first); the countries count by digital releases
  that list 200 countries at once.
- **The signals that hold**: the number of distinct **labels** of an
  artist's official editions, the number of its records **reissued**
  (three official editions or more), its most-issued record, a Wikidata
  link (21 % of all artists, 94 % of the reference's), its aliases. A
  mix of them on a log scale ranks first Ennio Morricone, Miles Davis,
  The Beatles, Elton John, Pink Floyd, David Bowie…; around rank 2,000
  Beth Orton, Juanes, Stray Cats; around 5,000 Sparklehorse, Tryo,
  Zola Jesus; around 10,000 Miles Kane, Christian Löffler; around 20,000
  the obscure.
- **The reference against it** (505 of its 516 found): 94 in the top
  1,000, 145 in the top 2,000, 232 in the top 5,000, 297 in the top
  10,000, a median rank of 6,329. The reference is a listener's, wide
  and personal (French, Czech, niches): the dump finds the **canon**,
  not anyone's taste — they complete each other.
- **The biases**: the physical era — reissues and labels favour the
  past; a streaming-era artist ranks low (Aya Nakamura 12,535, Flavien
  Berger 83,012); film composers and jazz rank very high (many
  soundtracks, many reissues); Japan is well documented.
- **The graph's own gaps**: the reference links to **428 artists that
  have no card** (517 links, nearly all `audience`), 66 of them linked
  from two cards or more — Fleetwood Mac, James Brown, Future,
  Nightmares on Wax, Sharon Van Etten, Wax Tailor among them.

## Direction — three sources to widen the reference

1. **The graph's gaps first**: the artists the reference already links
   to. No criterion needed: the catalog grows along its own edges
   (0016). Their names come from Deezer; the dump's names and aliases
   resolve them, the linking card's context breaking homonyms.
2. **The demand**: the artists the hub's accounts had to make on the
   fly — a count of accounts, nothing personal (0043 to check) —, which
   is also what makes 0080's genre-less cards rare.
3. **The canon from the dump**, by the mix above, in waves (the first
   2,000, then 5,000), the biases known: the first two sources make up
   for the recent artists the canon misses.

Each card still needs what the dump does not hold: its top tracks and
neighbours (Deezer, one call per artist), its tags (the agent, by pull
request, 0080), its vector. The waves are sized by what can be reviewed.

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

1. ~~When MusicBrainz's genres go; a card made on the fly~~ — settled
   by [0080](../decisions/0080-genre-tags-are-the-catalogs-own-words.md):
   they go now, the agent retags the reference, a card outside it is born
   without a genre and is tagged by one gesture.
2. ~~(merged into 1)~~
3. **The canon's first wave**: how many artists, and whether the film
   composers and jazz are tempered in the score or taken as they come.
4. **The agent**: what it reads to propose a tag (the card, its links,
   its neighbours' tags, its own knowledge), how often, and how many
   cards per pull request — beside [agent.md](agent.md).
5. **The stream's memory**: measured for the artists' tables (a few
   GB); `track` and `recording`, which the discographies need, are still
   to be measured.
6. **The new releases**: whether the listener's own watch
   ([new-releases.md](new-releases.md)) keeps asking the API for the
   artists outside the reference, or waits for the reference.
7. **How often**: every dump (twice a week), or once a week.

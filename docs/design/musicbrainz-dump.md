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
business). The hub was first set aside too (below, *what stays on
the API*); Joel reopened it the same day — *a light MusicBrainz on the
hub*, further down.

**No new service for the genres.** Wikidata was weighed and set aside:
Joel does not want forkstify to depend on one more service, and the
catalog stays CC0 — relicensing it under CC BY-NC-SA to keep
MusicBrainz's genres was weighed too and set aside (non-free for the
distributions, share-alike on every fork, the vectors drawn into it).
The tags become **the catalog's own words**: where they are missing, an
agent run now and then over the whole reference proposes them by pull
request, and the review is the pull request (0025).

## Decided on 2026-12-22 — the reference's process (0085)

The narrowing below led, the same day, to
[0085](../decisions/0085-the-reference-process.md): Deezer's developer
terms (2026-10-27) forbid a database of its metadata and local copies,
so Deezer is no longer read; every new datum comes from MusicBrainz's
CC0 data and goes into the reference raw — a standing pull request from
the listener's GitHub fork, or the hub's —, pure additions merged
automatically; an agent qualifies the cards (genres, links, tops) by
reviewed pull requests; the app carries a name → MBID index, and an
albums index if it stays light. Contributing through the hub without an
account was weighed and refused (Joel: dangerous). The reference grows
with what people listen to — *its cards contained* below no longer
holds; the comfort, `discover_weight_*` and `ax` keep a listener's
branches theirs (the multiplier slides linearly between comfort 0 and
5).

## Narrowed on 2026-12-22 (Joel)

After the ways explored below, Joel narrowed it down, pragmatically:

- **The reference is widened from the dump, by hand, and stays
  contained.** The agent draws reduced lists from the dump (the graph's
  gaps, the canon by the fame score…); Joel picks what enters. No artist
  that serves nothing. The discographies of the artists picked come out
  of the same pass over the dump, with no call to the API.
- **The search stays in memory, no database in the app.** The cards and
  the harvested tracks are scanned as today (`Catalog::search_names`,
  `search_harvested`); for a reference of a few thousand artists the
  only care is to fold each title once at load, not at each keystroke.
  A card holds no aliases: an `aliases` field filled from the dump's
  `artist_alias` (CC0) would be a format change, to decide if the search
  asks for it in use.

**Direction — a name → MBID index wider than the reference.** One line
per artist — MBID, name, sort name, aliases, disambiguation, country,
type, first year, Spotify id, fame score —, a gzipped TSV loaded in
memory. It finds an artist outside the reference with no network,
ranked by fame, and gives its MBID and Spotify id at once: a card made
on the fly no longer searches MusicBrainz by name nor turns a Spotify
link into an MBID (`generate.rs`); only the artist and its discography
are still read from the API, once. Proposed threshold: the artists with
a Spotify link (326,360, about 15 MB gzipped, estimated; every artist
kept would be 39 MB, measured). Rebuilt when the maintainer passes over
a dump, no deltas — an artist too new for it falls back on MusicBrainz's
search. Published as a **release asset of the catalog repository**, not
committed (every version would weigh in the history forever), fetched
by the app and refreshed when it changes, for both stores.

**Direction — what costs once never costs again.** A discography read
from the API is MusicBrainz facts, the same for anyone: it is pooled
automatically — the hub accepts it (0044) and gives it up to the
reference (0041). A card is judgement: it enters the reference only by
Joel's pick. So the reference's `discography/` may be **wider than its
`cards/`** — the cards contained, the discographies a shared cache —,
and every file in it is then refreshed for free by the maintainer's
pass over the dump, its new releases with it: once an artist has been
paid for somewhere, no one pays for it again.

**What stays on the API**: an artist outside the index; the discography
of an artist no one has fetched yet; the search by album (0049) — 3.7
million titles are too many for an index in the app.

**Set aside on 2026-12-22**, for this narrowing: the light MusicBrainz
on the hub (static files, change lists, scheduled workflow), an SQLite
base embedded in the app (FTS5 search, deltas by SQLite's session
changesets — it worked on paper, the size unmeasured), and incremental
updates from MusicBrainz's replication packets (CC BY-NC-SA, a token,
made for a full PostgreSQL mirror — a packet names rows by internal id,
so applying it to a light base means keeping the ids and foreign keys;
a question to MetaBrainz on the licence would come first). The sections
below are kept as the trace of the exploration.

## The qualifying agent (0085, 1 and 5) — four trials on 2026-12-22

Ten cards of the reference, chosen to vary: David Bowie, Dinosaur Jr.,
Daniel Bélanger, DG 307 (no discography), Tata Bojs, Françoiz Breut,
Toumani Diabaté, Arnaud Rebotini, Casseurs Flowters, Peter Kernel. A
throwaway script (nothing written into the catalog) built each card's
context from MusicBrainz facts only — name, years, origin, its
`member`/`collab`/`family` links, its records and up to 200 track titles
from its discography —, never Deezer's tops and links nor the current
tags (Deezer's terms forbid feeding its content to an AI, §III.8), and
asked `claude -p --safe-mode --tools ""` with a JSON schema, as `:suggest`
does (`core/src/suggest.rs`). The code then checked the answer: genres
in MusicBrainz's vocabulary (2,232 names, CC0, `ws/2/genre/all`), tops
among the discography's titles, links well formed. Costs as Claude Code
reports them, at the API's list price; with a subscription they are
quota, not money.

| Trial | Model | Cost a card | Links (10 cards) | Verdict |
|---|---|---|---|---|
| one card a call, 30 neighbours by vectors and country | Opus 5.5 | $0.148 | 41 | good, but the genre vocabulary written to the cache at every call, never read; the neighbours skewed by the bad tags |
| one call for 10, the whole catalog's names | Opus 5.5 | $0.043 | 34 | as good, more cautious: fewer links |
| the same | Sonnet 5.5 | $0.018 | 24 | **set aside**: tops invented (7 of 8 for Casseurs Flowters, Orelsan's songs, caught by the check), links outside the catalog, MusicBrainz relations repeated, wrong genres |
| two calls of 5, "aim for 3 to 6 links" | Opus 5.5 | $0.061 | 51 | more links, some padding (Hariprasad Chaurasia for Toumani Diabaté) |
| **two calls of 5, links from anywhere, no list given** | Opus 5.5 | **$0.054** | 49 — 16 to a card, 33 to an artist without one | **the best**: Roxy Music, Iggy Pop, Eno, Scott Walker, Kraftwerk for Bowie; Jean Leloup, Pierre Lapointe, Richard Desjardins, Karkwa for Bélanger; Ballaké Sissoko, Bassekou Koyaté, Salif Keita for Diabaté |

What the trials show:

- **The genres** come out far better than MusicBrainz's votes: Daniel
  Bélanger from "dance, electronica, pop" to *chanson québécoise, pop
  rock, singer-songwriter*; Peter Kernel, who had none, *art punk, noise
  rock, post-punk*. Given the vocabulary, every genre proposed was in it;
  without it (the first card), none was.
- **The tops**, chosen in the discography's titles, are the songs people
  know (Bowie: Space Oddity, "Heroes", Life on Mars?, Changes). The agent
  flags covers ("Just Like Heaven", "Werewolf"). No discography, no tops
  (DG 307).
- **The links must not be drawn from the catalog** (Joel): a list of
  candidates biases them towards the maintainer's cards and taste, and
  the agent can only link to what exists — Bélanger stayed linkless
  while Jean Leloup, Desjardins and Harmonium have no card. Free, the
  agent names an artist and its country; the code resolves the name.
- **The links to an artist without a card are the widening list**: an
  artist named by several cards is an obvious candidate for Joel's
  picks — the graph's gaps (source 1 above), drawn by the agent rather
  than by Deezer.
- **The check is indispensable**: it caught every invention.
- **The agent says what it does not know** ("somewhat", "the order of
  the tops is my estimate"): known = `well`, `somewhat`, `barely`, `no`.
- **A flaw to fix**: a relation (Black Strobe, Rebotini's own project;
  Sidiki Diabaté, Toumani's son) comes out as `influence`. Relations are
  MusicBrainz's to give.
- **The first pass** over the 517 cards, at $0.054: about $28, in
  batches of 5, about 35 s a batch.

## Decided — `forkstify qualify` (0086)

A command of the CLI, run by the maintainer on a clone of the reference,
in the core (the prompt, the check and the writing in Rust beside
`suggest.rs`; Claude Code called as `claude -p`, no LLM client in the
core — [agent.md](agent.md)).

1. **Which cards**: those born raw since the last pass — no genre tag,
   or no top, or no link but MusicBrainz's —, and on the first pass every
   card of the reference. `--limit` bounds a pass.
2. **What is sent, per batch of 5**: the genre vocabulary once, then per
   card its MusicBrainz facts, records and up to 200 titles (those found
   on several records first). Nothing from Deezer, no list of the
   catalog's artists.
3. **What comes back** (JSON schema): `known`; 1 to 4 genres from the
   vocabulary; 5 to 10 tops from the card's titles; up to 8 links — an
   artist's name and country, a type (`similar`, `scene`, `influence`),
   a strength of 3 to 5, why in one sentence; the relations it sees
   (member, own project, family) apart, never written as links; a note.
4. **The check, in code**: a genre outside the vocabulary, a top outside
   the titles, a malformed link are dropped and listed in the pull
   request. A link's name is resolved to a card of the reference (its
   name, its aliases) or, without one, to an MBID through the name → MBID
   index, its country breaking homonyms; an ambiguous or unknown name is
   listed, not guessed. A relation is compared with MusicBrainz's and
   only listed.
5. **What is written**: the card's tags, tops and links (0085 replaces
   the Deezer ones); the vectors regenerated; one commit per batch on a
   branch `qualify/<date>`, trailer `Forkstify: qualify <version>`; a
   pull request per pass, read card by card — genres, tops, links with
   their reason, what was dropped, the notes and the `known` level.
6. **The widening list**, beside the pull request: the artists linked
   without a card, with how many cards name them and their MBID — what
   Joel picks from.
7. **Where it runs**: on Joel's machine first, his Claude Code
   subscription; a scheduled workflow with an API key later, once the
   prompt is settled.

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
  depend on the hub, which 0037 keeps optional. Both objections are
  answered by the direction below, which replaces this bullet if Joel
  takes it.

## The dump kept on the maintainer's machine (2026-12-22)

Joel: keep it — it serves the name → MBID index, the qualify passes and
the widening. The export of 2026-12-16 lives in
`~/.cache/forkstify/mbdump/` (`mbdump-20261216.tar.bz2` and its
`MD5SUMS`), with the tables taken out of it as they are needed under
`mbdump/` (`artist`, `artist_alias` first). Outside any repository: the
archive is CC0 but 7.9 GB. Not backed up; downloaded again if lost.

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
- **The fame score, refined the same day** with Joel (soundtracks no
  longer counted, the little-known out): `3·log(1 + editions of the
  most-issued record) + log(1 + records reissued) + log(1 + external
  links)` — the labels dropped, they carried prolific niches. A famous
  artist has one record issued again and again (Springsteen 187
  editions, Lady Gaga 170), a niche one does not, however much it
  publishes (Merzbow 17, Muslimgauze 9); the links lift the streaming
  era. The top: Springsteen, Miles Davis, Lady Gaga, Kate Bush, Carole
  King, The Beatles, Pink Floyd, Taylor Swift…; Merzbow falls to 132,
  Muslimgauze to 862, Coltrane stays 29th, Aya Nakamura rises to 4,598.
  The reference against it: 121 in the top 1,000, 169 in the top 2,000,
  254 in the top 5,000, a median rank of 4,859.
- **The graph's own gaps**: the reference links to **428 artists that
  have no card** (517 links, nearly all `audience`), 66 of them linked
  from two cards or more — Fleetwood Mac, James Brown, Future,
  Nightmares on Wax, Sharon Van Etten, Wax Tailor among them.

## Decided — the names index (0088, Joel, 2026-12-23)

The recommendation below, taken whole: the top 50,000 by fame as a count
and every card; the name and the Latin-script artist names, the
disambiguation searched too; the albums in the same file, same
threshold, without MBIDs; gzip; built by `forkstify index` (Rust, in
`core/src/names.rs`), uploaded to the release `names` of the reference,
fetched into the shared cache once a week when the asset changed. The
search lists the index's artists without a card under the cards, their
card made from the MBID; the free search asks the index for artists,
albums and Spotify ids before MusicBrainz. Points 1 to 4 of *still to
settle* below are settled; the score's bias (5) stays.

## The name → MBID index — measured on 2026-12-23

Measured for [0085](../decisions/0085-the-reference-process.md) §6 and
point 9 below, on the export of 2026-12-16, by a throwaway Python script
over the extracted tables (two passes, 7 minutes, under 2 GB of memory;
the script stays out of the repository). Nothing is built into the app:
the format and the threshold are Joel's call.

**Method.**

- **The fame score** as refined on 2026-12-21: `3·log(1 + official
  editions of the most-issued record) + log(1 + records with three
  official editions or more) + log(1 + external links)`. A record is a
  release group of type album or EP credited to the artist alone, its
  secondary types within remix and mixtape/street (no soundtrack, live,
  compilation…); an edition is a release with the status *official*; the
  links are the artist's `l_artist_url` rows. 2,200,680 artists have a
  score above zero. The ranking reproduces the 2026-12-21 one — the top
  Springsteen, Miles Davis, Lady Gaga, Kate Bush, Carole King, The
  Beatles…, Coltrane 29th, Merzbow 132nd, Muslimgauze 863rd, Aya Nakamura
  4,601st —, with Ennio Morricone at 11,790 (his soundtracks no longer
  count) and Flavien Berger at 39,440. The reference's median rank comes
  out at 5,380 (4,859 on 2026-12-21: the definition of an edition or a
  record differed slightly then, unrecorded).
- **One line per artist**, tab-separated, the fields of 0085 §6: MBID,
  name, aliases (joined by `|`), disambiguation, country (ISO code, the
  area climbed through "part of" up to a country), type (one letter),
  first year, Spotify id (from `l_artist_url`, 479,510 artists have
  one), score (one decimal). No sort name.
- **Aliases**, four variants: *v0* the primary name only; *v1* plus the
  aliases of type *artist name* (or untyped) **in Latin script**; *v2*
  plus those in any script; *v3* v2 plus the *search hints*. Legal names
  are never kept (a person's civil name, noise for a search). An alias
  whose folded form (case, accents, punctuation) equals the name or an
  alias already kept is dropped.
- **Albums**: per indexed artist, its release groups album or EP
  credited to it alone, secondary types within soundtrack and remix
  (0029, 0064), with at least one official edition; per line the title,
  the artist's line number in the artist index, the type, the first
  year — with or without the release group's MBID.
- **With the cards**: the reference's 517 cards (all found in the dump)
  added to the top when they fall outside it.
- **Coverage**: the reference's cards, and the 685 artists named
  without a card in the four widening lists of 2026-12-22
  (`qualify-*.md`), resolved by name or alias, homonyms broken by the
  country the list gives then by the score — 684 resolved, 78 of them
  among homonyms, one not found (Miss Kittin: MusicBrainz now calls her
  *Kittin*, "fka Miss Kittin" in the disambiguation only, no alias).
- Sizes in MB (10⁶ bytes); gzip `-9` (Python), zstd `-19`.

**The artist index**, the top N only:

| Top N | score ≥ | names v0 → v3 | v0 raw / gz / zst | v1 raw / gz / zst | v2 zst | v3 zst |
|---:|---:|---|---|---|---:|---:|
| 10,000 | 9.64 | 10,000 → 20,949 → 23,926 → 26,711 | 1.00 / 0.61 / 0.55 | 1.17 / 0.68 / 0.62 | 0.66 | 0.67 |
| 25,000 | 7.80 | 25,000 → 44,471 → 48,951 → 53,527 | 2.44 / 1.49 / 1.33 | 2.74 / 1.63 / 1.45 | 1.50 | 1.53 |
| 50,000 | 6.24 | 50,000 → 79,095 → 85,257 → 91,693 | 4.71 / 2.85 / 2.50 | 5.15 / 3.06 / 2.69 | 2.76 | 2.79 |
| 100,000 | 5.09 | 100,000 → 143,318 → 151,893 → 161,576 | 9.26 / 5.61 / 4.86 | 9.90 / 5.93 / 5.13 | 5.23 | 5.28 |
| 200,000 | 4.16 | 200,000 → 263,754 → 275,829 → 289,852 | 18.1 / 10.9 / 9.35 | 19.0 / 11.4 / 9.75 | 9.89 | 9.97 |
| 500,000 | 2.77 | 500,000 → 594,383 → 611,081 → 632,197 | 41.7 / 24.4 / 20.6 | 43.1 / 25.1 / 21.2 | 21.4 | 21.6 |

The cards outside the top cost next to nothing: 212 cards added to the
top 10,000 (v1 0.63 MB zst instead of 0.62), 126 to 25,000, 79 to
50,000, 53 to 100,000, 30 to 200,000, 11 to 500,000. An entry costs
about 42 bytes compressed, most of it the MBID and the Spotify id, which
do not compress.

**The albums index**, for the same artists (cards included):

| Top N | albums and EPs | with MBIDs raw / gz / zst | without MBIDs raw / gz / zst |
|---:|---:|---|---|
| 10,000 | 184,679 | 13.0 / 7.07 / 5.87 | 6.12 / 2.49 / 1.93 |
| 25,000 | 319,421 | 22.2 / 12.1 / 10.0 | 10.4 / 4.25 / 3.24 |
| 50,000 | 475,611 | 32.9 / 18.0 / 14.9 | 15.3 / 6.29 / 4.77 |
| 100,000 | 744,366 | 51.2 / 28.1 / 23.2 | 23.7 / 9.79 / 7.39 |
| 200,000 | 1,072,638 | 73.9 / 40.5 / 33.4 | 34.2 / 14.1 / 10.7 |
| 500,000 | 1,678,573 | 115 / 63.5 / 52.4 | 53.4 / 22.3 / 16.9 |

(The "without" counts are the top's alone, a few hundred lower.)

**Coverage**:

| Top N | cards inside (of 517) | widening names inside (of 684) | with a Spotify id |
|---:|---:|---:|---:|
| 10,000 | 305 (59 %) | 474 (69 %) | 9,564 |
| 25,000 | 391 (76 %) | 574 (84 %) | 22,229 |
| 50,000 | 438 (85 %) | 611 (89 %) | 37,922 |
| 100,000 | 464 (90 %) | 645 (94 %) | 72,250 |
| 200,000 | 487 (94 %) | 663 (97 %) | 130,630 |
| 500,000 | 506 (98 %) | 677 (99 %) | 206,823 |

At the boundaries (rank in brackets):

- **10,000** — the top's own edge: Collin Walcott, Kenny Drew, Flatsch!;
  cards just in: Andrea Laszlo De Simone (9,678), Georges Moustaki
  (9,960); just out: Laurent Voulzy (10,082), Massilia Sound System
  (10,165), Roméo Elvis (10,208); widening names just in: Ariane Moffatt
  (9,866), Zakir Hussain (9,959); just out: Ghinzu (10,064), Jean Leloup
  (10,083).
- **25,000** — Frontliner, Sho Baraka, Carolina Liar; cards in: Eyedress
  (24,242), Frustration (24,982); out: Babx (25,523), Cheveu (25,567),
  Cabadzi (25,637); names in: State of Bengal, The Blasters (24,651); out:
  Jacco Gardner (25,068), Arcángel (25,431).
- **50,000** — Death of Giants, YO1YO, Frog Concert; cards in: Radio
  Elvis (48,347), Adèle Castillon (48,510), Nerez (48,698); out: TV Girl
  (50,836), Cyril Cyril (51,188), Star Feminine Band (52,528); names in:
  Métal Urbain, Mister V (48,298); out: Desorden Público (50,368),
  Louis-Jean Cormier (51,847).
- **100,000** — Kepone, Alianza, Kirk MacDonald; cards in: Spook & the
  Guay (98,957); out: Priessnitz (100,379), The Magnetix, Usé (103,152);
  names in: Kojaque, Dabin (98,269); out: Alan Braxe (107,694), Marie et
  les Garçons, Allain Leprest (118,873).
- **200,000** — Ondo Fudd, Hans-Joachim Kulenkampff; cards in: DG 307,
  Maceo & the Macks (194,059); out: Saults (202,891), Akwid (213,963);
  names out: Delta 5 (213,796), Pannalal Ghosh.
- **500,000** — Гетьман, The Misanthropic Apathy; cards in: 0800
  (490,666); out: Dalle Béton, Suikon Blaz AD, Hope Sandoval (609,095);
  one card has no score at all (Guilhem Valaye: no album, EP nor link in
  MusicBrainz).

**The other thresholds of point 9**: *every artist with a Spotify link*
is 479,510 artists — all of them scored, but only 206,823 in the top
500,000, so it is a long tail of its own (estimated ~20 MB zst at 42
bytes an entry, not written out); 68 of the reference's cards and 43 of
the 684 widening names have no Spotify link in MusicBrainz, so it is no
coverage criterion. *Every artist* is 3,072,060, about 130 MB zst by the same
rate (estimated): out of the question.

**Recommendation** (Joel's call):

- **The top 50,000 by fame, the reference's cards always added**, names
  v1 (primary name + Latin-script artist names): **2.7 MB with zstd,
  3.1 MB with gzip**. It holds 85 % of the cards and 89 % of the artists
  the qualify passes named — what a listener of this reference is likely
  to type. Each doubling beyond buys about five points of coverage for
  twice the size (100,000: 90 % / 94 % for 5.1 MB); below, 25,000 loses
  nine points of cards for 1.4 MB saved. What the index misses
  still goes to the free search on MusicBrainz (0049), so a miss is a
  slower answer, not a dead end.
- **Aliases v1**: the Latin-script artist names (+58 % of names for +7 %
  of size) are what a European keyboard types — the transliteration
  of a name in another script, a former name, another spelling. The
  other scripts (v2) and the search hints (v3) add 3 % and 1 % of size,
  little either way: take them if the search is meant to serve Cyrillic or
  Japanese keyboards.
- **gzip rather than zstd**: `flate2` is already in the workspace, zstd
  would be a new dependency for 12 % less on the artists, 24 % on the
  albums; sobriety says gzip.
- **Albums: without their MBIDs**, title → artist line. 0085 §6 already
  reads an artist's discography from the API once it is picked, which
  gives the release group's MBID; carrying it triples the albums' size.
  At the same top 50,000 that is **4.8 MB zst / 6.3 MB gzip** for
  475,000 albums and EPs, against 14.9 / 18.0 with MBIDs. The albums
  then cost about twice the artists: the whole asset ~9.4 MB gzip at
  50,000, ~5.9 MB at 25,000.
- **The index carries the country and the disambiguation**: they are
  what broke 78 of the 684 homonyms here, and what a list in the search
  shows to choose between two *Her*.

**Still to settle**:

1. The threshold (the recommendation above) and whether it is written
   as a count (a stable size) or as a score (6.2 for the top 50,000 — a
   stable membership, the count drifting with each dump).
2. Albums in the same asset or a second one fetched apart, and whether
   their threshold is the artists' (one rule) or lower.
3. The line format itself — this TSV was a measuring device, not a
   proposal; a binary MBID (16 bytes) would save little once compressed.
4. A renamed artist with no alias, like Kittin: whether the
   disambiguation is searched too.
5. The bias the score keeps (point 3 and *the biases* above): the
   streaming era ranks low, which the cards and the qualify passes'
   names partly make up for — Flavien Berger (39,440) is inside, TV Girl
   (50,836) just outside.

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

## A light MusicBrainz on the hub (Joel, 2026-12-21; set aside 2026-12-22; decided 2026-12-24, 0091)

**Decided by [0091](../decisions/0091-musicbrainz-read-from-the-hub.md)**
after a friend's first run (only liked tracks, some thirty artists
added, MusicBrainz *busy* on every call): static files by key, a fourth
kind beside the three below — `name/<key>.json`, the artists a
normalized name stands for (name, sort name, aliases through the core's
`match_key`), the homonyms side by side —, so that the name search
`draft` falls back on today needs no query either. A copy of the
PostgreSQL database was weighed and refused: it answers no more cases.
The text below is the study as it was written.

**Measured on 2026-12-25** (export of 2026-12-16, a throwaway Python
pass; the kept artists approximated — album, EP or single, the
secondary types of the harvest, without the official-release check):

| Kind | Files | Raw | Gzipped as a stream | Average file |
|---|---|---|---|---|
| `artist/` | 1,063,947 | 263 MB | 67 MB | 247 B |
| `spotify/` | 337,595 | 17 MB | 7.5 MB | 51 B |
| `name/` | 1,499,971 | 217 MB | 59 MB | 144 B |
| **Total** | **2.9 million** | **497 MB** | **133 MB** | |

- **49,505 artists have a name with no Latin letter** (Молчат Дома):
  the core's `slugify` gives them an empty key. Their `name/` key must
  be another fold — Unicode case-folded, letters and digits kept — and
  Spotify, which shows the original script, asks by it.
- `name/`: one artist per key at the median, 4 at the 99th percentile,
  260 at most (`p`); 77,120 keys hold homonyms.
- 1,374 Spotify ids are linked to more than one MBID: `spotify/<id>`
  holds a list.
- **The files' weight on disk is not their size**: on a filesystem with
  4 KB blocks, 2.9 million files of 50 to 250 bytes take about 12 GB
  and 2.9 million inodes, for 500 MB of content. Hence a direction:
  **buckets** — one file per key prefix (`artist/abc.json` holding every
  MBID beginning `abc`, 4,096 files of about 65 KB, 15 KB gzipped;
  `name/` by a hash of the key), the app reading the bucket and taking
  its key. A few thousand files, the same two calls, about 15 KB a
  lookup. To settle with the hosting's limits.

**Settled by [0093](../decisions/0093-the-hub-files-in-buckets-by-build.md)**
(2026-12-25): buckets of 4 hexadecimal characters (3 for `spotify/`,
by a hash), each build under its own path with `latest.json`, gzipped
files the app inflates, their address a setting — so that a web server,
an object store or a CDN all do. **Step 1 built** by `forkstify mb`
(`core/src/mb.rs`) on the export of 2026-12-16: 1,011,652 artists (the
official-release check now applied), 1,534,457 name keys, 332,511
Spotify ids; 135,169 files, 318 MB gzipped, 593 MB on disk; **66
seconds** on the extracted tables, the download and the extraction
aside. An artist is written in the shape of the API's
`artist/<mbid>?inc=artist-rels+url-rels+aliases` (the relations the
format knows, the Spotify link as a `free streaming` URL), so that
`generate::facts` can read either. `name/` entries carry no fame score
yet: whether the app needs one to order homonyms is to see with the
client.


Joel's idea: the hub holds a light copy of MusicBrainz, and the app asks
the hub instead of MusicBrainz and its limit.

**What the app needs** — the four uses of the table above, genres gone
with 0080:

| Use | What the hub holds |
|---|---|
| A card made on the fly | the artist (name, sort name, type, country, years, aliases, disambiguation), its relations (members, projects), its Spotify link; a Spotify link → MBID index |
| Its discography | its albums, EPs and singles, each with its earliest official release and that release's tracks — the file `discography/<slug>.toml` itself, ready |
| The free search | names and aliases, records' titles, ranked by the fame score (*widening the reference*) |
| The new-release watch | what changed for a list of MBIDs since a date |

**Measured on the export of 2026-12-16** (one pass, about 10 minutes;
kept as the harvest keeps — album, EP or single, no secondary type but
Soundtrack, or Remix on an album or an EP; per group its earliest
official release):

| Part | Count | Gzipped JSON |
|---|---|---|
| Artists credited on a kept record, with aliases, relations, Spotify link | 1,063,694 of 3,072,060 | 69 MB |
| The search's names (names and aliases only) | the same | 39 MB |
| Records (title, date, type, artists, Spotify link) | 3,766,252 | 357 MB |
| Tracks (position, title, recording MBID) | 24,825,731 | 1.06 GB |
| **Total** | | **about 1.5 GB**, against 7.9 GB for the dump |

The tracks are 70 % of it; without them, artists and names make 110 MB.
326,360 artists and 943,157 records carry a Spotify link.

**What it brings**: a discography in one call instead of pages at one
request a second; the same reading of the dump for the reference's
harvest and for the hub, so the same rules and the same files
everywhere; a search ranked by fame (typing "Air" finds the French
band first); no limit and no outage of MusicBrainz in the listener's
way. A dump a few days old is fine for discographies.

**Static files, read by key** (Joel, after a friend's hint): no query
on the hub at all. The app always knows the key — an MBID, a Spotify
id —, so each answer is a file at an address it can compute:

- `artist/<mbid>.json` — the artist, its aliases, relations and Spotify
  link;
- `discography/<mbid>.json` — the discography file, ready;
- `spotify/<id>.json` — the MBID behind a Spotify link.

About a million small files, sharded by the key's first characters.
The hub's web server serves them as they are: **no code on the hub**,
no database, no rate limit to write, HTTP caching for free. Public by
nature, no account — a git profile reads them as any other (0037); the
app falls back to MusicBrainz's API when a file does not answer, the
API client is already there. Object storage (an S3) would do as well,
one more service; the hub's server is enough until the traffic says
otherwise.

**The search, in the app**: a key-less query cannot be a static file.
The app downloads the **names index**, written by the same build: per
artist its name, sort name and aliases with its MBID; what tells
homonyms apart — MusicBrainz's disambiguation ("French electronic
duo"), country, type, first year —; its fame score, to rank. 39 MB
gzipped for every artist kept; with a threshold far less — only the
326,360 artists with a Spotify link, since the app plays nothing else,
perhaps 15 MB (not measured). **Downloaded once, never again whole**:
the change lists name every artist born, merged away or renamed, and
the artist file holds its names, so the app keeps its index up to date
for the same few tens of KB a day. It searches locally — no network, no latency, typo tolerance written in
Rust, ranked by the fame score; it works without the hub too. The other
way, an index file per name prefix (`names/ai.json`…), downloads
nothing ahead but tolerates no typo.

**Weighed and set aside** (2026-12-21): a database on the hub —
MariaDB's FULLTEXT (no typo tolerance, poor with accents), PostgreSQL
with `pg_trgm` and `unaccent` (good, a second database server),
Meilisearch (the best search, a service to run), one SQLite file with
FTS5 (no service, partial typo tolerance); and reading a database over
HTTP range requests (SQLite as sql.js-httpvfs did, DuckDB on Parquet) —
no proven Rust library for the first, a heavy dependency for the
second. AWS's S3 Select would tie forkstify to AWS (closed to new
customers in 2024, not verified).

**Knowing what changed** — no file is invalidated, the changes are
published:

- Each build writes a **manifest**, the hash of each file's canonical
  content by key, kept beside the build as an asset; the next build
  diffs against it.
- Each build publishes **`changes/<build>.json`**: the keys whose file
  changed, with what changed — `release` (a record appeared), `edited`,
  `gone` (an MBID merged away, with its new MBID). `latest.json` names
  the current build and the builds still kept.
- The app keeps the last build it read; on start (or once a day) it
  reads `latest.json`, then the change lists since its build, keeps the
  keys of its own artists, and fetches those files again. A `release`
  for one of its artists **is** the new-release watch
  ([new-releases.md](new-releases.md)), with no call per artist.
- Each file also carries its build and hash: a conditional request
  (`If-None-Match` on the server's ETag) confirms a file cheaply, for an
  app that missed too many builds.
- **Measured between the exports of 2026-12-15 and 2026-12-16** (one
  day): 2,017 keys changed of 1.06 million — 419 artists born, 12 gone,
  250 artist files and 1,390 discographies changed, 956 of them with a
  record that was not there the day before (a new release, or an old
  record entered late), 240 Spotify links. The change list: 136 KB,
  46 KB gzipped. Of the reference's 516 artists, 10 touched, 4 with a
  new record. A week would be in the order of ten thousand keys and a
  few hundred KB — a listener's app fetches a handful of files.
- The names stay stable (`<mbid>.json`): the change lists say when to
  read again. Names carrying the hash (`<mbid>.<hash>.json`, cached
  forever) were weighed: they need a manifest of a million entries on
  the app's side, for nothing the change lists do not already give.

**The update, automated, off the maintainer's machine:**

- *Not incremental from MusicBrainz*: the live feed's replication
  packets are CC BY-NC-SA, need a token (free for non-commercial use),
  and apply to a full PostgreSQL mirror of MusicBrainz (Live_Data_Feed
  and About/Data_License, read 2026-12-21).
- *A full rebuild is cheap*: one pass, read as a stream — downloaded,
  decompressed and read on the fly, the dump never written to disk.
- **A scheduled GitHub Actions workflow** on the public repository,
  once or twice a week: the core reads the dump, writes the files, the
  manifest and the change list. A standard runner on a public repository
  is free and unlimited — 4 CPU, 16 GB of memory, 14 GB of disk, 6 hours
  a job (GitHub's runner reference, read 2026-12-21).
- **It publishes them compressed**, as release assets with their
  checksums: CC0, nothing against it being public.
- **The hub fetches them itself** on its scheduler (0082), checks the
  checksums, unpacks into a new directory and switches a symbolic link
  at once: no secret of the server on GitHub, never a half-updated tree.
- The reference's harvest reads the same files: no separate pass on the
  maintainer's machine either.
- **The comparison needs no old dump**: each build publishes its
  manifest (a hash by key, a little over a million lines, 20 to 40 MB);
  the next one downloads it, hashes its own files and diffs, in
  seconds. One dump downloaded per build, the new one.
- **A build's cost, estimated** (not yet run on a runner): the download
  of 7.9 GB, from minutes to an hour depending on MetaBrainz's server
  (2.3 MB/s from here on 2026-12-21); decompressing and reading, 15 to
  20 minutes on 4 CPU (8 here on 6 cores), a few GB of memory in Rust
  — the Python prototype used up to 13 GB, too close to a runner's 16;
  writing and compressing, minutes, 1.5 GB of the 14 GB disk. **30 to
  90 minutes**, once or twice a week, free.
- **To keep in mind**: a full download once or twice a week is the
  dumps' intended use, daily would not be polite; GitHub suspends the
  scheduled workflows of a public repository without activity for 60
  days (from memory, to verify).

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
   GB); the light pass, `track` included, ran in Python within a
   13 GB container (2026-12-21) — the core in Rust will hold less.
6. **The new releases**: whether the listener's own watch
   ([new-releases.md](new-releases.md)) keeps asking the API for the
   artists outside the reference, or waits for the reference. The
   reference's artists, and every discography in its cache, get theirs
   from the maintainer's pass over the dump.
7. **How often**: every dump, or once a week. The export directory
   listed two exports, on 2026-12-15 and 2026-12-16: the rhythm is to
   be confirmed.
8. ~~The light MusicBrainz on the hub~~ — set aside on 2026-12-22,
   decided on 2026-12-24 by
   [0091](../decisions/0091-musicbrainz-read-from-the-hub.md). Its own
   questions come back: the release assets' size limit (2 GiB a file,
   from memory, to verify), the hosting's inodes and the unpacking time,
   the size of `name/` (every artist under every key of its names), the
   path and sharding on the hub.
18. **An artist MusicBrainz does not know**: no store answers. A card
    without an MBID (against 0009), or the listener sent to add it on
    MusicBrainz?
19. **Homonyms with no Spotify link**: break the tie by comparing each
    candidate's `discography/<mbid>.json` with the albums the app reads
    on Spotify through the session — a direction, more reliable than
    today's "identified by name alone, to review".
20. **Giving a Spotify link back to MusicBrainz** (0095, 5): whether
    MusicBrainz's artist edit form can be seeded with a URL and its type
    from a link, so that Joel's gesture is one click per merged pair;
    not verified. Read 2026-12-26 in MusicBrainz's list of external
    resources: **SAMBL** (sambl.lioncat6.com) shows which of a streaming
    artist's releases MusicBrainz links — the same evidence as 0095's, a
    check for the reviewer —; **Harmony** (harmony.pulsewidth.org.uk, open
    source) and **a-tisket** seed a *release* from its Spotify address;
    whether Harmony also offers the artist's link, to check. The same
    list points to the **Live Data Feed** (replication packets), which
    could replace the full export the workflow downloads twice a week —
    its terms not read.
9. ~~**The name → MBID index's threshold**~~ — 0088: the top 50,000 by
   fame and every card, the albums beside, ~9 MB gzip.
10. **The search in memory**, tried on real queries once the reference
    has grown — accents, typos, homonyms; whether cards need aliases.
11. ~~The pull requests of discographies~~ — 0085: pure additions
    passing the CI are merged automatically.
12. **The first lists**: which source first (the graph's 428 gaps, the
    canon's top), and how long a list Joel wants to pick from.
13. ~~The fork's setting~~ — Joel, 2026-12-22: **on by default**, for
    raw data only (0085, 4).
14. **The qualifying agent** (0085, 1 and 5): its cost per card on a
    real batch, its rhythm, its batch size — beside [agent.md](agent.md)
    and point 4.
15. ~~The CI on a raw discography~~ — Joel, 2026-12-22: not checked
    against MusicBrainz, not for now; the catalog's CI as it is.
16. ~~A link to an artist without a card~~ — written at once (0086).
17. ~~`forkstify qualify`~~ — the direction confirmed by Joel,
    [0086](../decisions/0086-forkstify-qualify.md).

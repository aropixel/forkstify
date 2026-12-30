# Progress

Updated on **2026-12-29**. This file is the entry point for picking the work
back up: what is done, what is waiting on Joel, what comes next.

## The first track of a journey was skipped (2026-12-29)

Joel: starting a journey from a track, the first one often did not play —
an error notice — and the second did. Starting over a track that plays
stops it, and librespot's `Stopped` was read once the new journey was in
place, the last request id known still being the old track's: taken for
the end of the first track, it skipped it ("nothing came out").
`sound::Requests` now holds the current request: none between a load and
the `PlayRequestIdChanged` that answers it, nor while a track's address is
looked up. **To check**: neither compiled nor tested yet — the machine
crashed during each run (2026-12-30); run `bin/test`, then listen.

## A liked track does not like its artist (2026-12-28)

Joel: liking a track lit the artist's heart too. `Learned::liked` no
longer reads the tracks' likes
([0102](decisions/0102-a-liked-track-does-not-like-its-artist.md)): the
card's heart, the "liked" filter and the terminal's `◦` follow. The track's
like still adds the artist; `:suggest` keeps reading it
(`liked_or_a_track`). Tested, not seen in the app.

## A record added by hand (2026-12-28)

*Národ psích vojáků* (Psí vojáci) is typed as a compilation by
MusicBrainz, so the harvest left it out. "Add a record" on the artist's
card now takes a record's MusicBrainz page
([0101](decisions/0101-a-record-added-by-hand.md)): `core/src/record.rs`,
`Command::AddRecord`, `by_hand = true` in the file, kept by every harvest.
It asks MusicBrainz's API, for that record only — the hub's files do not
hold it. Read on the real MusicBrainz by an ignored test (its 14 tracks);
the gesture and the Spotify match not seen in the app.

*Le Tour de -M-* was refused, "no official edition": its DVD, dated
`2001`, sorted before the CD of `2001-05` and has no track to give. An
edition all in video is now passed over (2026-12-29); tested, the gesture
not tried again in the app.

The hub, which refuses the fields it does not know, takes `by_hand` since
it was deployed at `30083ba`. Not done: the records left out listed on the card; the terminal.

## The public profile, after its revised mockup (2026-12-28)

Joel revised "Website · a public profile, the map first" (Claude Design,
page "Website · Signal"). On the hub: the name, the counts and *pick from*
on one line; the map without its links at first (*none*, *all*, *only
X's*), its controls laid over it, ten artists at most drawn and named from
afar, those that cover neither each other nor the controls; an extract of
the catalog (six artists) beside the tastes; then the albums liked, what
was played lately and the links tied. New pages: `/@name/albums` and
`/@name/played` (ten artists, no more), each behind its part's switch.

The albums and the links go the last first: `learned/` now keeps their day
([0100](decisions/0100-the-day-of-a-like-and-of-a-link.md)), those with
none after. Joel's own were dated from his fork's history (64 albums, 148
links). His other computers are to be updated before they play.

Where the data differs from the mockup: the hub keeps no picture, so
initials stand in, on the app's gradients; a green dot is *liked* in the
app, which no switch of the profile publishes (0074), so here it is
*familiar*, and only when the familiarity is shown.
The patches published, absent from the mockup, keep their block.
"My profile" (`/account`) is unchanged. Deployed at `4483701`.

## The tracks Spotify blocks, on the album's page (2026-12-28)

*Cocoon Crash* (K's Choice) showed 6 tracks of 14: Spotify plays no more
in France, on any of its three editions. The match now keeps them apart
(`Tail::blocked`, `AlbumCard.blocked`), greyed on the page, never drawn nor
queued. A cache of before does not know them: the match is made again when
an album of the artist is opened, and the page reads itself again. A match
a failed call cuts short is no longer kept over the one before. Not done:
an album opened from a journey outside the discography (`tA`), the terminal.

## Alerts piling up on an artist's page (2026-12-28)

DVA's card opened while the hub was silent and with no `discography/`
file: the failure told the page, which read its card again, which asked
the hub again, a notice a round. `Session::stopped` holds a page's
rereading for a minute after a failure (or an empty answer); *fetch it
again* sends `Rediscover`, which tries the hub at once. In the corner, the
rule of one notice of a kind never ran — a dangling `else` in
`lib/notices.svelte.ts` —, and failures escaped the ceiling of three: both
fixed. Nine notices the app showed by their code have their words. The
loop's end was not replayed against a silent hub in the real app.

## The artists the 85 link to (2026-12-28)

#29 to #31 merged, the 185 artists they link to without a card were made:
149 raw cards (#32) and 32 whose Spotify id MusicBrainz lacks or gets wrong
(#33), both merged; all 181 qualified in aropixel/forkstify-catalog#37,
five completed by hand. Left out: Pan Ron (no record on MusicBrainz),
Obsesión (not on it); Michel Cloup Duo and a misspelled Meyhem Lauren
pointed at the cards that exist. The Polish band 1984 has no Spotify page.
These 181 name 412 others without a card, listed in the passes' reports.

A defect seen, not fixed: `generate::draft` ties a MusicBrainz relation to
a card **by name** (`Known::slug_of`), so Electric Six's drummer "M."
became -M-; it should compare MBIDs. **Waiting on Joel: merge #37.**

## The narrow header, on the showcase and the hub (2026-12-27)

From Joel's mockup "Site · en-tête mobile" (Claude Design, page
"Website · Signal"): under 960px (the mockup said 760; a tablet was too
tight), the header is one line of 60px stuck to the top, with the logo,
the account and a menu that covers the page (the showcase's pages, the
account, the language). The showcase and the hub have the same one;
signed in, the hub keeps the name in the bar. Between 961 and 1100px the
wide header is closer together, so that French holds on one line.

## 85 artists of a second harvest into Joel's profile (2026-12-27)

A new profile's harvest found artists Joel's own lacked; 85 picked. Two
had a card. 66 raw cards in aropixel/forkstify-catalog#29; 16 whose
Spotify id MusicBrainz does not confirm in #30, a draft with its evidence
(four had been a namesake's or half a duo's); all 82 through `qualify` in
#31, on top of both, 79 qualified, then eight completed by hand. Rhume,
Jean and Tokyo are unknown to the agent and still have no link. Michel
Fugain & Le Big Bazar has no record on MusicBrainz, so its card stays in
Joel's fork (0092). The qualified branch is merged into the fork already
and the artists written *added*. The automatic merge did not take #29: it
found no open pull request for the commit — to look at. Merged on
2026-12-27.

## Namesakes and second cards (2026-12-27)

[0099](decisions/0099-a-name-alone-proves-nothing.md), after Joel's new
profile gave *Motivés* and *jean* somebody else's card and *Les VRP* a
second one: `generate::identify` compares titles (`shared_titles`) through
`spotify::heard`, `library::card_finder` knows a card by its Spotify id,
`Catalog::slug_of_mbid`. 236 core tests; the real names checked against the
hub's files (`the_namesakes_of_a_real_library`, `--ignored`) with titles
given to the test: the reading through the session not yet seen live in
the setup.

## The screen that creates the cards (2026-12-27)

With 377 cards to make, the coverage step listed every name, its alerts
and its buttons at the bottom of the page. Redrawn after Joel's mockups
("Setup · creating the cards", page "App · Signal"): `Coverage.svelte`,
its state in `lib/covering.svelte.ts`, for the assistant and the
settings' setup page alike. `SetupProgress::Card` now gives the artist's
name and why it has no card, as a code. An artist the files do not know is
listed to identify at once (`Backlog::uncovered`), and can be named or
set aside while the cards are being made, with no session open
(`setup_identify`, `setup_set_aside`): the backlog is written item by
item under a lock, and the session's own backfill waits for the end
(`setup::covering`). "Create the rest" uses an MBID given meanwhile.
Left out on purpose, agreed with Joel: carrying on in the background
(two writers on one catalog), and choosing among homonyms instead of
pasting the MusicBrainz page. Checked with a mocked core in a headless
browser, in both languages, and for real
on a throwaway copy of a profile: 342 cards in 6 min 20, 35 artists left
to identify (that run could not commit, the copy's files belonging to
another user in the container; a run of five, with the right user,
committed its cards and discographies).

## 0.4.0 released (2026-12-27)

Joel went through the app's first launch on a new profile: good, two
things apart, both done. Spotify's "Various Artists", brought in by a
liked compilation, had its card and its discography made: left out of the
library by its Spotify id, at the harvest and when an older `library.toml`
is read. The language is chosen at the top of the welcome (0058), written
to the profile's config at once. The changelog's Unreleased section covers
0094, 0096 and 0097. Released on
Joel's word: both archives published and checked against their
SHA256SUMS; the Arch package at 0.4.0-1, built to prove it, not pushed
to the AUR.

## MusicBrainz read from the hub (2026-12-24)

A friend's first run went badly: no playlist, only liked tracks; the
import ended with some thirty artists added, and every MusicBrainz call
answered *busy*. Read in the code, two filters add to the outage: an
artist counts as added only with a card, and step 8 proposes a card
only from a score of 5 (`COVERAGE_FLOOR`, a liked track = 1), 30 at most
(`COVERAGE_CAP`) — so a liker's artists at 1 to 4 tracks are never
proposed — and each card made reads MusicBrainz. Not confirmed on his
data.
Decided: [0091](decisions/0091-musicbrainz-read-from-the-hub.md) —
the light MusicBrainz on the hub set aside on 12-22 comes back, as
static files by key (`artist/`, `spotify/`, `name/`, then
`discography/`), built by a scheduled workflow from the dump, fetched
by the hub; a copy of the PostgreSQL database weighed and refused.
`name/` answers the case with no id: a Spotify artist MusicBrainz has no
link for is looked up by its normalized name, as `draft` does today.
Next: the import for a liker — every liked artist *added* (0053), its
raw card born from the names index without a network call — to check
in the code, then decide; then the build (the core reading the dump into
files), measuring `name/` and the hosting's inodes.
Checked in the code the next day: every library artist is already
*added* (`is_added` counts the library); what the friend missed is
cards — an artist without one is nowhere. Joel: the hub first, since
without it the discographies of hundreds of artists cost hours of
MusicBrainz; and a raw card goes up only complete,
[0092](decisions/0092-a-raw-card-goes-up-complete.md) — its MBID and its
discography file. Found on the way: **0085 §4 is not written** — no
standing pull request from the fork, and the hub proposes
discographies only; 0092 is to be written with them.
Order agreed: measure the build on the local dump (file count, `name/`'s
size) while Joel checks the hosting's inode and space limits; step 1 of
the build (`artist/`, `spotify/`, `name/`) served by the dev hub; the
app's client; `discography/` from the dump reusing `releases.rs`'s
rules; the workflow and the hub's fetch; then the import.
Measured the same day (detail in the design note): 2.9 million files,
497 MB raw, 133 MB gzipped; 49,505 names in no Latin letter, for which
`slugify` gives no key; 1,374 Spotify ids on several MBIDs. On disk, one
file per key would take about 12 GB of 4 KB blocks and 2.9 million
inodes: buckets by key prefix proposed (4,096 files a kind, ~15 KB gzip
a lookup) — would amend 0091 §1. The hosting surveyed with Joel
(details kept private): files of 200 bytes do take 4 KB each there.
Decided: [0093](decisions/0093-the-hub-files-in-buckets-by-build.md) —
buckets of 4 hex characters, each build under its own path with
`latest.json`, gzipped files the app inflates, their address a setting,
so that any web server, object store or CDN will do.
**Step 1 of the build written**: `forkstify mb [catalog] [--out <dir>]
[--build <name>]` (`core/src/mb.rs`, the countries shared with
`names.rs`), on the local dump in 66 seconds — 1.01 million artists,
1.53 million name keys, 332,511 Spotify ids, 135,169 files, 318 MB
gzipped; `spotify/` by a hash after a first try by the id's first two
characters gave 485 buckets. Checked by hand: `air` (13 homonyms),
`cure`, `молчатдома` and its alias `molchatdoma`, `odezenne`.
Then **served by the dev hub** (`hub/application/public/mb/`, ignored
by git; the stack on 18080/18443 with `PROJECT_HTTP_PORT` and friends
when another project holds 80 and 443; `castor build` needs
`COMPOSE_PROGRESS=plain` when the shell sets it to `tty`), and **the
app's client** (`mb::artist`, `mb::linked`, `mb::named`; a bucket cache
in memory, `latest.json` asked again ten minutes after a failure; the
address in `[musicbrainz] files`, else the profile's hub's `/mb/`, else
`https://hub.forkstify.app/mb/`, `off` for the API only). `generate`
reads the files before the API at each step: the artist, the Spotify
id → MBID (an id the files do not link goes to the name, not to the
API), the name (a name they do not hold goes to the API's search), the
Spotify link of a card; `identify` now prefers the candidate linked to
the Spotify id in hand. `forkstify mb --look <name> [--spotify <id>]`
shows the card that would be born and the API calls it took: Молчат
Дома, Air, Odezenne, Joy Division — **0 calls, under 0.1 s, while
MusicBrainz answered busy** that evening. Found: with an id linked to
nobody, the homonyms come in no order — "Air" with a wrong id fell on a
dance producer, not the French band; the files' names want a fame score,
or the tie broken by the discography (point 19 of the note).
Then **step 2, the discographies** (2026-12-25, Joel: and a fame
score): `forkstify mb` now reads the releases, their dates, media,
tracks and recordings, and the Spotify album links, and writes
`discography/<4 hex>.json.gz` with the harvest's rules — 321,191
discographies (the artists with a Spotify link and the cards, 0091 §6),
719 MB, 200,199 files in all; 7 min 18 s, 7.8 GB of memory at the peak.
Compared with the reference's 1,626 files harvested from the API:
99.95 % of their releases found (the 587 more are records entered since
or remix records from before 0064), 99.9 % of the dates once a missing
month or day counts as later — as MusicBrainz reckons a first date —,
97.3 % the same edition (the rest, editions of one day, singles mostly:
a tie the API broke otherwise). `releases::harvest` reads the files
first — the artist, its projects, their discographies —, the API for
what they lack. `name/` entries carry the fame score of the names index
(`names::fame`, one formula for both), the best known first.
`forkstify mb --look` shows the discography too: Odezenne's 28 records,
0 API calls. **The gap**: Michel Cloup has no Spotify link in
MusicBrainz, so no discography in the files, and the harvest fell back
on the API — busy. The small artists a newcomer brings are those
without a link. Building every kept artist's discography (1.01 million)
was tried and stopped: this machine (15 GB) ran out of memory while
writing. Weighed with Joel: widening would cost about +0.5 GB a build
(~1.2 GB of discographies, ~19 KB a lookup) and the build's memory cut
first; measured on Joel's library (522 artists), **14 % have no Spotify
link** in MusicBrainz, at every score alike. **0091 §6 stays** (Joel):
those discographies cost a few API calls each, behind — the card is
born complete without them, and goes up only once its discography came
(0092). The import must queue them in the background and try again
later, never wait on them.
Then **the workflow and the hub's fetch** (2026-12-25):
`.github/workflows/mb.yml`, once a week (Mondays, 2026-12-26; twice
a week before) and by hand — the latest
export's name from MetaBrainz's `LATEST`, nothing done when its
`mb-<date>` release exists; the disk cleared of the runner's toolchains,
the archive streamed and checked against its SHA256 as it comes down,
only the tables the build reads taken out (`forkstify mb --tables`, a
test keeps the list true to the code); the previous build's manifest
fetched; `forkstify mb catalog --out out --build <date> --previous …`;
one tar per kind, the manifest, the change list and `SHA256SUMS` as
the assets of a release `mb-<date>`, never the latest one; four builds
kept. Not run yet. The change list (0091 §5): the manifest now names
its build; `--previous <manifest>` writes `changes/<build>.json` — the
keys changed by kind, and the artists gone with the MBID they were
merged into (`artist_gid_redirect`); tried on a doctored manifest:
Odezenne's discography, the name `odezenne`, an old MBID of Joy
Division's, an unknown one gone with none. The hub: `app:mb:fetch`
every six hours (`App\MusicBrainz\Builds`, `MB_REPOSITORY`) — the
newest `mb-` release, each asset checked, unpacked beside the others,
`latest.json` written last with the two builds kept and the twelve
change lists; tested with GitHub mocked (four tests); the private
deploy keeps `public/mb/`. On the way: `bin/signal` run — the hub's copy
of `layout.ts` had fallen behind the app's (its exports unchanged) and
held the hub's tests back; the hub's `vendor/` reinstalled.
Run by hand the same evening (Joel): **success in 52 minutes** — 37 to
stream and take out the tables (19 GB, the SHA256 matching MetaBrainz's),
5 for the build, the rest the toolchain; the release
[`mb-20261216`](https://github.com/aropixel/forkstify/releases/tag/mb-20261216)
holds `artist.tar` 171 MB, `name.tar` 178 MB, `spotify.tar` 17 MB,
`discography.tar` 803 MB, the manifest 75 MB; `v0.3.0` stays the latest
release. The dev hub's `app:mb:fetch` took it in 5 min 23 s (downloaded,
checked, unpacked), served at once; run again, it says it is up to
date. The workflow runs on its own on Mondays and Thursdays from now on.
**0094 and 0095** (2026-12-26). Tried first over Joel's library as a
newcomer would have it — the 194 artists without a card in the
reference, 145 at score 1: 182 cards from the hub's files with no API
call (0.1 s each), 143 with their discography too; about 40
discographies wanted the API (37 artists without a Spotify link in
MusicBrainz, 3 projects), 12 artists had no card (9 not found by name,
3 with another Spotify id). Joel: every library artist gets a card, the
gaps queued in the background (0094); widening the files is not needed
if a card's Spotify link can be contributed with its evidence and
reviewed by him (0095).
**0094 in the code** (2026-12-26). The coverage step covers the whole
library — no floor, no ceiling (`library::coverage`); a card is drafted
from the hub's files alone (`generate::files_only`: every call to the
API fails at once inside it), with its discography when they hold it
(`install::draft_for_coverage`, `adopt_covering`), the cards and their
vectors in one commit, the discographies in another; what is missing
goes to `backlog.toml` in the state directory (`core/src/backlog.rs`:
artists and discographies, a wait doubling from a minute to six hours,
an artist MusicBrainz does not know kept *to identify by hand*). The
session empties it on the second's tick (`Session::backfill`, one item
at a time, never while a generation or a harvest of the listener's waits
on MusicBrainz; a card found is born `After::Behind`, without a word,
never over a card of the same slug). The app's and the terminal's
step 8 say it. Tried on a scratch profile, the reference cloned and
Joel's library: **175 cards in 8.5 s, vectors included, no call to the
API**, 141 discographies from the files; 51 items queued (17 artists,
34 discographies). The backlog emptied through the API that evening:
19 found, **23 turned away "busy"** — calls of 30 to 60 s —, 9 to
identify by hand (the API did find two artists the files had not:
Adriana Paz, Chasing Mirrors). Joel: MusicBrainz's API limits make it
unusable. Still to do for 0094: listing the artists to identify by hand
in the interfaces.
**0096 in the code** (2026-12-26, Joel: "on retire l'API"). The
application calls MusicBrainz's API nowhere any more: `generate`'s
`musicbrainz()`, its pause and its retries are gone; the card, the
identification, the Spotify id and the harvest read the hub's files
only, whose client now tells "not there" (`Ok(None)`) from "not
answering" (`Err`: turned off, unreachable) and reads `latest.json`
again every hour, so that a session open for days follows the builds;
the free search reads the names index, then the files' `name/` over the
query's runs of words (six words at most, the longest runs first);
albums through the names index only. The API's browse in `releases`
went with its four tests — the harvest's rule now lives in the build
alone, with a test of its own (`Group::harvested`). The backlog asks
the files again: an unreachable file with a doubling wait, an artist
they do not know every six hours, listed to identify by hand.
The build writes **every artist's discography**, in four passes over
the artists by their MBID's first character (`DISCOGRAPHY_PASSES`):
1,011,647 discographies, 1.3 GB of `discography/` (1.65 GB in all),
**7.0 GB at its peak** — 7.8 before for a third of them —, 11 minutes
here. Tried again on the scratch profile with those files: **175 cards,
175 discographies, in 15.6 s**, nothing asked of MusicBrainz; 17
artists to identify by hand (two of which the API's looser search had
found: Adriana Paz, Chasing Mirrors). The workflow ran again on
2026-12-26 (run 51929256400, 63 minutes, 51 of them for the export's
tables): MusicBrainz had published a new export, so it made
**`mb-20261226`** beside `mb-20261216` — 1,015,962 discographies, 200,705
files, 1.73 GB; `discography.tar` 1353 MB, under GitHub's 2 GB per asset;
the four track passes 6 minutes on the runner, the whole build 7.5. Its
change list counts 730,798 keys (26 MB), once: every discography the
previous build lacked. v0.3.0 stays the latest release. The dev hub took
it in 2 min 17 s, the two builds 3.6 GB on disk.

**The artists to identify by hand, in the interfaces (0097, 2026-12-26).**
The trial profile's 17 artists were checked one by one against the dump:
- collaborations (*Nikl Petr & Lakome Barky*, *The Ex + Tom Cora*);
- artists MusicBrainz lacks (*Djmarkie*, *Typhillosion*…);
- a leading article (*Les Frères Misère*);
- Spotify duplicates (*Lo’Jo*);
- and three MusicBrainz has but the files leave out, being credited on
  no record the harvest keeps (*Adriana Paz*, *Mazouni*, *Chasing
  Mirrors*).

Done:
- the list under the setup page's coverage, with Spotify, MusicBrainz's
  search, *identify* (paste the MusicBrainz page) and *set aside*;
- the terminal lists the names with `:generate`;
- the names index holds names without their leading article, from the
  hub's next build.

Tried on the scratch profile: *Frères Misère* with its MBID pasted gives
its card and discography. *Adriana Paz* answers "not in the files yet".
That stays true until the build keeps such artists: **a question for
Joel**. MusicBrainz has 479,579 artists linked to Spotify, the files hold
334,229. Keeping every artist credited on any release group would add
about 135,000 artists (1.15 M against 1.01 M); keeping those linked to
Spotify would add the 145,789 credited on none.
Joel chose both (**0098**). The build now keeps every artist credited on
any release group, and every artist linked to Spotify (the links read
once, before the artists). The discographies are unchanged. The workflow
was run again with force to rebuild `mb-20261226`.
That run (51987352833) built the files — 1,302,293 artists, 1,959,194
name keys, 494,017 Spotify ids, the same 1,015,962 discographies, 1.8 GB,
1,636,218 keys changed — but its release step was refused (HTTP 403,
"Resource not accessible by integration") after deleting the old
release: the run had started from an older commit whose workflow
differed from `main`'s, and the run's token may then not create the tag.
The release now tags the default branch's head; run 52002790563 published
`mb-20261226` again (artist 186 MB, name 202, spotify 23, discography
1353). The workflow now runs once a week, on Mondays (Joel).

**The hub in production** (2026-12-26): deployed from
`forkstify-private`'s `hub/bin/deploy` — the production image leaves
out `public/mb`, which each hub fetches itself —, the scheduler fetching
`app:mb:fetch`; the files are live at `https://hub.forkstify.app/mb/`,
the 0098 build fetched by hand (20 minutes) and checked against the
release's SHA256SUMS. Adriana Paz, Mazouni and Chasing Mirrors, missing
before, are found. The profile map zooms again (its buttons, a pinch,
ctrl + wheel).

## Melancholic French rap in the reference (2026-12-23)

Joel, sketching a patch "Spleen" (set aside for now: 16 artists in three
poles — nocturnal, introspective, melodic street — drafted in the
conversation, not written), asked for the cards the reference lacked.
Josman, Laylow, Damso, SCH and Népal were there; **11 made**: PNL, Ninho,
Werenoi, Dinos, Djadja & Dinaz, Jok'Air, Zamdane, ISHA, Tiakola, Luv
Resval, So La Lune — MBIDs from the names index (Luv Resval and So La
Lune, outside its top 50,000, from the dump's light extract), raw cards
by `generate::draft` with the Spotify id and the discographies by
`releases::harvest`, through a throwaway example not kept.
[aropixel/forkstify-catalog#24](https://github.com/aropixel/forkstify-catalog/pull/24)
(pure additions, validate clean), then `forkstify qualify --on
rap-melancholic-raw`: [#25](https://github.com/aropixel/forkstify-catalog/pull/25),
11 qualified, 16 links to artists without a card (SDM, Niska, Gazo, Leto,
Freeze Corleone, Kekra…) — the next widening's candidates. Then those
14 too (Joel): raw cards in [#26](https://github.com/aropixel/forkstify-catalog/pull/26)
(Leto the PSO Thug one; Joke is Ateyaba now, Jok'Air's link relinked),
qualified in [#27](https://github.com/aropixel/forkstify-catalog/pull/27) —
which names some thirty more without a card, left for later. Waiting on
Joel: review and merge #24, #25, #26, #27 in that order.

## A Latin name for a name in another script (2026-12-23)

Joel: *ሙላቱ አስታጥቄ* should read in Latin script, as the search already
finds Molchat Doma. [0090](decisions/0090-a-latin-name-for-a-name-in-another-script.md)
(Joel chose the card's field over the index's aliases, and everywhere):
`latin` in the card, `Card::read` lays it over `name` and keeps
`original` — the loader, a card adopted or edited by hand —, so every
interface shows it; the app's card shows the original under the name,
`search_names` finds it; `generate` asks MusicBrainz for the aliases and
writes the primary English, else French, one; `validate` files the card
by it. The reference's four cards (Molchat Doma, Mulatu Astatke, Mahmoud
Ahmed, Bulat Okudzhava) in [#28](https://github.com/aropixel/forkstify-catalog/pull/28).
223 core tests, svelte-check clean (in the app's container:
`app/ui/node_modules/.vite-temp` is root's, from a container run). Left:
the hub's pages still read `name`; not tried in the app by hand.

## The map and "my catalog", faster on 1,764 cards (2026-12-23)

Joel found both slower since the reference widened (432 → 1,764 cards).
Measured on his catalog: the map's force layout (`app/ui/src/lib/layout.ts`)
ran 300 rounds over every pair of artists on every load — 2.3 s in node —,
because the artists without a tie are never pinned, so some always move,
and the pinned ones still pushed each other for nothing. Now a grid of the
push's reach (4 × `SPAN`, the cutoff it already had) and only the pairs
with one that moves: **0.13 s** on a reload. A first placing with nothing
saved stays about 2.7 s (the map is dense: most pairs are within reach).
The core's `my_catalog` — asked twice by the home, once by "my catalog",
the connections and the profile page — looked each cover up for the row
and again for every tie, normalizing the artist's whole tail for each top
(~2.5 M normalizations): now the tail's titles are normalized once per
artist and each cover found once per list (not timed in Rust). "My
catalog"'s rows take `content-visibility: auto` (WebKitGTK 2.54 has it).
Checked: the core's tests, svelte-check. **Not felt live yet**: Joel's to
try in the app.

## The Omarchy plugin installs the app (2026-12-22)

Joel wanted the showcase's Omarchy command to install the app, not the
terminal. [0084](decisions/0084-the-omarchy-plugin-installs-the-app.md):
`release.yml` gains an `app` job (app/Dockerfile's packages, app/build's
steps) publishing `forkstify-app-<v>-x86_64-linux.tar.gz`, the
`SHA256SUMS` computed over every archive in the publishing job;
`bin/release` sets `app/Cargo.toml` too, and `tauri.conf.json` no
longer carries a version. `omarchy/install.sh` installs the app by
default (released, else `app/build`), its launcher entry and icon, says
when WebKitGTK is missing (exit 3); `--tui` for the terminal. The bar
launches the app and focuses either window. The showcase's Omarchy card
follows. **Released as 0.3.0** the same day: both jobs passed, the
release carries both archives and their `SHA256SUMS`; `install.sh`
checked against it in a throwaway home (the app's glibc floor is 2.39,
the CI's base being Debian 13 — the "Debian 12" said of the terminal
is to check). The showcase redeployed, its download page offering the
app. The terminal's Arch package refreshed to 0.3.0-1 and built (served
from the repository; not pushed to the AUR).

## The phone's reach, watched (2026-12-22)

Joel, connecting the sound again from his phone, did not see forkstify:
the kernel log showed ufw dropping the phone's connections to port
57500 — found over mDNS, then turned away; the rule of 2026-11-29 was
gone (now in chorizo's `INSTALL.md`). [0083](decisions/0083-the-phone-reach-watched.md):
`core/src/reach.rs` watches beside librespot — a passive socket on the
mDNS group for the queries asking for Spotify devices, and this
process's connections to the port in `/proc/net/tcp*` — and tells
`Seen`, `Blocked` (with the firewall found and its command) or
`Reached`, through `sound::discover_watched`. The app's sound step
follows it (a red box with the command and a copy button, the browser
beside it; French included), and so do the terminal's setup step and
not-connected home. Found while checking it live: this computer's own
queries come back from every Docker bridge and from Tailscale, so any
address the machine can bind to is left out.

Checked: the build, svelte-check, the tests (8 new). **Not walked live
with the phone**: Joel's to try — the app on the sound step with the
port still closed should say "can't reach it" within six seconds of the
device list opening, then connect once the rule is in.


## The showcase online, the hub on MariaDB (2026-12-21)

The showcase is in production on `forkstify.app` (S5 done): the domain,
its DNS and certificate, a first `bin/deploy`. Left from S5:
`SHOWCASE_URL` on the hub's production, which comes with it.

The hub goes on the same server. [0081](decisions/0081-the-hub-runs-on-mariadb.md):
MariaDB 10.11, the server's own, in development too — the
docker-starter's `mariadb:10.11` on a new volume `mariadb-data` (the
MySQL volume `forkstify_mysql-data` and its orphan container are left
for Joel to remove); the nine migrations pass, the schema validates,
the 89 tests pass. Our deployment is a copy: the release built in the
containers, sent by `rsync` over SSH, migrated and warmed over SSH, the
scheduled commands in the server's cron — no Ansible; the tasks in
Joel's private repository, `forkstify-private` (made a git repository
and a private GitHub one the same day): `hub/bin/deploy [--dry-run]`
builds with the Dockerfile's `app-build` stage, checked to clear its
cache and make its keys in prod. Found on the way: the production
build carried the local OAuth key pair (`config/jwt/*.pem` now in the
`.dockerignore`); `DEFAULT_URI` added to the README's settings. The
hub is **online** on `hub.forkstify.app` (deployed at `3931012`): the
nine migrations run, the key pair and the app's OAuth client made, the
pages answer, the API answers 401 without a token, `.env.local` and the
keys out of reach. Every path that is not a file goes to Symfony
through Apache's `FallbackResource`, set in the panel (the private
README). The four scheduled tasks became Symfony's scheduler
([0082](decisions/0082-the-hub-schedules-its-own-commands.md)): each
command carries its `#[AsPeriodicTask]`, one worker started every
minute by one cron entry, stateful and locked; a test checks the
schedule. On the way, Symfony 8.2.0 → 8.2.2: `composer audit` found 68
advisories (one critical, in `psr-http-message-bridge`), none left; 90
tests pass. Deployed at `1e494df`, the cron entry set in the panel:
the first `app:reference:pull` ran at 21:05 UTC and wrote the
reference's commit. Waiting on Joel: a first account end to end (the sign-up's email through Mailjet, the app's sign-in, a
sync).

## The MusicBrainz dump (note, 2026-12-21)

Joel asked whether MusicBrainz's database dump could cut the API calls.
Decided: it serves the reference, on the maintainer's side only — a
harvest that reads the dump's CC0 core and writes every discography in
one pass, the projects and Spotify links with them, the new releases as
the difference between two dumps; the long tail stays on the API.
Found on the way: the cards' tags are MusicBrainz's genre associations,
which are CC BY-NC-SA, not CC0 — at odds with 0031. Both in
[`docs/design/musicbrainz-dump.md`](design/musicbrainz-dump.md); no new
service for the genres (Wikidata set aside) and the catalog stays CC0:
the tags become the catalog's own words, an agent proposing the missing
ones on the reference by pull request. Settled by 0080.
Measured on the dump (8 minutes a pass): the canon by labels and
reissues, the reference's 428 linked artists without a card; three
sources to widen the reference — the graph's gaps, the hub's demand,
the canon in waves. To settle: the first wave's size.
Then Joel's idea, a direction: a light MusicBrainz on the hub.
Measured: 1.06 million artists, 3.77 million records, 24.8 million
tracks — about 1.5 GB gzipped, 110 MB without the tracks. Proposed:
static files by key (`artist/`, `discography/`, `spotify/`), served as
they are by the hub's web server, no code and no account, the app
falling back to the API; the search in the app, on a names index downloaded once
and kept up to date by the change lists; each build publishing the list of what changed, which is also
the new-release watch (measured over one day: 2,017 keys changed, a
46 KB gzipped list). Rebuilt by a scheduled GitHub Actions workflow (30 to 90 minutes
estimated, the diff against the previous build's manifest, no old dump)
reading the dump as a stream, published as release assets, fetched and
switched by the hub's scheduler — nothing on the maintainer's machine.
**Narrowed on 2026-12-22** (Joel), pragmatically: the reference is
widened from the dump by hand — the agent draws reduced lists, Joel
picks, the discographies come from the same pass — and stays contained;
the search stays in memory, no database in the app; a name → MBID index
wider than the reference (the artists with a Spotify link, about 15 MB
estimated), a release asset of the catalog repository, so that only the
artist and its discography are read from the API; a discography read
from the API is pooled automatically (0041, 0044), the reference's
`discography/` wider than its `cards/`, refreshed for free by each pass
over the dump. Set aside: the light MusicBrainz on the hub, an SQLite
base in the app, MusicBrainz's replication packets. Next: the first
lists for Joel to pick from.
Then decided, the same day, **the reference's process**
([0085](decisions/0085-the-reference-process.md)): Deezer's terms forbid
a database of its metadata, so Deezer is no longer read; every new datum
comes from MusicBrainz's CC0 data and goes into the reference raw (a
standing pull request from the listener's GitHub fork, or the hub's),
pure additions merged automatically; an agent qualifies the cards —
genres, links, tops — by reviewed pull requests, the current reference
first; the app carries a name → MBID index. Next: take Deezer out of
`generate.rs`, the fork's standing pull request and its setting, the
reference's auto-merge workflow, the qualifying agent (its cost on a
real batch), the index measured and built, the first lists.
The qualifying agent tried the same day on ten cards, four ways
(throwaway script, nothing committed): Opus 5.5 in batches of 5, links
named freely rather than picked from the catalog (a list biases them
towards the maintainer's taste), every answer checked by code — $0.054 a
card at list price, about $28 for the first pass; genres and tops far
better than MusicBrainz's and Deezer's; Sonnet set aside (invented
tops). Two thirds of the links go to artists without a card: the
widening list. `forkstify qualify` decided
([0086](decisions/0086-forkstify-qualify.md)).
**Deezer out of the core** (0085, same day): `generate.rs` reads
MusicBrainz only — identity, dates, origin, country, relations
(`inc=artist-rels+url-rels`, no more `genres`); a card is born raw, its
tags country and decade, no top, its links MusicBrainz's relations to
existing cards; the name search compares the hits' aliases and sort
names too (Deezer's respelling gone — a slug spelled back out without
its apostrophe may miss until the name → MBID index). The engine
proposes no artist without tops, so a raw card plays **Spotify's top
tracks**, read through the session (`Reader::top_titles`), kept in
`spotify-tops.json` in the shared cache (`spotify_tops.rs`, 30 days),
laid under the card as its defaults with my tops over them: read before
a fresh card is adopted, then by the warm-up for any raw card. Words on
screen and docs say MusicBrainz only. 203 core tests, the pipeline tried
against MusicBrainz (Jacques Brel, born `tags = ["be"]`); Spotify's tops
not yet tried live — to try: `:generate` an artist, then a journey.
**`forkstify qualify` coded** (0086, same day): `core/src/qualify.rs`,
`forkstify qualify [catalog] [--all] [--artist <slug>]… [--limit <n>]
[--dry-run]`. Reads the cards from the reference's branch, picks the raw
ones (no genre, no top, or only MusicBrainz's relations) — or every one
with `--all`, the next ones each pass (`qualified.json` in the state
directory) —, 25 a pass, 5 a call to `claude -p` (Opus) through
`suggest::ask_claude`, the generic call `:suggest` now shares;
MusicBrainz's genre list cached a month (`musicbrainz-genres.txt`).
The check drops a genre outside the vocabulary, a top outside the
titles, a malformed link or a MusicBrainz relation repeated; a link's
artist resolved to a card by name, else written under its future slug.
The card rewritten: the agent's genres before its country and decade,
its tops (the card's kept when it gave none), its links in place of the
services' — MusicBrainz's relations and the links a person wrote, with a
note, kept. Committed in memory on `qualify/<stamp>` with the vectors
(`embed::index_with`), never touching the working tree; pushed and
proposed through `fork::send_branch` (gh, or the browser). The report
and the widening list in the state directory, the report the pull
request's body. 211 core tests; a dry run on five real cards (Bélanger,
DG 307, Rebotini, Peter Kernel, Diabaté) as in the trials, relations
apart. The first real pass the same evening: 25 cards (0800 to Arlt),
[aropixel/forkstify-catalog#10](https://github.com/aropixel/forkstify-catalog/pull/10),
waiting for Joel's review. 0800 unknown to the agent (its Deezer links
gone, nothing in their place); Amixem and Arlt thin. The report now
names the services' links removed without a replacement.
#10 merged the same evening. Then a card the agent does not know is left
as it was and flagged (Joel), and `--passes <n>` runs several passes on
one branch — one pull request, one comment a pass, since separate pull
requests would clash in `vectors.jsonl`. Five passes of 25 (Arnaud Rebotini
to Françoise Hardy):
[aropixel/forkstify-catalog#11](https://github.com/aropixel/forkstify-catalog/pull/11),
123 qualified, 2 left as they were (Binary Audio Misfits, Boo).
Those two and 0800 qualified by hand,
[#12](https://github.com/aropixel/forkstify-catalog/pull/12) (0800's
Spotify artist looks like another act); the six cards #11 left without
links linked by hand on #11's branch. Fixed on the way: a card's vector
text carries the links pointing to it, so qualify now refreshes every
stale vector in memory (`embed::refreshed`, shared with `forkstify
vectors`), and keeps the earlier batches' cards when weaving the next.
#11 and #12 merged; the second lot of five passes (François Breut to
Ludwig von 88):
[#13](https://github.com/aropixel/forkstify-catalog/pull/13), 123
qualified, 2 left as they were (Greedy Guts, Jabberwocky), 3 without
links (Guilhem Valaye, Juste Robert, Khoiba).
The night of 2026-12-22 to 23, by agents: the whole MusicBrainz core dump
(export 20261216, MD5 checked) extracted in `~/.cache/forkstify/mbdump/`
(25 GB, the archive kept). #13 finished — the five cards fixed by hand
(Jabberwocky now the Poitiers trio, MBID `689c92ea…`), discographies
for Jabberwocky, Greedy Guts and Khoiba read from the dump (a throwaway
script following `releases.rs`, identical on five existing files), links
to a card's artist under another name relinked (Lauryn Hill → Ms. Lauryn
Hill, Magnetix → The Magnetix, Tyrannosaurus Rex → T. Rex…), vectors
regenerated. `qualify` resolves a link's artist through the dump's
`artist` and `artist_alias` when present (an alias leads to a card only
when no other artist bears that name — rejects X, Nearly God, Damon
Albarn), the API as fallback, and `--on <branch>` builds on an open pull
request. The remaining 241 cards in ten passes on #13's branch:
[#14](https://github.com/aropixel/forkstify-catalog/pull/14), 235
qualified, 6 unknown (5 fixed by hand: Molodoï, Marietta, Mastu, Saults,
Txmy; Suikon Blaz AD left). The reference is now qualified whole once #13
and #14 are merged. The name → MBID index measured (design note,
recommendation: top 50,000 plus the reference's cards, gzip, about
9.4 MB with albums without MBIDs), and the widening list built in the
state directory (`widening-2026-12-23.md` and `.tsv`: 654 artists
resolved to an MBID with a fame rank, 28 ambiguous names, 4 mislinks).
The morning after, #13 conflicted in `vectors/vectors.jsonl` with the
index the reference's `index` workflow regenerates on main after each
merge — and its CI refuses a proposal carrying the index (#10 and #11
had failed that check unnoticed). Both branches merged with main and
the index set back to main's; `qualify` no longer commits the vectors,
its pull requests carry cards (and discographies) only — 0086 §4's
"the vectors regenerated" is the reference's workflow, after the merge.
#13 and #14 merged on 2026-12-23, the index regenerated by the workflow
after each: every card of the reference has been through `qualify` once.
Next: the widening (Joel's picks from `widening-2026-12-23.md`), and the
name → MBID index to settle (the design note's recommendation).
**The horizon decided** (0087, same day): *to discover* is a card within
two links of an added artist; beyond, never proposed, still found and
added — measured on Joel's fork with the reference widened in simulation
by 5,000 famous artists: 5,434 cards to discover under 0053, 896 within
the horizon. Before the widening: the horizon in the core (doors, heads,
leaps, `fw`, the catalog list), and *add* in the app's search results —
the "add an artist" button only leads to a search that starts journeys
(Joel).
**The horizon coded** (same day): `core/src/horizon.rs` — every card
within two links of an added artist or the journey's start, both ways,
never through an excluded one, over the catalog as woven; held in
`Catalog::horizon`, computed by the session at its start, around every
command and job, and when a journey starts (one pass over the links).
The engine halves an artist to discover two links away and leaves out
the cards beyond from the heads, the leaps, the next hops, `fw`'s far
ones and a patch's outside artists — a pool left empty is kept whole, so
a walk never stalls; a patch's own artists keep 0054's weight alone
(aimed). The home's *to discover* and *far from your habits* doors draw
within it; `CatalogRow.beyond` keeps those cards out of the catalog
list's and the map's *to discover*, and the profile's count. 217 core
tests. Then *add* in the app's search: a `+` beside an artist not added
(the `Add` gesture), and beside one without a card (`MakeCard`, a card
made here being added); `Artist.added` in the collection.

**The widening by fame, lot 1** (same day): a list of 2,600 in the state
directory (`widening-lot1-2026-12-23.tsv`) — the 2,000 most known artists
the reference lacked (fame score from the dump, composers born before
1880 out), the artists its cards name, then 600 French-speaking ones
ranked with their compilations counted (the fame score misses chanson).
Joel struck what no one around him would play; the artists one link from
one he added were kept, the horizon only seeing cards that exist. 1,251
kept: raw cards and 1,250 discographies made from the dump, pure
additions, aropixel/forkstify-catalog#15, merged. Qualified in five lots
stacked with `--on` (#16 merged, #18–#21): 1,247 cards, 3 unknown to the
agent (Juche; Philippe Joumard and Thomas Naszalyi, mass-released
singles that look like padding — to strike from the reference). The
second lot's run was stopped by Claude Code for lack of memory after 164
cards: they were already in `qualified.json`, so the run went on from
its local branch (`--on`) rather than afresh, which would have skipped
them. The reference's CI diffed `base..head`, so the index regenerated
on main after a merge failed every older pull request (#10, #11, #13,
#16): `base...head` since #17. Struck after: Marc Dex, Paul Severs;
five Spotify ids and MBIDs set right (Lennon and McCartney shared one,
#22); Robert Wyatt made by hand (#23). The reference: 1,763 cards.

**The horizon re-measured** (0087 §7, same day, on the reference with
Joel's layer): 438 added (329 by him, the rest the library seed — 50 of
the new cards matched it, Gwen Stefani, Post Malone, Imagine Dragons…),
1,322 not added, **1,236 within two links** (1,055 within one), 86
beyond — metal, pop divas, part of the jazz. The qualified cards carry
5.5 links each, mostly towards known artists, so with a broad base the
horizon no longer narrows much: Taylor Swift ← Katy Perry ← Gwen Stefani.
Links of strength 5 only: 243 within two. Waiting on Joel: clean the
seed's matches, or weigh by the links' strength (a new decision).
Joel: to be watched in use, nothing changed for now.

**The names index** (0088, same day): `core/src/names.rs`. `forkstify
index [catalog]` reads the dump (32 s, 460 MB at most) and writes
`names.tsv.gz` — 50,153 artists (153 cards beyond the top 50,000),
476,283 albums and EPs, 9.3 MB —, uploaded to the release `names` of
aropixel/forkstify-catalog (`gh release upload names names.tsv.gz
--clobber`). The app loads it at start on a thread of its own, looks at
the release through GitHub's API once a week and downloads it when its
`updated_at` changed (`names.json` beside it in the shared cache). The
search's list adds up to six indexed artists without a card under the
cards, with their disambiguation, country and year; `+` makes the card
from the MBID (`MakeCard.mbid`). The free search asks the index for its
artists, its albums and their Spotify ids before MusicBrainz, which
stays the way out. Tested: 222 core tests, and the download for real
(`names::tests::the_release_comes_down`, ignored by default). Not tried
in the app by hand yet. Noticed: the ignored network test
`a_namesake_with_another_spotify_id_is_passed_over` fails on
MusicBrainz's answer today — to look at.

**After Joel's first try of the index** (same day): "molchat doma"
found nothing — the card is named Молчат Дома, and the index skipped
the artists with a card; the index's alias now brings that card into
the list. The artist card's top tracks in a window of four rows, as
Joel's mockup has it (`Sg-Artist`): position, arrows, a fade.

**An added artist taken out** (0089, same day): on Joel's ask, an
added artist's card shows a ticked *added* button; unticking it sends
`ArtistGesture::Withdraw`, which writes `withdrawn = true` in
`learned/` — over the library too — and the card offers *add to my
forkstify* again. Any adding gesture clears it, a like included. Tested
in `learned` (222 core tests); not tried in the app by hand yet.

## Git users' profiles (H6, 2026-12-21)

A light account (0076, 1): an account created on the hub as any other,
with the address of a public repository pasted in "my profile" — "my
catalog on git" (GitHub, GitLab or Codeberg; `https://…`, `.git` or
`git@…:` all read). The hub downloads the forge's archive of the
default branch, keeps `cards/`, `learned/artists/` and
`learned/patches/` in `var/forks/<env>/<account>.json`, leaves out the
cards the reference has word for word, and composes the profile from
them as for an account that syncs (`App\Catalog\Fork`, behind
`AccountCatalog`) — the map, the catalog, the links and picking alike.
Read at once when pasted, then every day by `app:forks:read` (a cron to
add on the server); a failed read says why on "my profile" and keeps
the last one; a repository that moved keeps the account alive (0043).
The profile links the repository when its map is shown. Tried on
Joel's public fork: read in 1.3 s, 325 artists, 727 links, 141 his —
the same as the local clone in H3.

## Hosted patches (H5, 2026-12-21)

Picking from a catalog, after the mockup "Website · pick from a catalog,
make a patch": `/@handle/pick` (an account needed, a public profile
whose catalog is shown), three columns — the artists a to z with a
letter rail and the filters all / tied by / not in my catalog / ticked,
the links of the one looked at with "take all", the patch so far (name,
kind from 0069's closed list, a few words) —; a ticked link brings its
other artist, the links between two ticked artists are ticked until
unticked. A second Svelte component (`assets/pick`), built with the map.
The patch (`App\Patch\PatchMaker`, entity `HostedPatch`) is 0069's
file: the artists by MBID, the links ticked between them as the profile
shows them (the owner's words only when shown, never `audience`, `how`
only for a type), the cards the reference lacks as `[cards.<slug>]`
(0069 §7, 0075 §3). It lives in the picker's account at
`/@picker/patches/<slug>.toml`, "look inside" at `/@picker/patches/<slug>`.
Private until published — then the address answers anyone and the patch
shows on the profile, "patches published", and in the counts —, its
private address carrying a key so it can be opened in the app before.
Publish, unpublish, delete from its page; "my patches" on my profile.
The core reads the file (a test in patch.rs over the hub's fixture,
`hub/application/tests/fixtures/hosted-patch.toml`), **but does not yet
take the cards a patch carries**: applying a hosted patch whose artists
lack cards here is still refused (0070) — the app's next step. Seen in
Chrome on two demo accounts. 85 hub tests pass. Waits: a new version of
a hosted patch (editing it).

## The public profile (H4, 2026-12-21)

`/@handle`, after the mockup "Website · a public profile, the map
first", English and French: the head (name, address, here since, the
few words, the counts), the map, then tastes (tags by number of
artists, countries and decades left out), links tied by me (three,
then `/@handle/links`), albums I liked, what I played lately, and
`/@handle/catalog`, the list — each part behind its switch (0074);
"plays are not shown" when they are off. Off, the familiarity leaves
the map's sizes and the list's order; my links off, the map draws them
as the others, without their words. A private page answers 404 "this
page is private", noindex, without the account's name; its owner sees
it as visitors would, under a word saying so. A handle left, or in
capitals, redirects (301) for its year; an unknown one is a 404.
The map: a Svelte component built by Vite (`hub/application/assets/map`,
the app's versions pinned), drawing as the app's map does — the dotted
ground, discs by familiarity, blue lines and the owner's yellow, thicker
the closer — with the app's `layout.ts`, copied and checked by
`bin/signal`; drag, ctrl + wheel or buttons to zoom, search, "all links
| only theirs", a panel with the artist's ties, a pick framed with its
ties, at most ten names far away and none covering another. Seen in
Chrome on a demo account made from Joel's catalog (325 artists, 723
links). The build is not committed: the production image runs `npm ci
&& npm run build`. 81 hub tests pass. Waiting for H5: the patches
published and "pick from the catalog".

## The hub reads a catalog (H3, 2026-12-20)

`app:reference:pull` now downloads the reference once and, beside the
discographies, keeps its `catalog.toml`, cards and official patches in
`var/reference/catalog.json` (`App\Catalog\ReferenceCards`), at the
commit it follows. `App\Catalog\AccountCatalog` composes an account's
catalog as the core does: its `cards/` over the reference's, the cards'
links with the grid's strengths, its applied patches in their order, its
own links last (connections of before included), the artists added and
not excluded, one link per pair between them. Familiarity in PHP
(`App\Catalog\Familiarity`), tested with the core on the same cases
(`hub/application/tests/fixtures/familiarity.json`, read by learned.rs
too). Two limits, written in the code: the Spotify library stays on the
computer (0030), so an artist known only from it is not on the hub, and
the tuning is the default one. "My profile" shows the counts: artists,
links, tied by me. Tried on Joel's catalog: 517 cards, 410 learned
files, 325 artists, 727 links, 141 of his, composed in 69 ms. 75 hub
tests and the core's pass.

## My profile on the hub (H2, 2026-12-20)

`/account` becomes "my profile", after the mockup "Website · my profile,
what visitors see", English and French. Its head: public or private,
the name, the address `/@handle`, here since, the few words, "copy the
address". "What visitors see": the page's switch and one per part
(0074), saved as they move (a button without script). "About me": the
name, the handle, the few words (140 characters). A handle left stays
the account's for a year — nobody else takes it, the account may take it
back — in `former_handle`, for H4 to redirect its address (0079 §4).
"My data": the last computer that synced and when, export, change my
password (a new page, the current one asked), delete. The header shows
the name and its initial. 69 tests pass. The mockup's counts (artists,
links, patches) wait for H3; "see it as a visitor" for H4.

## The hub's accounts (H1, 2026-12-20)

Sign up, sign in and the forgotten password redone after the mockup
"Website · create an account, sign in", in English and French. Sign up
asks a name shown and an address, `/@handle` — proposed from the name as
it is typed (and by the server when nothing is typed), 3 to 30 small
letters, digits and single hyphens, unique, a list of words kept back
(`App\Account\Handle`) —, an email, a password of 12 characters (was
10) and "make my profile public", off by default; the CC0 checkbox gives
way to the line under the button (0076 §2). The sign-in page says
"email or password not recognised" under the fields; a forgotten
password's link works 30 minutes (was an hour). `Account` gains
`handle`, `name`, `about`, `public` and `parts`, the switch of each part
of the profile (0074: my links, familiarity and recent plays off); the
migration gives the accounts already there their address's first part
as name and a handle made from it. 62 tests pass. Left for H2: the
account page itself (still English), editing the name, the handle (and
the old one redirected), the few words and the switches. A sign-in link
by email, later.

## The hub's frame, in Signal (H0, 2026-12-20)

The hub's pages wear Signal: `bin/signal` copies the app's tokens,
pieces and fonts into `hub/application/public/signal/` (one source,
0079 §6; `bin/test` and `castor test` fail on a drift), `public/hub.css`
draws the frame after the mockup "Website · create an account, sign in":
the logo, the showcase's three pages when `SHOWCASE_URL` is set (`#what-it-does`,
`#how-it-starts`, `download/`, under `/fr/` in French — the showcase's
routes to honour in S1), FR | EN, sign in and create an account or my
account; the footer with privacy, terms, source code (`SOURCE_URL`) and
contact. English and French through Symfony's translator
(`symfony/translation` added, `translations/messages.fr.yaml` keyed by
the English sentence): the `lang` cookie, set by `/language/{code}`,
else the browser's language. A neutral home (which hub, who runs it, the
way in) and a terms page with the CC0 line (0076 §2). The existing pages
(sign in, sign up, account, privacy) sit in the new frame, still in
English and unchanged — H1 and H2 redo them. 56 tests pass (5 new). Not
yet seen in a browser: it needs `hub.forkstify.local
mail.hub.forkstify.local` in `/etc/hosts`, new certificates, `castor up`.
Composer reports 64 security advisories over 16 packages, to look at.

## The hub's pages and the showcase: the plan (2026-12-20)

The plan is in [the hub's note](design/service.md#the-plan-for-the-hubs-pages-and-the-showcase-2026-12-20)
(H0–H6 for the hub, S1–S5 for the showcase), its means in
[0079](decisions/0079-building-the-hub-pages-and-the-showcase.md). H0–H6
done (2026-12-21). The showcase's private repository is
`forkstify-website` (created 2026-12-21, cloned beside this one); S1,
its skeleton, is done — Astro 7 static, `/` and `/fr/` (the first visit
following the browser), the hub's header and footer, the Signal files
copied from the hub at build, the hub's and the site's addresses as
build settings. S2, the home, is done too: the hero's fork, the seven
sections, how it starts with the latest release (read from GitHub at
build: 0.2.0, Linux), the account; covers drawn as gradients, no
album art; French in the app's words (choix, patchs, decimal comma).
Seen in headless Chromium at desktop and phone widths. S3: the
download page (`/download/`, `/fr/download/`) — the release's Linux
x86_64 archive with its size and checksums, the Omarchy plugin, the
Arch package, from source, then three first steps; it says the
desktop app is in no release yet. *What it does* and *how it starts*
stay the home's sections. A words check stops the build when a
sentence lacks its French. S4: both languages read through
against the app — the engine defaults, the setup (all but the sound
skippable), the plugin, the Arch package —; the home's first step
says *download forkstify*, since the release carries the terminal
only. S5, first half: a 404 page that
also sends `/@name` to the hub, a sitemap with both languages,
robots.txt, and the README's *putting it online* (what the server
adds: the 404, the `/@name` redirect, HTTPS, `www.`). Then the
server's part: `.htaccess` (the 404, `/@name` redirected in 301,
checked in an Apache container) and `bin/deploy` (build, then rsync
over SSH to `DEPLOY_TARGET`, `.well-known` kept). Waiting: the domain,
its DNS and certificate, a first `bin/deploy`, and `SHOWCASE_URL` on
the hub's production.

## The service is called the hub (2026-12-20)

Joel did not like `service.` as the address:
[0078](decisions/0078-the-service-is-called-the-hub.md) names it **the
hub** (`hub.forkstify.app`), everywhere — `service/` is now `hub/`,
`core/src/service/` is `core/src/hub/`, `store = "hub"` and `hub =
"<address>"` in `[catalog]`, `forkstify hub …`, `CatalogChoice::Hub`,
`HUB_OPERATOR` / `HUB_CONTACT`, `hub.forkstify.local` in development,
"hub" on screen in both languages. The docker-starter's project name
stays `forkstify`, so the local database volume is kept; add
`hub.forkstify.local mail.hub.forkstify.local` to `/etc/hosts` and
regenerate the local certificates. Earlier entries below still say
"service": they are the log of their day.

## The website in Signal: decisions (2026-12-20)

Joel drew the website in Signal (Claude Design, artifact "forkstify —
listening screen", page "Website · Signal": home, sign in, a public
profile, the owner's page, picking into a patch). Today's site is the
service's bare account pages in the old look. Settled with him the same
day: [0074](decisions/0074-a-public-profile-each-part-switched-on.md)
(the profile and its switches, my links publishable),
[0075](decisions/0075-the-service-hosts-the-accounts-patches.md) (the
service hosts the accounts' patches),
[0076](decisions/0076-the-website-accounts-and-git-profiles.md) (git
users' profiles by a light account, the CC0 line, the address a
setting). Then [0077](decisions/0077-the-showcase-and-the-service-apart.md):
the showcase (home, descriptive pages) is a private static site on the
main domain, outside this repository; the service, open source, keeps
the account pages, profiles and patches on its subdomain. Nothing coded.
Proposed order here: the service's frame (Signal, FR/EN, header and
footer, terms, a neutral home); then the account pages and the owner's
page; then the reference's cards on the service
and the public profile with its map; then picking and the hosted
patches; the git users' profiles last. Wording to align on the home
mockup: "bifurcation" (the app says branche / choix), "patches"
(patchs), decimals with a point.

## My catalog, a to z (2026-12-20)

From Joel's mockup "catalog" (Claude Design, artifact "forkstify —
listening screen", page `Sg-Catalog`): sorted by artist, the list shows a
header per letter with its count, and a rail of letters (`#`, A…Z) sticks
to its right edge — the letter on screen lit in mint, the letters with no
artist greyed. A letter under another sort, or Z to A, switches back to a
to z. Names are grouped by their first letter folded (É under E, Ø under
O; a digit or a sign under `#`). When the newcomers float first (to
discover), there are no headers and a letter jumps to its first artist.
No rail under 13 artists. In `MyCatalog.svelte`; the app keeps sorting by
its column titles, not the mockup's chips. Checked by `svelte-check`, not
yet seen in the app.

## The French wording, rewritten (2026-12-20)

Joel found the app's French too literal. Every screen's French was
rewritten with him, page by page (home, listening, notices, patches, my
catalog and the card, setup, the map, albums and the frame, the engine),
in `app/ui/src/lib/i18n/fr/`. His calls: the app says **vous**; "liker"
and "branche" stay; *fork* (the moment of choosing) is "choix"; "tags"
everywhere; *similar* is "proche"; *doors* are "suggestions" on the home
and "points d'entrée" on a card; "patchs" as the plural; "parcours",
never "voyage"; "connexion à Spotify", not "session"; "force" for a
link's strength; decimals with a comma on the engine page. Standalone
labels take a capital, fragments set inside a line keep a small letter.
A few keys got a context where one English word says two things
(`excluded|card`, `stopped|cards`, `pick again|playlists`,
`the map|title`, `the home|engine`, `artists|unit`); the comfort words
duplicated in `setup.ts` were dropped, so the dial shows its nouns;
"played {n} year(s) ago" has a plural. Checked by `svelte-check`, not
yet walked through in the app.


## A new look: Signal (2026-12-19)

Joel redrew the app in Claude Design (artifact "forkstify — listening
screen", pages "New look" and "App · Signal"): three directions, then
**Signal** pushed into a component library and every screen of the app
redrawn in it. Its tokens, rules and what it replaces (the tokyo-night
palette and the Roboto / mono type of 2026-12-17) are in
[the design note](design/desktop-app-and-website.md#a-new-look-signal-2026-12-19).
Joel's calls the same day: the three fonts, no light version, the
tokens first. **Done**: `tokens.css` on Signal — Sora, Inter and
JetBrains Mono shipped (`app/ui/src/styles/fonts/`, variable 400–700,
Latin and Latin Extended, their OFL beside them), Roboto removed, the
ground with its two halos, the roles and their tints, the gradients,
the radii; the old names kept on Signal's values so every screen
already wears the colours, until it is redrawn. `npm run check` and
the page build pass. **Then the shared pieces** (`styles/pieces.css`,
classes `sg-*`): buttons, icon buttons, the play button, chips, keys,
fields, segments, toggle, tabs, pop-overs, dialog — worn by the top
bar, the search, the history, the one-line player (a floating glass
bar), the notices (now bottom centre), the shortcuts, the settings'
tabs, the gauge and the covers. The top bar checked in a headless
browser at 1440 px (one line, as the mockup) and 1100 px (wraps);
the rest not looked at in the app yet. **Then listening**
(`NowPlaying`, `Journey`, `Branches`), as the board: checked in a
headless browser with a mock state at 1440 and 1000 px, not yet in
the app with real music. **Then the home**: the resume band, the five
doors, the map's frame; covers not known as initials on a gradient
(`lib/placeholder.ts`). Checked the same way at 1440 and 1000 px.
**Then the map** (`Connections.svelte`, the home's map with it): the
glass filter bar, round artists ringed by their state, links by who
says so and thick by closeness, the glass panel beside. Checked the
same way at 1440 px, with and without an artist picked. **Then my catalog and
my albums**: the list in a glass panel with rounded rows, shared now
as `sg-list`/`sg-lr`; a play button on each row (a journey from the
artist is new on the catalog). Checked at 1440 and 1000 px. **Then the
album and artist cards**, with the artist's small map, the preview of
an artist not kept, release tiles and the three dialogs they open.
Checked at 1440 px: both cards, a link picked, the list view, the link
dialog. **Then the patches**: the list, a patch inside (the comparison as
chips, its map on the map's rules), making one. Checked at 1440 px.
**Then the settings**: profile, setup, the engine, and the assistant a
step reopens. Checked at 1440 px. Every screen of the boards is now in
Signal. On the artist card, a click on the map opens the link's dialog
with the block's actions. **Listening to a patch** (0073): the engine
frames a journey by a patch's artists (`propose_within`, `framed_next`,
artists from outside one step away, never two in a row, a chance by the
comfort — `patch_outside_*` in `[tuning]`), `Command::ListenToPatch` /
`LeaveFrame`, `State.journey.frame`, a patch not applied laid over in
memory for the journey (`Learned::weave_with`), resumed with its frame,
its artists warmed up first; in the app, "listen to it", the frame chip
and the "outside the patch" marks. Core tested; the app builds; not
heard yet. **The listening screen with nothing on air** (board
"Listening, nothing playing"): the ways in, the journey to pick up, the
last three starts (`starts.json`, `Home.recent`) and the ghosts of a
seed, a branch and a fork; checked in a headless browser, English and
French. The patch's play buttons did nothing because the `app/dev`
binary predated `ListenToPatch`: rebuilt, and a command a binary cannot
take now shows as a failure. **Scrolling was slow** (Joel, the home): measured in headless Chromium with 517 artists and 1800 links, the body's `background-attachment: fixed` repainted the whole window on every frame of a scroll (7.6 s of raster for 3 s of scrolling), and the header's backdrop blur dropped one frame in two. The halos moved to a fixed layer of their own, the blur went: 0.16 s of raster, no frame dropped. Idle, hover, zoom and a pick cost little. Not checked in the app's WebKitGTK yet. Still slow while something played (Joel): measured in WebKitGTK itself (its MiniBrowser on this machine), the core's state, sent every second, made the home rebuild the object it hands the map — the dial was read from the whole state — and the map restyled its 500 artists each time: a 60–80 ms frame every second. The dial now kept apart (`level`): 16 ms of script in 10 s instead of 270, no long frame left. **Next**: Joel's pass in the real app (`app/dev`), listening
to a patch first, then the fixes it brings; `:listen-patch` in the
terminal later.

## The app brings the shared catalog's changes in (2026-12-18)

The app had no `Cu`: a fork 22 commits behind the reference showed no
patch at all. Now the app fetches the reference once it is up
(`FetchReference`) and the profile view counts what it has not taken
in (`behind`, git store and a fork only), the last update's date and
the cards set aside; a blue dot on the gear while there are changes
(the sync's red one first); on the profile page, in the catalog
section, "bring them in" — `Command::Catalog(Update)`, the terminal's
`Cu` —; on the patches page, when the catalog holds none, the same
button. The update's word (`CatalogUpdated`) comes from the core in
English, untranslated. Not tried by hand yet.

## Making a patch, in the core and the app (2026-12-18)

0071 coded. **Core** (`core/src/patch.rs`): `draft` — the ticked
artists, the links between them as the engine walks them (cards,
applied patches, mine; one per pair, `audience` out), the cards' links
I no longer walk as `removed`, each with its source; a card only here
(`fork::reference_card` answers none) and a card without MBID flagged;
`text_of` writes 0069's text, `Command::MakePatch` writes it in
`patches/<slug>.toml` and commits it (git store), its version raised
only when the text changed (`PatchMade`, `PatchUnchanged`); the
patches page splits off `made` — a file of `patches/` the reference
lacks or holds otherwise —, each with `moved` (the links a new version
would change, `Question::PatchRemade`) and its raw GitHub address in
the fork; `Command::ProposePatch` → `fork::propose_patch`, one pull
request on a branch `patch-<slug>` with the file and the cards only
here. **App**: "make a patch" on my catalog (a box per artist, the
head's box ticks or unticks all shown, the ticks kept through filters
and search), the review and form screen (`PatchMaker.svelte`: artists
flagged, links grouped by source, untickable, name / kind / by /
description), "my patches" on the patches page (moved links, write
v*n*, change its artists, propose, copy the address); French. The
terminal lists them in `:patches`. Tests: 193 + 34.

With the service store the file goes in the catalog tree's `patches/`
too, not the profile's data folder — Joel's call, written as
[0072](decisions/0072-a-patch-made-here-in-the-catalog-tree-for-both-stores.md).
Not tried by
hand yet: making one in the app, a proposal end to end.

## Making a patch from my catalog, decided (2026-12-18)

Framed in `docs/design/desktop-app-and-website.md`, settled in
[0071](decisions/0071-making-a-patch-from-my-catalog.md): a *make a
patch* mode of "my catalog" (boxes, "tick all shown"); the links
between the ticked artists as I have them, each untickable, my removals
as `removed`; a card only here flagged, not embedded, and sent with the
patch when proposed; the file in the catalog's `patches/`, committed
(the profile's data folder with the service store); "my patches" on the
patches page, "write v2"; proposed from the app like 0056. **Next**: the
code — core first, then the app.

## The patches in the terminal (2026-12-18)

As `:` commands, no key (rare gestures): `:patches` lists the applied
ones in their order and the official ones; `:patch <name or address>`
looks inside — the same reading as the app's page, in lines, an address
fetched first and shown when it arrives; `:patch apply|remove|up|down|
follow|pin|update <name>` (an address for `apply`, once looked inside).
A name is a slug or the start of one. In `docs/keybindings.md`. Built,
**not yet tried in a session**.

## The app's patches screens (2026-12-18)

A **patches** entry in the header. Its page (`Patches.svelte`): the
official patches a to z, no ranking, as a list by default or a grid
(0068), searched, filtered by kind; each with its counts — artists,
links, how many are new to me —, its version, "applied · followed or
pinned", "v… is out". Above them, **applied, in order**, ↑↓ to move one
(a later one wins), a frozen one marked; below, **add a patch from its
address**. A patch looked inside (`PatchInside.svelte`, the mockup
"App-Patch-Inside"), its map in `PatchMap.svelte` — the artists as
discs with a cover of theirs (green to discover, blue already mine,
red dashed without a card), the links drawn by what they do, laid out
by a small deterministic force layout (checked on three of the
reference's patches); one picked lights its links, on the map and in
the list: what it would change — or changes,
compared with my catalog without it — in one sentence; apply (refused
from an address while an artist has no card, the names said), or
applied: follow or pin, move to the newer version, take it off; its
artists, new first, each picked to show only its links; its links by
what they do — added, proximity changed (the bars before and after),
removed, yours stays, already there, left aside. English and French.
The page checks clean and the app builds; **not yet seen running**.

## Patches in the core (2026-12-18)

[0070](decisions/0070-applied-patches-in-learned.md) settles where an
applied patch lives — `learned/patches/<slug>.toml`, the copy as applied
then `[applied]` (order, follow, source) — and the core does it,
`core/src/patch.rs`: read a patch (only its links that hold together),
apply (laid over the others), take off, reorder, follow or pin, move to
the latest version; the followed official patches take the reference's
newer version when the store opens and after `Cu`. The learned layer
weaves the applied patches between the cards and my links (mine always
wins); a patch's link carries its name, and the reason says "via the
patch …" (terminal and app, English and French). Looking inside
compares a patch with my catalog without it: each artist added, to
discover, excluded or with no card; each link added, a strength
changed, removed, the same, "yours stays", or aside. A patch from an
address is fetched (`LookAtPatch`), looked inside (`PatchAt`) and
applied only when every artist has a card here. The frontier: commands
`LookAtPatch`, `ApplyPatch`, `ApplyPatchAt`, `RemovePatch`,
`MovePatch`, `FollowPatch`, `UpdatePatch`; questions `Patches`,
`Patch`, `PatchAt`; five notices; the app relays `patch-fetched` and
`patches`. Sync: git settles a conflict on `learned/patches/` by the
higher version, and counts the patches in its commit; the service store
syncs `learned/patches/` (core and `SyncPath.php`) and its reference
archive brings `patches/`. Tests: 7 new (192 in the core), the app's
page checks clean.

**Waiting**: **The service's server must be
deployed** before a service profile applies a patch: until then it
refuses `learned/patches/` and the whole sync round fails. A followed
patch from an address is only refreshed by `UpdatePatch`, not at
launch.

## `forkstify validate` checks the patches (2026-12-18)

0069's checks, in `core/src/validate.rs` (`check_patch`): the file name
a slug; only the format's keys (`cards` refused: an official patch
carries none); `format = 1`, a name, a `by`, a description, a kind of
the closed list, a version from 1; `[artists]` each a card of the
catalog with that card's mbid, no mbid twice; links between the roster's
artists, not to themselves, a pair once whichever way, a strength 1–5,
a `how` among the catalog's types but never `audience`, a `why` of
non-empty words, or `removed = true` alone. `--since <rev>` (the pull
request's base) compares each changed patch with its version there and
refuses one not raised. The reference's 7 patches pass; the summary line
counts the patches. The catalog's workflow passes `--since` the pull
request's base sha ([#8](https://github.com/aropixel/forkstify-catalog/pull/8),
merged): first exercised by the next proposal.

## The six starter patches, written (2026-12-18)

The format settled ([0069](decisions/0069-the-patch-format.md)), the six
patches Joel kept are written on a branch of the catalog,
`starter-patches`, **merged into the reference** on 2026-12-18
([#6](https://github.com/aropixel/forkstify-catalog/pull/6), after
[#7](https://github.com/aropixel/forkstify-catalog/pull/7) let the CI
accept `patches/`; the index regenerated): `patches/vicious-circle.toml`,
`born-bad-records.toml`, `prague-and-brno-around-2000.toml`,
`french-touch-family-tree.toml`, `after-bristol.toml`,
`post-punk-the-long-way-round.toml` — 87 artists, 62 links. Rosters
from MusicBrainz's release labels; member links from its relations,
the others (collaborations, scenes, influences) written by hand, to be
read in review. 42 cards the reference lacked, generated by forkstify's
own generator (`generate::draft`); 12 have no Spotify id (MusicBrainz
links none) and Deep Sweden has neither tops nor tags beyond `cz`.
Their discographies not harvested (MusicBrainz busy). The catalog's CI
lets `patches/` change; `forkstify validate` checks them since (above). Then, the same day: Joel pasted eleven of
the twelve Spotify ids (Deep Sweden is not on Spotify); the Czech patch
renamed `czech-republic-around-2000` ("Czech Republic, around 2000"),
with Vladimír Václavek's part on Deep Sweden's records; and a seventh,
`french-alternative-rock.toml` ("French alternative rock, the
eighties": the Bondage and Boucherie scene and its edges — Les Thugs,
Lucrate Milk, Noir Désir, Les Rita Mitsouko —, not the 90s heirs), 21
artists, 20 links, most of them members MusicBrainz shares between the
bands; 16 new cards, 8 without a Spotify id; OTH's Deezer tops were
another artist's and are left out. Then Deep Sweden removed (not on
Spotify), Dunaj added (Václavek's band, and Boo's members'), the last
Spotify ids pasted: 58 new cards, all playable.

## Patches decided (2026-12-18)

From Joel's mockups of the day (Claude Design, artifact "forkstify —
listening screen": page *App* "Patches in the desktop app", page
*Website* "My patches" and "Patch page — missing states") and his answers,
[0067](decisions/0067-patches.md): a patch is one TOML file (cards, and
links in 0055's shape), laid over by a gesture of the listener's; the
**official list lives in the reference under `patches/`**, proposed by
pull request and followed by the service as the pyramid says (0041); any
other patch comes **from its address**. Layers: the reference, the
patches in the order applied, my own layer which always wins. A patch's
new artists are *to discover*; a patch follows its updates or is pinned;
a copy of the applied version is kept in `learned/`, so a patch that
disappears stays frozen. Nothing coded. Note: the mockups' shortcut sheet
still shows `ab` (0052 made it `ax`). To settle: whether the service
hosts patches published from the website, making a patch from the app,
grid or list for the official patches. **Then, the same day**
([0068](decisions/0068-a-patch-made-here-is-a-local-file.md)): a patch
made here is a local TOML file, the service hosts none, the website's
patch screens wait; the official patches a list (default) or a grid;
making one from "my catalog" in the app wanted, its framing in the
design note. Seven starter patches proposed (two labels, Vicious Circle
and Born Bad; the Czech scene around 2000; four by style), waiting for
Joel's choice.

## Polish and fixes after a day on `app/dev` (2026-12-17)

`app/dev` works on Joel's machine. Then: the map's search and "add an
artist" on its title line, 32px, so the filters no longer push the search
under them; the map opens on the whole map, and its zoom buttons rise to
stay in sight when the map's foot is below the window. The link editor no
longer offers the reasons already used — gone from the core too
(`words`, `why_words`). "Ask MusicBrainz again" on a preview whose
releases could not be read, "fetch it again" on a card whose discography
is empty. **"Changed by me" after a merged proposal**: it compared with
where the fork last met the reference, never fetched on opening, so a
proposal merged upstream stayed listed; now a path counts when touched
here since that point *and* not the same in the reference as last
fetched, and the screen fetches the reference behind on opening
(`Command::FetchReference`, answered by `ReferenceFetched`), reading
the list again when it lands. Tested on real repositories in
`diff_propose_and_update_on_real_repositories`; not yet seen by Joel.

## Working on the look live: `app/dev` (2026-12-17)

For Joel to polish the look himself, without a rebuild per try:
`app/dev build` makes a second binary (`target/app-dev/`, without
`custom-protocol`, the web inspector on) that reads the page from Vite
(`devUrl`, `http://localhost:5173`) instead of carrying it; `app/dev`
serves `app/ui` with Vite in the build container and launches it. A save
in a `.svelte` or `.css` file shows at once (Vite's hot reload, checked);
only Rust needs `app/dev build` again. The real binary is unchanged.
Not yet launched as a window here: Joel's first `app/dev` is the test.

## An artist's links as a small map (2026-12-17)

The artist card's links follow the mockup "Artist card · links as a
small map, detail on demand" (Claude Design, artifact "forkstify —
listening screen", `Card-Map`): the artist in the centre, everyone it
is tied to around it — closer the stronger the link —, drawn by where
the link comes from: the shared catalog's (solid, blue), yours (yellow),
the same listeners to confirm (`audience`, dashed), and what is guessed
in the vectors or proposed by Claude (dotted, cyan, smaller and faded).
One picked shows its type, why, its strength, and what can be done:
edit or remove; confirm or remove; keep or dismiss — the same commands
as before, the same editor. "Add an artist" and "ask Claude" go up into
the section's head, beside a **map / list** switch: the list is the one
there was, kept a click away; the view chosen is kept on this machine.
The artists have no portrait anywhere in forkstify: a cover of theirs
stands in — the album of a top, else any already matched — the same as
"my catalog" (`artist_cover` in the core, now on `LinkRow`, `Guess` and
`Proposed`); initials before their discography is read. Beyond the
mockup: on the ring's flanks a name goes beside its disc, and the discs
get smaller past 16 and 24 artists. Checked in a harness with a made-up
card, not yet on a real catalog.

## Listening in mono and Roboto (2026-12-17)

The listening screen follows the mockup "Listening · chosen type: mono
for song titles, the right column and small titles; Work Sans for the
rest" (Claude Design, artifact "forkstify — listening screen",
`ListenB-Type3-Work`), Joel's choice: **a sans replaces Inter** as the
app's prose font, everywhere (`--font-prose`), so the screens are more
sober than mono throughout; the mono keeps the song titles, the right
column of the journey and the small titles. The mockup's Work Sans was
tried and set aside the same day ("je n'aime pas work sans"): it is
**Roboto**. It ships with the app (`app/ui/src/styles/fonts/`, two
woff2, SIL OFL 1.1): it must show offline, and Inter never did — it was
not installed, the page fell back on the system's sans.

The mockup is "bottom A" retyped, so the layout changes too: the branch
column on the right goes. The journey is cut in groups — the seed, each
branch taken ("branch 1", "branch 2"…, an album's title in a journey by
album), an encore — and a right column gives each group its name and
reason, on a line that is green up to what plays and the branches'
colour after it. Under the horizon, "fork in N tracks", then each branch
written like the list's rows (title in mono, artist), quieter until
hovered, its number on the line, "take this branch", its strength and
reason; the artists without a card yet; then the actions. Kept from the
column, though the mockup does not show them: wander, let forkstify
choose, back a branch, tracks per branch, and an album branch's *play
now* / *play after*. Under 1100 px the column goes: the journey's
reasons show under the rows again, a branch's under its tracks. The
branches no longer stick in sight while the journey scrolls.

## One title, one record (2026-12-13, 0066)

Melody Gardot's *My One and Only Thrill* doubled too: an EP and the
album of that title, the same songs, each with its Spotify edition. The
album plays, an EP or a single of its title does not; match rule 6.

Godspeed You! Black Emperor has no discography in the app because
Spotify allows its tracks in no country (`CountriesAllowed("")`, read
through the session on 2026-12-13) and its artist page lists no album:
the match keeps nothing. It now says so: "<artist> — nothing playable on
Spotify" (`Notice::NothingPlayable`), when the matched albums hold tracks
and Spotify plays none of them, even for a quiet harvest or an open card.


## An album found by its title shares a track (2026-12-13, 0065)

Django Django's album showed every track twice: their 2015 EP, titled
like the album, took Spotify's 2015 edition of it. A Spotify album found
by its title now plays a release only when they share a song; the match
rule went to 5, every cached match is made again.


## Remix records are kept (2026-12-13, 0064)

Sébastien Tellier's *Simple Mind*, an album typed *Remix* in
MusicBrainz, was dropped by the harvest's filter. A remix album or EP is
now kept (a remix single is not), and `forkstify discography --artist
<slug>` harvests a card again over its file, dropping its Spotify match
so the new releases are matched at once. The other files gain their
remix records only when harvested again.


## Listening by album (2026-12-12, 0063)

Decided in [0063](decisions/0063-listening-by-album.md); the note is
[`docs/design/albums.md`](design/albums.md).

**Touch-ups from use — done (2026-12-13).** One album at a time in the
journey's list; each proposed album carries *play now* and *play
after* (the note, "The journey by album"). The history's badge is red
only when a failure waits among the new lines, a quiet grey count
otherwise.

**The core and a first app slice — done (2026-12-12).**
- `learned/`: `albums` per artist (`liked`, `plays`, `last`), merged
  three ways; `like_album`, `unlike_album`, `album_listened`, the
  album's familiarity and freshness.
- `albums.rs`: an artist's albums and EPs (a single-flagged release of
  four tracks or more counts as an EP), the fork's candidates — the
  artist's other albums and its tied artists' (not `audience`) —
  weighed by comfort, link strength, like and cooldown, one per artist.
- The session keeps the rhythm (`by_album`, saved and resumed),
  proposes albums in `recompute`, fetches the tied artists' discographies
  behind, and counts an album heard past `album_heard_share`. The end of
  an album with nothing chosen draws among the three (`auto_advance`,
  as for tracks).
- Frontier: `StartAlbum { album }` starts a journey by album,
  `LikeAlbum`, `AlbumCard.liked`, `Journey.by_album`, `Reason::Album`;
  four tuning keys, on the engine page too.
- App: the album card's heart (the album's like) and "listen to the
  album, then more albums" (a journey by album, in place of "start a
  journey from this album"); the branches column shows album branches
  (cover, title, artist, tracks, reason), without wander and size.
- The terminal keeps `A` and ⏎ as a journey by track.

**The "albums" entry — done (2026-12-12).** `Question::Albums` answers
the liked albums (`AlbumRow`: year, cover, heard whole, last heard, its
tracks, its weight at this comfort); with none, the records heard whole
twice or more, else the three artists heard the most and up to six of
their records. "Heard whole" is the album's own count or, from its
tracks' plays, the plays of the track at `album_heard_share`
(`albums::whole`), whichever is more; a track counts only on the record
it plays from (`tail_track`). Read from the discographies already
matched: the question harvests nothing. App: `Albums.svelte` after
Joel's list mockup — filter, "not heard this month", "often listened"
(5× or more), four orders, "let forkstify pick one" drawn by weight;
the empty state "from your listens", else "by artist" (Joel's choice).
The album card keeps both rhythms. Not yet seen in the app by Joel.

Then (Joel, same day): the EP rule confirmed, the terminal set aside;
"albums" after "my catalog" in the header; both lists sort by a click
on a column's title (`SortHead.svelte`, a second click reverses), the
"sorted:" buttons gone; an artist column in "my albums".

**Left**: compilations of several artists.

Before that, in design: Decided by Joel: a journey
by album (a whole album, then a fork of three albums, forkstify picks
when none is chosen), independent of the journey by track — no
per-artist setting —; an album's own like; a header entry "albums"
opening on the liked albums, the home left as it is. A "tracks" entry
listing the liked tracks is set aside. The directions and what is left to settle are in the
note; no decision file yet, no code.

## A like is given on an album (2026-12-12, 0062)

Joel liked "Hand in My Pocket" on *Jagged Little Pill*, and the heart
filled on the Broadway cast recording too: a like was the artist's and
the title's. Done the same day:
- `Top.albums` in `learned/`; `like_track_on`, `unlike_track_on`,
  `liked_on`, `liked_albums`; merged as a set (`merge_set`).
- `TrackAim::Named` takes an optional `album`: the app's album card and
  the terminal's discography screen send theirs; while listening, the
  album of the recording that plays (`Session::recording`).
- `tail_track` / `tail_uri`: the recording on a liked album first.
- The album card's heart and the heart of what plays read the album;
  the engine, the glyphs and the doors read "liked on some album".
- Before it, the same day: the album card took the first learned
  spelling of a song only, so a like under another spelling did not
  show; every spelling counts now.

## The app's home: five doors, then the map (2026-12-12, 0061)

Decided from Joel's *Home · both* board, as he adjusted it:
- a resume bar under the header;
- five doors, ordered by comfort, with `1`…`5`, enter and "other doors";
- the map below, weighed, without the artists to discover;
- the search in the header.

**Slice 1, the core — done (2026-12-12).**
- `doors::five` gives five doors, a kind each, ordered by the dial: close
  first from comfort 3 up. A kind with nobody to offer gives its place to
  the next ones. The choice is held by a draw (`doors_draw`), which
  `Command::OtherDoors` changes, and the artist of the journey to resume
  is left out.
- New reasons: `Why::Far { hops, from }`, `Added { days }` and
  `ToDiscover`, worded in the terminal and in the app, French included.
- `Home` gains `doors` and `pool`: the map's artists, the added ones, with
  their weight at this comfort. `Resume` gains `paused`.
- `last.json` keeps `paused`, the time in seconds; the terminal now says
  "interrupted 2 days ago".
- `StartDrawn` draws among the map's artists by weight, no longer among
  the doors.
- `learned/`: `added_on`, written when a gesture adds an artist that was
  not added yet (never for one from the library); `starts`, counted on
  every journey start. The merge keeps the earliest day and adds the
  starts up.
- Four `[tuning]` numbers (`far_known`, `far_little`, `far_hops`,
  `new_days`), with their section on the engine page.
- `blocks` and `collection` stay in `Home` until slice 2, so that the
  app's current home still works.

**Slice 2, the app — done (2026-12-12).**
- The home follows the board:
  - the resume bar: cover, track, artist, "paused 2 days ago · track 9 of
    12 · fork in 3 tracks", a progress line, play and `r`;
  - the five doors: number, kind, cover, tags, reason, "start here", and
    "other doors";
  - the map, with the draw's wheel on its left and the artist picked
    (familiarity, last play, ties, start / open / again).
- The map is the map screen's own component (`Connections.svelte`) in a
  `home` mode: the map alone, the places shared with the map screen, its
  filters left aside, the artists faded by `pool`, no link written from
  it.
- The search left the home for the header (`Search.svelte`), on every
  screen; `/` goes to it.
- Keys on the home: `1`…`5` the doors, enter the wheel, `r` resume when
  nothing plays.
- "my connections" is now "the map", "la carte" in French.
- Out of the core: `Home.blocks`, `Home.collection`, `DoorBlock`,
  `Command::StartDrawn` and the session's regulars. The wheel draws in the
  page, by the core's weights. The terminal's home keeps its blocks
  (`doors::doors`).
- French: `i18n/fr/home.ts`.

The next fork is after the last track of `total` (the branches show on
the last track of the queue), so "fork in *n* tracks" is `total − at`.

Details in [`design/home-screen.md`](design/home-screen.md).

## Touch-ups from use (2026-12-10 → 12-11)

- The journey: the whole row plays it (the title is the keyboard's way
  in), the artist opens its card, the hover covers the row, a liked
  track drawn as liked shows its heart once.
- The branches: "wander" stays on while wandering, to draw other far
  directions.
- The app's French, less literal (Joel's choices): *ailleurs* (wander),
  *likés*, *branche* for a fork too, *top* on labels and *titres phares*
  in sentences, *reste de la discographie* (*autre* as a track's label),
  *pas encore de fiche*, *associer* for every match, *personnel* (yours),
  *historique*; real plurals instead of "(s)"; neutral wording.
- Keeping a link Claude proposed fills its *why* with Claude's sentence,
  as one token.
- The map: the "show: all / mine" filter is gone — a link of the shared
  catalog plays as much as one drawn by me, so the map hides none; mine
  stay counted in the header and marked in the panel. The filters and
  the search hold one line, the legend goes under them. To settle in
  `docs/design/desktop-app-and-website.md`.
- The match reads the artist's Spotify compilations too (0060, rule 4):
  Voulzy's *Recollection* plays. Found while looking at Voulzy: a single
  Spotify only has on best-ofs (*Désir, désir*) does not play — a
  track-level match is to settle (`docs/design/catalog.md`).


## A release's Spotify album, pasted by hand (2026-12-09, 0059)

Joel: "add a button to paste the Spotify album link when the match is not
made, like what we did for artists". The case: Miossec's *Baiser* (1997)
is on Spotify only as *Baiser (25ème Anniversaire)*; `EDITION_WORDS` are
English, so the title match misses it, and the release neither played nor
showed. Decided with Joel
([0059](decisions/0059-a-release-spotify-album-pasted-by-hand.md),
superseding 0028 §1 on `spotify`): the gesture is paste; the id goes in
the release's `spotify` in `discography/<slug>.toml`, committed; the file
wins over a harvest. Built:

- Core: `generate::parse_spotify_album` (link, `spotify:album:`, bare
  id; `parse_spotify_artist` shares its code), `edit::set_release_spotify`
  (the release's table found by its `mbid` line, `spotify` replaced or
  put before `tracks`, nothing else moved; an `edit` commit),
  `Command::SetReleaseAlbum { slug, release, spotify }` →
  `Session::set_release_album`: refused with `Notice::AlbumIdNotUnderstood`
  or `Notice::ReleaseUnknown`, otherwise committed (sent to the service
  under that store, held `pending` there, 0044 §3), the tail forgotten and
  matched again — `match_albums` takes a release's own `spotify` first.
  `releases::keep_albums`: a card regenerated for the same artist keeps
  the file's album ids (0059 §4).
- Screens: `ArtistCard.unmatched` and `AlbumCard.unmatched`
  (`screens::Unmatched` — mbid, title, year, kind, the file's id): the
  file's releases no tail track came from, known only once a match is
  there and none runs.
- App: `UnmatchedReleases.svelte` after the tiles of the card's
  discography and of the album card's "more from" — dimmed, "not found on
  Spotify", *paste its Spotify link* —, `ReleaseAlbumEditor.svelte` (the
  IdsEditor's look, one field). French for every new string. The terminal
  lists only matched albums too; nothing added there.
- Tests: parsing, the file patched (order, replacement, unknown release,
  a track's mbid refused), the albums kept over a harvest, the unmatched
  list. `bin/test` green (163 core, 34 terminal), `app/build` complete.
- **Next**: Joel pastes *Baiser*'s link in the app — not tried against the
  real Spotify yet. French edition words in `EDITION_WORDS` stay his call.

## Links are mine; proposing a selection (2026-12-09, 0055, 0056)

Joel, from the proposal mockup: every change to links should stay private,
the reference's links a starting point, one kind of link, never proposed.
Decided: **0055** — a link = strength 1–5, then optional *how* (a type)
and *why* (free tokens, suggested from those already used); my changes a
`links` layer in `learned/artists/` (`strength`, `how`, `why`,
`removed`), the cards' links never rewritten; a new card keeps its
sources' links; *connection* goes; a one-time migration. **0056** — "my
catalog", *changed by me* across every state, a box per artist, the change
in plain words, one pull request of the chosen paths; git only.

- Mockup: "My catalog · changed by me: propose a selection" (canvas) —
  its "linked artists" items are now wrong (0055) and go.
- **0055 done** (2026-12-09): `learned::MyLink` in `Artist.links`, the
  old `[connections]` read and converted; `weave_into` lays my links over
  the cards' in memory (`Link.mine`, `Catalog.replaced`); commands
  `Link {strength, how, why}`, `Unlink`, `LinkReset`; the migration
  (`migrated-0055`) moves the card links I had changed into the layer and
  puts the reference's back, in one commit; the app's link editor
  (strength, then how, then why as tokens), one list of links on the card
  and on the map, "back to the shared catalog's". The terminal's `ac`
  writes links of mine. Known gaps: `confirm_audience` still edits a
  card; a reference link I removed is not listed to restore; the agent's
  reason is dropped when its proposal is kept.
- **0056 done** (2026-12-09): `fork::changes` (per card, what changed as
  codes, tags/tops/description before and after; link-only changes left
  out), `Question::Changes`; `fork::propose_selection` commits only the
  chosen files with `git::commit_files_on`, an edited card carrying the
  reference's links; `Command::ProposeSelection { slugs, word }` pushes
  and opens the pull request at once through `gh` (the screen is the
  confirmation). "My catalog" with *changed by me* on: every state, the
  states counting changed cards, a box per row, the change in words and
  unfolded, the bar with the word and "propose". Not tried against
  GitHub yet. Still open: undoing a change of mine (back to the
  reference's card), 0056's consequence; the service store.
- **0057 done** (2026-12-09), top tracks are mine: `learned::Top.top`
  (`Some(true)` added, `Some(false)` taken out), `tops_over` laid over in
  `weave_into`/`weave_artist`, `Session::set_tops` writes the layer
  (`edit::set_tops` gone), `Command::TopsReset`, `ArtistCard.tops_changed`;
  `migrated-0057` moves changed card tops into the layer; an edited card
  goes to the reference with the reference's tops, and "tops" is no
  longer a change "my catalog" lists.
- **Touch-ups** (2026-12-09, Joel): the next fork in the app follows the
  mockup "Listening forks 4" (`Branches.svelte`: stops as artist + title,
  the reason under them, the branch's weight as a gauge, the gaps as
  numbered chips); the map draws every link alike (*show: mine* and the
  panel still tell yours); the header's shortcuts are a "?" button beside
  the gear; `--space-4`, `--space-7`, `--space-10` were used but never
  defined in `tokens.css` (the state buttons of "my catalog" had no
  padding) — added with the design system's values; the proposal's
  checkbox is drawn by hand (WebKitGTK's overflowed).
- **Notices in the corner** (2026-12-09, Joel, mockup "Notices" on the
  canvas): the bottom bar goes. `lib/notices.svelte.ts` sorts each notice
  (done 5 s, work until the notice that ends it — same key — or 2 min,
  failure until closed, `Playing`/`Synced` history only), `Notices.svelte`
  is the corner, the header has the history (last 50) and the sync dot.
  Undo: the core offers the exact inverse of a gesture when there is one
  (`Session::take_undo`, emitted as `undo` after the notices; like ↔ like,
  exclude ↔ include) — the queue an exclusion emptied is not refilled.
- **0058** (2026-12-09): the profile page (`Question::Profile` →
  `ProfileView`; the session keeps the sync's last word from the notices;
  the host's `sync_now` and `switch_profile` — close as the window would,
  then spawn `--profile <name>`), `[interface] language`, the gear's red
  dot. The app's words go through `t()` (`lib/i18n`), keyed by the
  English, French dictionaries per screen under `lib/i18n/fr/`.
- **Next**: Joel tries 0055 and 0057 (both migrations run at the first
  launch) and 0056 on his fork.

## Added, to discover, excluded (2026-12-08, 0053)

Joel: the states confused him — what becomes of the reference's new
artists? Not added on their own, his to decide, and different from a
like. Settled with him: three states, provenance not one, liked is taste
([0053](decisions/0053-added-to-discover-excluded.md)). Built:

- `learned/`: `added = true` (merged as a flag); `Learned::is_added`
  (the flag or the harvested library, excluded wins) replaces `knows`;
  added by `add_artist` (`ArtistGesture::Add`, `aa`), a like (`al`,
  `tl`), `include_artist`, a card made here (`Job::Vectorized`, a new
  card only). A listen alone does not add.
- Once per machine (`migrated-0053` in the profile's state directory):
  the artists played, liked or connected are written added.
- The engine, first a threshold (`discover_up_to`), replaced the same
  day at Joel's request by a **multiplier**
  ([0054](decisions/0054-to-discover-weighed-not-filtered.md)):
  `discover_weight_cocoon` (0.5) / `discover_weight_open` (1.0), sliding
  with the dial, applied by `engine::discovery` to the heads (graph and
  leap), the walk's next hop and `fw`'s far ones; on the engine page
  under "the journey". Never a filter; explicit targets not weighed.
- The app: "my catalog" filters **added** (default) · liked · never
  played · changed by me · **to discover** · **excluded**; the map's
  **added · all**; "add to my forkstify" on the card (and "to discover ·"
  in its header), "add" in the map's panel. `ArtistCard.added`,
  `CatalogRow.added` (`known` gone), `Notice::ArtistAdded`.
- The filters, after the mockups "My catalog A · list, with states" and
  "connections map, with states" (canvas, 2026-12-08), filters only: the
  list's **state selector** added · to discover · excluded with counts,
  then **only:** liked · never played · changed by me, cumulative
  ("liked" off outside added); the map's **artists:** three boxes with
  counts (added by default), saved per profile (the old `everyone` /
  `showExcluded` read once), "find" ticks the box of who it finds, and
  "connect" shows the ones to discover while it waits.
- Then the rest of the mockups: on the map, to discover ringed in cyan
  dashes (dots too), excluded greyed with a struck name, the legend
  following the boxes; in the list, "add" / "exclude" on a row to
  discover, "include again" on an excluded one, the cover box dashed or
  greyed. **"new"**: the session notes the cards an update brought
  (`fork::note_arrivals`, `arrivals.toml` in the state directory, the
  last batch only) and `CatalogRow.arrived` carries its date; new ones
  first among the undecided, a sentence counts them. Direction in
  `docs/design/catalog.md`. Tests 154 + 34, both built, **not seen on
  screen**.
- 154 tests, svelte-check clean, both built. **Not seen on screen.**
- **For Joel**: Squeezie, Joyca, Amixem were only set aside (`as`); being
  in the library, they are now *added* — exclude them (`ax`).
- Left: un-adding (back to "to discover") is not a gesture.

## Exclude an artist from my forkstify (2026-12-08, 0052)

Joel: the word "ban" was the trouble, not the feature — he wants an
artist *out of my catalog, my map, my listening*, from his library or the
reference alike (his son's: Mcfly & Carlito, Mastu, Squeezie…). Deleting
the card was weighed and refused (it is the reference's, `Cp` would
propose the deletion, links still point at it). Now
[0052](decisions/0052-exclude-an-artist-from-my-forkstify.md): **exclude**
/ **include again**, key `ax` (`ab` withdrawn; "remove" stays `x`'s);
`ArtistGesture::Exclude`/`Include`, `Notice::ArtistExcluded`/`Included`,
`excluded` on `CatalogRow`, `ArtistCard`, `Preview`; `blacklisted` on
disk unchanged. Out of: the map (toggle **excluded (n)**), the catalog
list (filter **excluded**), the home's collection, both searches, the
ties shown on cards and in the list. Built, tests and svelte-check pass;
**not seen on screen**. Left: an "include again" in the terminal.

## The banned artists off the map (2026-12-07)

Joel's library brought in artists his son listened to; he wants them
neither on the map nor in the branches. One gesture for both, the ban
("never again", `ab`), now honoured by the map: `CatalogRow.banned`,
the banned artists and their ties out of the map unless **banned (n)**
is on (then greyed), kept per profile with the other filters; finding a
banned one by name turns it on; the side panel has **never again** /
**unban**. The ban lives in `learned/`, by slug (`slugify` of the name),
so a card for the same artist added later to the reference stays off.
Weighed and not done: a separate "not mine" notion that hides without
banning — nearly the same notion twice. **To verify by Joel**: ban his
son's artists from the map.

The same day, **the map shows the artists I know by default** (Joel): a
new group **artists: I know · all**. Known = in the harvested library,
played here once, liked, or tied by a connection of mine
(`Learned::knows`, `CatalogRow.known`). Why not "known at least 1": the
familiarity is relative to the strongest artist (Calexico, 81), so a
score under 9 is level 0 — 463 of Joel's 522 library artists. A card the
reference brings in for an artist never heard stays off until "all".
Finding an unknown one by name switches to "all". On Joel's catalog:
about 363 of 434 cards known. **To verify by Joel**, on his map.
2026-12-08: an artist set aside (`as`) or banned is no longer known
through the library alone — Squeezie, Joyca, Amixem were set aside by
Joel and stayed on the map; played here, it stays known.

## The connections map, readable at size (2026-12-06)

Joel's map holds 436 artists and 804 links: from afar, a tangle. The
first lot of what was weighed with him (`Connections.svelte` only, the
core unchanged):

- **around**: 1, 2 or 3 steps from the artist picked stay lit (a
  breadth-first walk over the lines drawn), the rest fades to .15.
- **hover** lights an artist and its direct ties (after 120 ms, so
  crossing the map does not flicker); the side panel stays on the one
  picked.
- **far away, dots**: an artist smaller than 24 px on screen is a dot,
  except the familiarity ≥ 4, the one picked and those around it, which
  keep their cover at 24 px; far labels keep 12 px on screen, and only
  the familiarity 5 are named when nothing is picked.
- **known at least** 0–5 hides the less familiar (the one picked stays).
- **with no link yet**: the artists without a tie (`audience` aside) are
  off the map, in a list in the side panel; one picked there is linked
  with "connect to another artist", and is placed beside its first tie.
- The steps and the familiarity kept per profile in `localStorage`.
- Joel's return, the same day: the **hover follows the steps** too; what
  a **click** leaves out nearly vanishes (.05, lines .03), a hover keeps
  .15; **few links** is a filter of the map (Joel: not a list in the
  side panel) — off, none, ≤ 1, 2, 3, 5, each with its count: those
  artists stand out circled, with their cover and, up to 60, their name;
  the others turn to ghosts, kept to link them to; "none" brings the
  artists with no link onto the map (off it otherwise), and finding one
  of them by name sets it.
- The engine page's graphs now sit **below** their settings, as in the
  mockup (the two columns are gone).
- The artist picked shows **proposed**: Claude's proposals and the
  vectors' guesses, clicked to keep (the link editor, prefilled as on
  the card), dismissed, and **ask Claude** on demand; read through a new
  `Question::Proposals { slug }`, the card's part only — asking for the
  whole card would set its Spotify id, tail and covers going at each
  click on the map. Claude's answer (`Notice::Suggested`) reads it again.
- **To verify by Joel**: on his map (built, not looked at by me).
- Weighed and left for later: the last journey drawn on the map (next),
  the link-type filter and a proximity threshold, the shortest path,
  colouring by genre. Not done: "what comfort reaches" — the leap goes
  by the vectors, not the links, so the map would show something the
  engine does not do; minimap and saved views (sobriety).

## The engine page (2026-12-06, 0050)

- From Joel's mockup "Settings · the engine": a settings icon in the
  header (setup left the screens' list) opens **setup** and **engine**
  side by side (`SettingsNav`). `EnginePage.svelte` shows the 24 numbers
  of `[tuning]` in eight groups, in Joel's plain words, with the
  mockup's bars, − / +, "back to" the default, the mirror of "more
  often", the floor-above-ceiling error and the four graphs.
- The changes wait on the page; the **apply** button (a sticky bar at
  the bottom, with the count not applied and "discard") writes them when
  the whole is sane (`Command::SetTuning`, `config::set_tuning`, line by
  line, comments kept) and puts them in force at once — `config::tuning()`
  is now an `Arc<Tuning>` behind a lock
  ([0051](decisions/0051-the-engine-page-applies-at-once.md), Joel
  2026-12-06). In force from the next draw; what is drawn stays.
  `Question::Tuning` gives the file, the defaults and the numbers in force.
- **To verify by Joel**: the page and its apply in the app (built, not
  looked at by me); then whether the legacy three are withdrawn.

## The service, now (2026-12-05)

[0038](decisions/0038-the-service-symfony-in-the-repository.md): the
service is built now, in `service/`, PHP and Symfony with MySQL on
hosting Joel already has; v1 = accounts, my cards, the learned layer synced, the
discographies shared. Public **so that anyone can host their own
service** (Joel, 2026-12-05): nothing specific to our hosting in the code, a
README to host it, the app pointing at any service's address. The API is settled by
[0040](decisions/0040-the-service-api-syncs-files.md). The note
[design/service.md](design/service.md)
holds what is decided and **what is left before code** (the tables are
settled by [0042](decisions/0042-the-service-tables.md)): how a shared discography's change is accepted (narrowed by
[0041](decisions/0041-the-reference-is-the-top-of-the-pyramid.md): the
reference on top, a pull request every 50 files). Privacy settled by
[0043](decisions/0043-the-service-privacy.md). **The service can be coded.** **`service/`** holds JoliCode's
docker-starter, set to PHP 8.4 and MySQL 8.4, on `service.forkstify.local`, with Symfony 8.2
([0039](decisions/0039-the-service-on-symfony-8-2.md)) installed: `castor start` from
`service/` brings it up (Castor ≥ 1.9). Our deployment
(Ansible, Castor) stays in a private repository of Joel's. Getting started: assistant (A) at the
first launch, the page of blocks (B) from the settings (mockups, page
`setup` of the canvas).

**First slice coded** (branch `service`, 2026-12-05): accounts and the
sign-in pages, OAuth 2 with PKCE (tokens per machine), the sync
(`GET`/`POST /v1/changes` with the history), `/v1/me`, the privacy page,
the contract in `service/openapi.yaml`; `castor test` runs 12 end-to-end
tests. Then the emails: checking the address, a forgotten password,
Mailjet in production and **Mailpit** in the development stack
(`https://mail.service.forkstify.local`); 16 tests. Then the shared
discographies ([0044](decisions/0044-how-the-service-accepts-a-discography.md)):
checked on arrival, a pure addition in force at once, any other change
`pending`, the feed, and `app:reference:pull` following the reference
down; 42 tests. Then the inactive accounts (warned at eleven months,
deleted a month later), the export (a zip of TOML) and the page that
deletes the account; 46 tests. Then the pull request up every 50
discographies (`app:reference:propose`, one open at a time); 51 tests.
**The service's v1 is complete**, merged into `main`; to put it online, a
GitHub token for the proposals and the three scheduled tasks.

**The core's client, first slice** (2026-12-05,
[0045](decisions/0045-the-service-store-in-the-core.md)): `store.rs`
decides per profile (`[catalog] store = "service"`, `service =
"<address>"`) and every interface calls it where it called `sync` — at
start, every ten minutes, on exit, `:sync`; the gestures that commit do
nothing with the service (a harvested discography is sent at once).
`core/src/service/`: the sign-in through the browser (PKCE, a listener on
`127.0.0.1`, the tokens in `service.toml`, 0600), the rounds (the
ancestor of each file in the state directory, the learned merged with
`merge_artist`, a card changed on both sides kept aside, yours on disk),
the discographies' feed and `PUT`, the reference as GitHub's archive with
a pristine copy (`Cu` updates from it), the vectors made here for the
cards received. The terminal: `forkstify service sign-in <address>` (a
new profile), `join <address>` (a git profile moves to the account),
`sync`, `status`, `sign-out`. 9 unit tests against a fake service; tried
live against the local one — sign-up, sign-in, two "computers" on one
account, the learned merged, a card in conflict, a git clone joined. The
local stack now answers plain HTTP too (no redirect, PHP told the
scheme), the app's way in since the certificate is self-signed.
**For Joel to try with his catalog**: a copy of his profile first, then
`forkstify --profile <copy> service join http://service.forkstify.local`.
**Slice 2, the desktop app's assistant** (2026-12-05, direction A of
the mockups, Joel's scope "A"): with no catalog, the app opens the
assistant instead of the session — the frame of ten steps, the welcome,
**step 5 "where should your catalog live?"** (this computer: a clone of
the reference in local mode; a git repository of yours: an address,
"check access", an empty repository seeded with the shared catalog, or a
fork made by `gh` when the address is left empty; a forkstify service:
its address, the sign-in in the browser, "waiting for your browser…",
"open the page again"), the git identity asked only when the computer has
none, then "you're ready" and the session opens. `core/src/setup.rs`
(types generated to TypeScript), `Setup.svelte`, the commands
`setup_state`/`setup_check`/`setup_catalog`/`setup_reopen`/`setup_done`.
The other steps say "later — for now, forkstify in a terminal". Git
stays the command line (Joel, 2026-12-05): the choices that need it say
so when it is absent. Checked: the build, svelte-check, a test of "check
access", the assistant on screen on a fresh profile; **not yet walked
click by click** — Joel's to try. **Next**: the embedded git (0046, then
the migration), the assistant's sound and library steps, settling a card
changed on both sides (slice 3).

## The assistant, as the mockups draw it (2026-12-06)

Joel's review of the assistant: it did not look like the mockups. Now it
follows direction A's frame: the rail (numbered dots, ✓ done, – skipped,
"required" under sound; a passed step can be gone back to), the kicker
("step 4 of 10 · can be skipped"), monospace titles, the states in boxes
(a pulse while waiting, green when done, red when it failed), the footer
(back · skip for now · continue, disabled with the reason as a tooltip),
the welcome's "what this setup does", the summary rows of ready; under
1000 px the rail folds into a row of dots. A step done before this
launch shows as done instead of being passed. Page B takes the same
titles and dots.

**Step 4 is broken**: Spotify answers "redirect_uri: Not matching
configuration". The Web API client (`d420a117…`, ncspot's) is now
registered with `http://127.0.0.1:<port>/ncspot_login`, no longer
`/login` — the terminal only works on an old refresh token. And ncspot's
source now says of that id: "issued specifically for ncspot tied to my
personal Spotify account. Please do not use it without my permission."
**Decided** (Joel, 2026-12-06): librespot's client,
[0047](decisions/0047-the-web-api-through-librespot-s-client.md) — the
sound's id and redirect (`127.0.0.1:8898/login`); the stored token
remembers its client, so the old one is asked again once (the
assistant's step 4, or the terminal's next launch, which rebuilt
`target/release`). **To verify by Joel**: that Spotify accepts the
redirect after sign-in (it only checks it then — curl cannot tell), and
that the Web API answers this client's token without lasting 429s (the
September spike's 429 was with its session token). If not: the user's
own client id, as a setting.

**Verified the same day**: librespot's client is blocked on the Web API
(429 from the first call, `Retry-After` stuck near 58 s for five
minutes) — 0047 does not hold; to supersede. Then, asked by Joel, the
librespot session's internal endpoints, tried: metadata (top tracks,
albums, tracks), liked tracks, the playlists' list and a search (the web
player's GraphQL) all answer — the detail in `docs/design/spotify.md`,
"The session's internal endpoints".

## Spotify read through the session, with no search (2026-12-06, 0048)

Joel's call: the session by default, no Web API strategy (noted as a way
out), the assistant's step 4 removed. Built:

- `core/src/spotify.rs` is a `Reader` on its own librespot session (the
  sound's credentials, opened on first need, again when dropped): batched
  metadata (500 a call), the collection by pages (its protobuf written by
  hand), the playlists, whole albums with their tracks, covers
  (`i.scdn.co`), a track's playability read from its restrictions.
  `library.rs`, `discography.rs` (typed `spotify::Album` instead of the
  Web API's JSON), the session, the terminal and the app use it.
  `librespot-oauth` left the core.
- **The search did not hold**: the web player's GraphQL answered in the
  probe only because its HTTP client sent no name; forkstify's gets 403
  "Client/request not allowed". Passing as a browser was refused (going
  around a refusal, not a grey area). librespot's channels have none
  (mercury 404, spclient 400/404). Hence: a title resolves in its
  artist's catalogue (top tracks, albums, singles), the artist's id comes
  through MusicBrainz (`generate::spotify_id`, checked against Spotify's
  name), and the free search looks in the harvested discographies.
- Step 4 gone: the assistant has nine steps, the setup page lost its
  "read your library" row, the terminal's connection step is the phone
  alone and the launch opens no browser.
- **Verified** with the test profile's credentials in isolated XDG
  folders: library imported in 1.7 s (290 artists), 70 playlists, The
  Cure's discography matched (268 tracks, covers) in 0.4 s, `tA`, covers,
  four titles resolved and one absent, ids found by name and by MBID.
  MusicBrainz was slow that day (503s, its back-off): 15–30 s for an id
  looked up by name. 158 tests, the app built, svelte-check clean.
- **The free search through MusicBrainz** (Joel, the same day,
  [0049](decisions/0049-the-free-search-through-musicbrainz.md)): 0048
  had left the search with the harvested discographies only, and the app
  with no way to an artist without a card. Now: the harvested tracks at
  once, then MusicBrainz's artists whose name the query holds (their top
  tracks, or the titles the other words name), else its albums, matched
  on Spotify. Tried: "Genesis Owusu" (8 tracks), "genesis owusu gold
  chains" (the one track, 2.8 s), "Smiling With No Teeth" (the album, 15
  tracks), "Struggler" (the band, before any album). **Not verified**:
  "Disintegration", MusicBrainz answering 503 for an hour that day (30 to
  60 s for a query, then "busy").
- **To verify by Joel**: a real listening session in the app and the
  terminal; the search, once MusicBrainz is quiet again.

## Page B: the setup page, from the app (2026-12-06)

A **setup** screen in the header's nav (route `setup`, `SetupPage`):
the mockup's three groups — required (sound), recommended (reading the
library, where the catalog lives, the import), when you want
(playlists, comfort zone, coverage) — each step with its state in a
line, a detail on its title, and its action. The action opens **that
step alone**: the assistant's own screen with `only` (no rail, "← back
to setup", "done" in place of "continue", no "skip"), so both pages run
the same code.

While forkstify runs:

- the comfort zone goes to the session (`Command::Comfort`), the header
  follows;
- cards made at coverage: the session reads its catalog again — a new
  command, `Command::ReloadCatalog` (`Session::reload_catalog`);
- the sound, the import and the playlists take effect **at the next
  launch** (the learned layer reads the library once, at start; the
  sound keeps its session) — the page says so under the step.
- **Where the catalog lives is shown, not changed**: moving a catalog
  from the app is not designed (git → service is `forkstify service
  join` in a terminal; git → another remote, local → git: nothing yet).
  To settle.

`SetupState` says more for it: `catalog_where` (the store or the remote,
and the card count), `artists`, `playlists`. Checked: the build,
svelte-check, the tests. **Not seen on screen** — the page needs an
open session, and Joel's real profile syncs and pushes: his to look at.

## The assistant's steps 6 to 9 (2026-12-06)

The desktop app's assistant now walks all ten steps of the mockups'
direction A; nothing is left to the terminal on a first launch. Each
step is an operation of `core::setup`, blocking, off the page's thread,
its progress told as `setup-progress`, stopped by the next attempt
(`setup::cancel`):

- **6, import your library** (`import_library`): `library::harvest`
  with three bars (liked tracks, liked albums, followed artists), "stop"
  at any time. Stopped or failed, **nothing is written** — the previous
  import stays. The mockup says "what is already imported is kept" and
  "picks up where it stopped": not so, the harvest writes its file at the
  end only; the page says "Nothing was changed".
- **7, which playlists count** (`playlists`, `count_playlists`): the
  list, theirs first; ticked = the ones remembered, or the first time the
  listener's own (the terminal ticked none). "continue" counts the ticked
  ones, then moves on.
- **8, the comfort zone** (`set_comfort`): the six cells, the app's
  words (`COMFORT`, the header's — not the mockup's "wide open … only
  what I know"), the mockup's one line per level.
- **9, cover your artists** (`coverage`, `cover`): the top's coverage,
  the artists proposed (30 at most), a card after the other, "stop here"
  after the card being made, the vectors and one commit at the end
  (`install::vectorize_and_commit`, nothing committed on the service
  store, as before).
- **Skip for now** on 4, 6, 7 and 9, as the mockups; 6, 7 and 9 say so
  when reading the library was not authorized or nothing is imported.
  Ready sums up the seven lines.

Checked: the build, svelte-check, the tests (146 in the core, 34 in the
binary), the rail on a fresh profile. **Not walked live** — it needs the
sound first, so Joel's to try (`forkstify-app --profile essai`); steps
6, 7 and 9 read his Spotify library (reading only) and 9 writes cards
into that profile's catalog. **Next**: page B from the settings (every
step redone on its own); slice 3 (the screen to settle a card changed on
both sides).

## The assistant's sound and library steps (2026-12-05)

The desktop app's assistant now walks welcome → **sound (3)** → **reading
the library (4)** → the catalog (5) → ready, the mockups' wording and
states; a step already done on this computer is passed. It also opens
when the profile has a catalog but no sound (`setup::needed`).

- **Sound**: the phone's way starts as the step shows (`sound::discover`,
  this computer announced as `forkstify · <profile>`); "my phone doesn't
  show forkstify" explains Wi-Fi and the firewall; **the browser's way**
  is new — Spotify's page for librespot's own client (`streaming`,
  redirect `127.0.0.1:8898/login`, the one librespot-oauth's example
  uses), the token signs the session in, which keeps credentials as the
  phone's way does (`sound::connect_with_token`).
- **Reading the library**: the Web API's seven scopes through the
  browser, our own PKCE on the service's listener (`service::auth`,
  generalized: a path, a "no" read as `declined`, a wait another attempt
  stops), the refresh token kept where `WebApi::new` reads it; `/me` says
  the name and whether the account is Premium — a Free account is told
  so there. "You declined" lets the assistant go on.
- One attempt at a time: a new one stops the one waiting (`setup::cancel`,
  the phone's discovery dropped, the browser's listener released).

Checked: the build, svelte-check, the tests (151, one new for the
browser's return), the assistant on screen on a fresh profile. **Not
walked live** — the phone, Spotify's two pages: Joel's to try, on a fresh
profile (`forkstify-app --profile essai`). **Known limit**: librespot ends
the whole process on a Free account once the session opens
(`check_catalogue`, `exit(1)`): the sound step cannot say "Free" before
that; the library step can. **Next**: the import of the library (6), the
playlists (7), the comfort zone (8), the coverage (9).

## Git embedded (2026-12-05)

[0046](decisions/0046-git-embedded-in-the-core.md), Joel's eight points:
**no call to the `git` command line is left** in the core nor the
terminal. `core/src/git.rs` (`git2` 0.20, libgit2 1.9, OpenSSL and
libssh2 vendored — the build images gained `make` and `perl`): commit a
folder or a few files alone, fetch, push, clone, read a branch list
without cloning ("check access"), merge in memory with a hand on each
conflict, read a file or a folder at a revision, diff `cards/`, a commit
built on another branch. Moved onto it: `sync.rs` (the learned **merges**
now — a fast-forward when one side moved, a merge commit when both did,
the counters merged with `merge_artist`, `vectors.jsonl` line by slug
(`embed::merge_index_text`), a card changed on two computers kept here
with the other aside; no more rebase, no more merge driver), `fork.rs`
(`Cd`, `Cp` with its commit made in memory — no worktree, the old one
removed —, `Cu` that **no longer stops**: my card kept, the reference's in
`state/aside/cards/`, `o` in the terminal opens both and settles), `edit.rs`,
`install.rs` (the clone; `gh` forks then forkstify clones with the
protocol gh is set to), `import.rs`, `releases.rs`'s test, `setup.rs` (the
assistant no longer asks for git; an HTTPS address takes an access token,
kept in `state/git-token`, 0600). Authentication: the SSH agent, else a
key of `~/.ssh` without a passphrase; the credential helper, the token,
`gh auth token`. The tests build their repositories with `git2`: 150
pass. **Checked live** on a copy of Joel's catalog in the scratchpad (its
pushes pointed at a local repository): a fetch over SSH from his fork on
GitHub (agent, `known_hosts`), a fetch over HTTPS from the reference and
the merge, clean, `learned/` untouched. **Not checked live**: a push over
SSH or HTTPS to a real remote (the same sign-in as the fetch), the
assistant's three choices clicked through. A clone that still carries the
old merge driver in its configuration is not harmed by it. Done in one
commit rather than six: the steps depended on each other (the aside, the
merge driver gone).

**Next**: the assistant's sound and library steps, settling a card
changed on both sides in the app (slice 3, for both stores now).

## Two catalog stores (2026-12-04)

Settled with Joel before working on installing forkstify for someone
else: [0037](decisions/0037-two-catalog-stores-git-or-the-service.md) —
git **or** the service, per profile, TOML both ways. What it puts first:
a git store that needs no `git` installed (an embedded library in place
of the command line) and no GitHub — the prerequisite of an installation
by a non-developer, before any service.

## Repeat (2026-12-04)

Merged into `main` on 2026-12-04: a loop button in both of the app's players
([0036](decisions/0036-repeat-loops-the-track.md)) — `Command::Repeat`,
`State.repeat`, the replay in `Session::on_track_over`. MPRIS publishes
it as `LoopStatus` and takes `playerctl loop Track`/`None` back. The
terminal: `R` (home too) and `:repeat [on|off]`, `⟲` in the foot.

## Pick up here (2026-12-02)

**Where things stand.** Opening forkstify up to a non-geek audience is
under way, along the sequence of
[design/desktop-app-and-website.md](design/desktop-app-and-website.md)
("Before building"): step 0 (the Spotify library off the fork, the catalog
in CC0 — 0030, 0031), step 1 (the desktop spike: Tauri and librespot work
on Linux and on an Intel Mac, Windows untested) and step 2 (the core's
extraction: `core/` and its frontier, profiles — 0032, 0033, 0034) are
done and on `main`. The sections below, newest first, say how.

**Next: step 3 — the desktop app in autonomous mode**, settled on
2026-12-01 ([0035](decisions/0035-the-desktop-app-svelte-on-the-frontier.md)):
Svelte 5 and TypeScript in Tauri, the frontier's types generated from
Rust, a thread owning the session, `app/` in the workspace, listening
("Mix 5") first. The mockups' second round chose listening "Mix 5" and
artist card "C" (design note, "Second round"). The sub-steps: 3.1 the
skeleton (the app opens the profile, the session, shows the raw state,
playback commands); 3.2 listening; 3.3 home, card C, album card; 3.4 the
first launch; 3.5 languages; 3.6 packaging and SignPath. On a branch,
merged once Joel has tried each.

**Where step 3 stands (2026-12-02).** 3.1, 3.2 and 3.3 are done and on
`main`: 3.3b and everything after it — covers everywhere, editing the
card's links (in a modal), Claude's suggestions on demand, the sticky
header and one-line player, seeking, the learned synced as the terminal
does (0017), and the terminal's gestures — were tried by Joel on branch
`covers` ("les covers sont ok") and merged on 2026-12-02. The app can
replace the terminal for daily listening. **Next**, in this order:

1. What is left of the terminal's gestures: `ta` (why this track), `ti`
   (insert a searched track at a place in the queue), `ae` (the card in an
   editor), `:suggest` over the orphans, switching profile from the app.
2. The catalog's `C` gestures (diff, propose, update) — **waiting on
   Joel's screens**. "My catalog" itself, the list, and "my
   connections", the map, are done (below, 2026-12-04, merged into
   `main` the same day).
3. AI suggestions beyond Claude Code: copy and paste, Codex or Gemini —
   to settle (design note, "AI suggestions: the ways in").
4. 3.4 the first launch (Spotify through the phone without the terminal,
   the profile and the fork), then 3.5 languages, 3.6 packaging.

**My catalog, as a list** (2026-12-04, branch `my-catalog`, merged 2026-12-04, after
Joel's mockup "My catalog A · list"): a `Catalog` question answers every
card as a `CatalogRow` — name, tags, a cover from the discography already
matched (a top's album first; nothing fetched for the list),
familiarity, days since the last play, liked, the first three artists it
is tied to either way (`Tie`: connections first, then links, closest
first) and how many in all, and `changed`: `"added"` or `"edited"`
beyond the reference. That last one is `fork::changed_cards`: `git diff
--name-status` from where the fork last met the reference (`merge-base`),
**without fetching** — what `Cd` would say as of the last fetch; empty in
the local mode. The page, `MyCatalog.svelte`, behind "my catalog" in the
header (no longer greyed): search by name or tag (folded), the four
filters and three sorts, kept while one visits a card and comes back;
each row opens its card, each tie the other's. "Add an artist" goes to
the home's search, which makes the card of whoever it finds.

**A card without a Spotify id, and who an artist is** (2026-12-04,
branch `my-catalog`, merged 2026-12-04). Joel opened Prago Union's "Dezorient Express" and
the page said "not in the discography (yet)" forever: the card had no
Spotify id (MusicBrainz links none for them — 13 cards of his catalog
are so), so its discography, there in `discography/`, could never be
matched, and the page was not told. Now: (1) a card without one gets it
**looked for** (`seek_spotify`, once a session) when it is opened or its
discography is needed — its tops searched on Spotify by title and name,
the artists of the hits whose name is the card's counted, the most found
kept; without tops, the artist search, and only a single exact name.
Found, it is written beside `mbid` (`edit::set_spotify`), committed, and
the discography matched. (2) The album page says **why** an album does
not show (`Reply::NoAlbum`: looking for the id, matching, not known, not
in the discography), waits when something is underway, and otherwise
falls back on the album as Spotify has it — from a journey's row as
before, and now from a card's top (`TrackAlbum`). (3) **"Who is it?"**:
the card shows its MusicBrainz and Spotify pages (`open_artist`, those
two sites only) and takes a pasted link or bare id for either
(`SetIds`, `generate::parse_mbid`, `parse_spotify_artist`): a Spotify id
is written in; another MusicBrainz artist makes the whole card again, as
`:generate <name> <mbid>` does, git keeping the old one. The preview
takes them too — "wrong artist, or none?" — and drafts again from them,
still writing nothing.

**An artist before its card: the preview** (2026-12-04, branch
`my-catalog`; Joel: "aller sur sa fiche en prévisualisation, consulter,
voire écouter, et créer la card si cela me plaît", and yes to "not
interested"). A link to an artist without a card is now clickable — in
the card's links and connections, in the preview's own links — and opens
`ArtistPreview.svelte` in the card's place. `Command::Preview` runs the
same draft a card made at once runs (`generate::draft`, then the
discography), **held in the session, not written** (`previews`); the
`Preview` question reads it: name, tags, origin, years, description, the
tops with their covers and addresses (asked as a card's are, the page
asking again when they come), the releases, its own links, the cards that
point at it, the caveats. The tops go in the queue (play next, add to
queue). "Keep this card" (`KeepPreview`) writes **exactly that draft** by
the card's usual path (vector, commit), with no second round of calls,
and the page turns into the card; "keep it and start a journey" does the
same then starts from it. "Not interested" is the artist's ban (`ab`):
never offered, never played — and now never offered as a **gap** either
(the gaps leave banned artists out, in the terminal too); "take it back"
is a new `ArtistGesture::Unban`. Then the home's collection and search (an
artist without a card, from the learned layer) and the branches' gaps
open the preview too, instead of making the card at once; the collection's
rows carry `key`, the slug the card would have, so the app never spells a
slug itself; the gaps' keys (`f<n>`, `fg<n>`) still make it at once.

**The way back** (2026-12-04, branch `my-catalog`, merged 2026-12-04; Joel: "il manque
souvent des boutons de retour en arrière"): `route.svelte.ts` keeps the
screens left behind (50 at most), each with where it was scrolled to;
`back()` returns there, the scroll put back once the screen has answered.
Every screen shows a quiet "← my catalog" (or the card's name, the home,
listening…) as soon as there is one behind — a grey word over the page,
not a button (Joel: "plus épuré et discret"); alt+← and the mouse's back
button do the same. Opening the screen already up is not a step; the app
opening on what plays is not one either. The album card's own link to
its artist stays only when the way back does not already lead there, and
now reads "<artist>'s card →".

**My connections, as a map** (2026-12-04, branch `my-catalog`, merged 2026-12-04, after
Joel's mockup "My catalog · connections map", and what he asked beyond
it): a `Connections` question answers every tie between two cards as
written (`Edge`: from, to, kind, closeness, note, mine) and the link
types (`kinds`). The page, `Connections.svelte`, behind "my connections"
in the header: the cards from `Catalog`, placed by `lib/layout.ts` — a
force layout written for it (no dependency), 160 ms for Joel's 433 cards
and 803 ties, the places already known pinned, so only new cards move —
and kept in the page's storage per profile; drag an artist to move it,
the map to pan, the wheel or the buttons to zoom, "whole map" to fit,
"rearrange" (asked twice) to place everything again; find an artist by
name; pick one to see its links and connections, start a journey or open
its card; shift-drag from one artist to another, or "connect to another
artist" then a click, opens the link editor (`Link` or `Connect`,
written in the first one's card); a line clicked tells the tie — type,
closeness, sentence, whose card, said back or not — and changes or
removes it. `audience` stays off the map (0026). Then (Joel, the same day): ctrl-drag
(cmd on a Mac — ctrl-click is the context menu there) moves an artist
with everyone it is tied to on the map as shown; the map's gestures stay
listed at the foot of the side panel.

**3.1, the skeleton** (2026-12-01, branch `desktop-app`): `app/` joins
the workspace (not its default members: the terminal's build and tests
do not see it). `app/src/main.rs` — one thread with its runtime and
`LocalSet` opens the session as the terminal does (the profile's catalog,
its learned layer woven in, the tail, librespot, the web API) and runs
the loop: commands from the page (`send`, answered with `Applied`), the
jobs, librespot's events, a tick each second; after each, the whole
`State` and the notices go out as Tauri events (`state`, `notice`;
`failure` when the session cannot open). The core's frontier types derive
`ts_rs::TS` behind a `ts` feature, generated by `app/build bindings` into
`app/ui/src/lib/bindings` — 21 files. `app/ui` — Svelte 5, TypeScript,
Vite; `src/lib/frontier.ts` wraps `send` and the events; `App.svelte`
shows the state raw: what plays and the needle, previous / pause / next,
resume, start from an artist's slug, the journey with ✕ on queued rows,
the branches and gaps with their numbers, let forkstify choose, other
branches, the notices as JSON. `app/build` builds the types, type-checks
the page (`svelte-check`), builds it, then the binary. Not yet: the
learned layer's commits (the terminal's autosave commits what the app
wrote — do not run both on one profile at once), the answers (3.3),
MPRIS. Tried by Joel ("ça marche") and merged into `main`.

**3.2, listening as "Mix 5"** (2026-12-01, tried by Joel — "ça marche"
— and merged into `main`): the state gains `rows` and `branch_rows` (`TrackInfo`:
album, cover, plays, liked, Spotify address — from the harvested tail and
the learned layer) and `journey` (seed, forks, artists traversed,
comfort). The tail keeps each album's cover (about 300 px) in the
machine's cache, and the match rule moves to 3, so the caches refill as
they are met. The page: the design system's tokens (`app/ui/src/styles`,
tokyo-night), the app's own wording of reasons and notices
(`app/ui/src/lib/wording.ts`), and four components — the header with the
comfort dial, what plays (cover, reason, needle, previous / pause / next,
like, less often, never again, +1 encore), the journey as a playlist
(click goes back or ahead, × removes a queued row, the horizon), the next
fork (branches as cover mosaics with their chain, reason and tracks,
other branches, let forkstify choose, the artists without a card with
"make its card"). Space plays and pauses; the last notices show at the
bottom. Not yet: the relevance gauge of the mockup (the engine's weight
has no scale to show yet), "listen on Spotify" and the artist link (with
the card, 3.3), the shortcuts dialog.

**3.3 is cut in two.** 3.3a (2026-12-01, tried by Joel — "ça marche"
— and merged into `main`): the three screens in reading, with their simple gestures.
The core answers **questions** (`core/src/screens.rs`, 0033 §3: `Question`
→ `Reply`, read-only, answered at once): the home (the saved journey, the
doors in the order comfort decides, the liked collection), the collection
filtered by name, an artist's card (tags, description, tops with their
album, links and connections with their closeness, releases with covers
and what the engine draws from them — the discography harvested behind
when missing), an album (tracks in order, top / liked / tail, the other
releases). The regulars are drawn once per launch by the session
(`doors::regulars_of`, shared with the terminal). A command joins:
`StartDrawn`, "start at random", a door drawn as comfort weighs them. The
app gains `ask` beside `send`, and tells the page `discography` when a
watched artist's discography arrives, so the card asks again. The page
gains a route (listening, home, artist, album): artist and album names
open their card everywhere; a card starts a journey from the artist, a
top, an album or a track, likes or bans the artist, and on an album
toggles a top (`SetTops`), likes or bans a track. The home's search looks
in the catalog only — Spotify's search waits for its answer to be
serializable. 3.3b follows below.

**Covers everywhere, and the journey's columns** (2026-12-02, branch
`covers`, merged into `main` the same day; Joel's first remarks on 3.3a). A row's cover came only from the
artist's harvested discography — slow, one artist at a time — so most
queued and branch rows had a disc. The session now fills the gap by track
address: `fetch_art` (after each turn of the app's loop) and the artist
card's tops ask `GET /v1/tracks?ids=` fifty at a time for the rows whose
tail has no cover; a row with no address yet is resolved first (the
resolution cache keeps it, it would be at play anyway). Album and cover go
to `art-cache.json` in the shared cache — this machine only, Spotify
Content (0030). A failed call is not asked again before the next launch;
the card on show hears `discography` and asks again when covers arrive
(`Answer::Covers`). The journey's right-hand block (source, plays, heart,
×) has fixed columns on every row, × or not, so the album column lines up;
the header reads home, then listening. To try: the batch tracks endpoint
was not checked against the shared client id beyond `albums?ids=`, which
works.

**3.3b, editing the card** (2026-12-02, branch `covers`, after Joel's
"enchaîne sur la suite"). Three commands join the frontier: `Link` (a link
written in a card — added, or the one there changed in place, an
`audience` line promoted as 0026 says — committed, the card in memory
following: `edit::replace_link` beside `add_link`), `Unlink`
(`edit::remove_link`), `Decline` (a guess dismissed, `learned`'s
`declined`, as `aS`'s `x`). The artist card's reply gains `guessed` — the
five nearest cards in the vectors that no link joins either way, not
dismissed nor banned, with their cosine and shared genre tags — `kinds`
(the link types and their default closeness, `mine` and `audience` left
out), and on each link `personal`: not in the reference's copy of the
card as is (`fork::reference_card`, a `git show` of `upstream/main`, no
network), hence proposable. The page shows the three groups of the
design note — guessed for you (keep → the link editor, as a card link or
a connection; dismiss), links (edit, confirm an `audience` line, ×, the
mark "yours"), my connections (edit the closeness, ×) — and "add an
artist" under them. **Undo** is the last change on the card, taken back by
the inverse command (`Unlink` for a new link, `Link` with the old values,
`Connect`/`Disconnect`), itself committed — the history keeps both; a
dismissal and an `audience` line confirmed are not undone. The album card
gains "← back to" its artist (Joel: he had not thought of clicking the
name). **Left for later**: proposing from the app (its own screen, to
design), the reference's links removed here (only additions and changes
are marked). The guesses moved under the links and the connections (Joel).

**Claude's suggestions on the card** (2026-12-02, branch `covers`, Joel:
"ok pour la 1", on demand as `aS`, never when a card is shown — tokens).
`aS`'s logic — the prompt, `claude -p` with no tool and the JSON schema,
the filter, the waiting list `suggestions.json` — moves from
`src/suggest.rs` to `core/src/suggest.rs`; the terminal keeps its screen
and now files in the session's list (`Session::suggestions`), the same as
the app's. A `Suggest { slug }` command calls Claude Code in the
background (`Job::Suggested`, `Answer::Suggested` reloads the card,
notices `Suggested`, `NothingToSuggest`, `SuggestFailed`); writing a link
or a connection, or dismissing, settles the proposal. The card's reply
gains `proposed` (what waits for this artist, still untied, not dismissed
nor banned), `asking`, and `agent` — `claude` found on the `PATH`, no
setting yet while it is the only agent. The page: "ask Claude" (or "ask
Claude again") at the head of "guessed for you", the proposals first
with their type, reason and lean, keep → the link editor seeded with
them, dismiss; the vector guesses follow, an artist already proposed not
repeated. To try: the app launched from the menu may not have
`~/.local/bin` on its `PATH`. Next for this: Codex CLI, then copy and
paste (design note).

**The header and the player stay in sight** (2026-12-02, branch
`covers`): the header sticks; a one-line player (cover, title, artist,
previous / pause / next, like, the needle as a thin line) sits under it on
every screen but listening, with "↩ listening", and on listening takes
the full player's place once it has scrolled away (design note, "The
player while scrolling").
The branches' column sticks too, under the bar, from "fork in n tracks"
down — scrolling on its own when taller than the window (Joel).
A journey row's album opens its album card, as on what plays (Joel).
The needle of what plays is a slider: a click goes there, ← → five
seconds (`Seek`, librespot's `seek`); a top on the artist card has its
heart (`Track` `Named`, `Like`).

**The app syncs the learned as the terminal does** (2026-12-02, Joel —
0017 applied): `sync::pull` before the catalog is read (said in a
`Synced` / `SyncFailed` notice), every ten minutes the learned committed
if it moved and pushed in a thread, a refused push followed by
`sync::resync`; closing the window keeps the journey, stops the sound,
commits and pushes, then exits. The journey is saved after every command
and sound event, so "resume" brings back the app's. Running the terminal
and the app on one profile at once stays unwise (two writers of the same
files).

**The link editor is a modal, and the app catches up with the terminal**
(2026-12-02, branch `covers`, Joel — covers confirmed fine). Writing a
link, editing one, keeping a guess or a proposal opens one modal, as the
mockup "Artist card C · add an artist" draws it: which artist, keep it as
a connection or a link, the type, the closeness, the reason, how it will
read at a fork. Then the terminal's gestures, the catalog's `C` aside
(their screens are Joel's to prepare): `fw` wander, `fu` back a branch
and `:size` (tracks per branch — the frontier's comments said "branches",
corrected) in the fork's column; play next / add to the queue on tops and
album tracks (`Queue`, notice `Queued`), ▴ ▾ on queued rows
(`MoveQueued`); the home searches Spotify too (`Search`, the app emits
`searched`; `Found` exported to TypeScript), a track whose artist has no
card makes it first then starts (`MakeCard`, `CardReady` handled by the
app: the journey starts, or the card opens), "make its card" on a
collection artist without one; the media keys (MPRIS moved into the core,
Linux only, `Mirror` shared with the terminal); the keyboard grammar and
its table (`?`, `lib/keys.ts`, `docs/keybindings.md` "In the desktop
app"). Then `tg`/`ag` — a `search_web` command opening the system's
browser as the terminal does (`xdg-open`, `open`, `start`: no plugin for
one call), on the keys and a "web" button on the card — and `tA`'s Spotify
side: an album link of the journey or of what plays carries its row; when
the discography does not hold the album, the album card sends
`SpotifyAlbum { row }` (`Session::spotify_album`, `fetch_album`) and shows
the `spotify-album` the app emits — "as Spotify has it, not in the
discography", play next / queue, start when the artist has a card.
Not yet: `ta`, `ti`, `ae`, `:suggest` over the orphans, switching profile
from the app.

**On another machine, once**, after `git pull` (both repositories):
`forkstify --profile joel` from a terminal — the layout from before
profiles moves into the profile `joel` (0034), and the Spotify device
becomes "forkstify · joel"; `:library` if that machine never harvested the
library since 0030. `bin/dev-install` makes the new version the one that
runs. The build image is unchanged; the spike's is
`spikes/desktop/Dockerfile`.

**How the work goes** (Joel, 2026-11-29):

- A long, multi-step piece of work goes on **a branch**; each slice is
  committed and pushed there, and **merged into `main` only once the tests
  pass and Joel has tried it**. Short, finished things go to `main`.
- Joel is **the only user for now**: no transition layer, no
  compatibility kept for other installations — a migration only when it
  is Joel's own data (his profile, his two machines).

## The desktop spike: Tauri and librespot (2026-11-29)

Step 1 of the sequence in
[design/desktop-app-and-website.md](design/desktop-app-and-website.md):
[`spikes/desktop/`](../spikes/desktop/README.md), a Tauri 2 project apart
from the application — one window that connects from the phone (zeroconf
discovery), opens a session, plays a track, and prints the player's events.
librespot runs on a thread of its own with its own tokio runtime, the page
talks to it through a channel. The lockfile starts from the application's:
a fresh resolution pulls two `vergen-lib` and breaks `librespot-core`'s
build script. **Compiles on Linux** in its container (`spikes/desktop/build`,
7 min); the workflow `desktop spike` builds and bundles it, unsigned, on
Linux, macOS and Windows — all three green.

**Works on Linux** (Joel, 2026-11-29): the phone finds it, the session
opens, the track plays. Two obstacles first, both in the application too:
libmdns announced every interface's address on every interface, a Docker
bridge's 172.18.0.1 included, which the phone could not reach; and the
phone's connection to librespot's random discovery port was dropped by
Omarchy's ufw (seen in the kernel log). Fixed in the spike and in
`src/sound.rs`: announce the outgoing interface's address, listen on **TCP
port 57500**; the setup and the home say which port a firewall must let
in. Joel allowed it from the local network.

**Works on macOS** (Joel, 2026-11-29, an Intel Mac on macOS 26.6.2): the
first bundle was arm64 only — "not supported on this Mac" — so the
workflow now builds a **universal** one (`universal-apple-darwin`, 11 MB).
Gatekeeper, unsigned: **no "Open Anyway" button** in Privacy & Security;
only `xattr -dr com.apple.quarantine` in a terminal let it open. A
non-geek cannot get through that — the case for the Developer ID once Mac
users come. **Windows has no tester yet**: it builds and bundles, nothing
more is known. Step 1 is done but for Windows; next is step 2, extracting
the core.

**Step 2, first call** (Joel, 2026-11-29): the core is a library driven
only by commands and events, the daemon later as a transport
([0032](decisions/0032-the-core-is-a-library-behind-commands.md)), and
the frontier's shape — intentions with explicit targets; whole state,
events, replies; structured reasons and notices, no English beside them;
MPRIS a client; migration by slices
([0033](decisions/0033-the-shape-of-the-core-frontier.md)). Next: the
workspace split, then the first slice, playback and the queue.

**On the branch `core-extraction`** (Joel's call: `main` stays the daily
binary; each slice merges once the tests pass and Joel has tried the
terminal):

- **The workspace split**: `core/` (`forkstify-core`, the 17 domain
  modules) and the terminal binary in `src/`, which imports them under
  their old names. A move; the same 150 tests pass. `Learned::blank` is
  reachable from the terminal's tests through the core's `test-support`
  feature.
- **Slice 1, step 1 — the timeline** (`core/src/timeline.rs`): past,
  current, queue, and the rules `listen.rs` computed by hand (rows along
  the axis, 0020's target, moving and removing queued rows, jumping to a
  row). One fix on the way: jumping ahead now keeps the past in order. 158
  tests.
- **Next, step 2 — the session**: the resolution of a stop, the
  background jobs, the sound, the pause and the reconnection are bound
  together in `load_stop`, `on_job` (360 lines) and the event loop; they
  move into a core `Session` that owns catalog, learned layer, tail, web
  API, sound and timeline, the terminal keeping only its screen fields.
  Notices (`say!`) become the session's structured events on the way.
- **Step 2 done** (2026-11-29, on the branch): `core/src/session.rs` owns
  the journey's state — catalog, learned, tail, web API, sound, timeline,
  rounds, branches and gaps, pause, needle, warm-up, reconnection, the
  background jobs (`When`, `After`, `Job`) — and 50-odd methods, playback
  among them (load, advance, back, end of track, pause, auto draw, take a
  branch, harvests, reconnection). `core/src/notice.rs`: structured
  notices, worded by `src/wording.rs` with the terminal's lines unchanged
  (tested); 20 codes so far, the other ~140 `say!` still in `listen.rs`.
  `:suggest` keeps a channel of its own in the terminal.
- **Step 3 done — the frontier of slice 1** (`core/src/frontier.rs`):
  `Command` (toggle, play, pause, stop, next, previous, jump to a row,
  move or remove a queued row), `Applied`, and `State` (the axis, pause,
  loading, needle). The terminal's keys, **MPRIS** (now a client, 0033 §6)
  and the drawing of the axis and the bar go through it. `listen.rs`:
  6,100 → 4,800 lines. 161 tests.
- **Slice 1 tried by Joel and merged into `main`** (2026-11-29). One
  change asked on the way: Enter on a played track goes back in time —
  it plays in its place, what came after returns to the head of the
  queue.
- **Slice 2 — branches and encore** (2026-11-29): `Fork`, `GenerateGap`,
  `Reroll`, `Wander`, `ForkUndo`, `Auto`, `Encore` (its row explicit, 0020)
  in `frontier.rs`; `State` carries the branches, the gaps and the wander,
  and the branch column is drawn from it; nine methods moved to the
  session, their messages notices (40 codes now). `listen.rs`: 4,550
  lines. Tried by Joel and merged into `main`. **Left open: the reasons**
  — of branches, queued tracks and gaps — are still English sentences
  built by the engine (`engine.rs`'s labels, `Head.reason`,
  `Missing.why`); 0033 wants them structured before the desktop app can
  word them. Next: that, then slice 3, the `t` and `a` gestures.
- **Reasons structured** (2026-11-29, on the branch): `core/src/reason.rs`
  — `Link` (type, note, shared tags), `Via`, `Backed`, `Close` (cosine,
  shared tags), `Universe`, `WanderTo`, `WanderFar`, `Gap`, `Inserted`.
  `Branch.reason`, `Head.reason`, `Missing.why` and `After` carry it; the
  engine no longer holds the link-type labels — `src/wording.rs` does,
  and words every reason as before (the terminal's screen tests pass
  unchanged, a new test covers the composed ones). The column's gauge
  reads the link type from the value, no longer from the sentence. A
  saved journey from before does not load (its reasons were strings):
  `r` offers nothing until the next one is saved. Tried by Joel and
  merged into `main`. **Next: slice 3, the `t` and `a` gestures.**
- **Slice 3 — the `t` and `a` measurements** (2026-11-29, on the branch):
  `Command::Track { row, gesture }` (like ⇄ unlike, skip, ban, mark, door)
  and `Command::Artist { aim, gesture }` (like, skip, ban), `Aim` being a
  row of the axis or a card named outright — the home's collection.
  `Session::under_needle` and `report` (an edit's commit) move to the
  core, with fifteen notices. The interface gestures stay in the
  terminal, the desktop app doing them its own way: `tg`/`ag` (the
  browser), `ta` (the about overlay), `ti` (the search), `tA`/`ad` (the
  discography modal), `ae` (the editor), `aS` and `ac` (their screens).
  A skip at the home no longer takes a stale highlight out of the queue.
  Tried by Joel and merged into `main`. **Next: slice 4, the catalog
  edits.**
- **Slice 4 — the catalog's edits** (2026-11-29, on the branch):
  `Connect`/`Disconnect` (`ac`, the connections of one's own, also from
  the suggestion screen), `SetTops` (the discography's `T` and its
  edits), `CardEdited` (after `ae`: the editor is the terminal's, reading
  the card again and committing it the core's), `Catalog` (`Cd`, `Cp`,
  `Cu`, `catalog_busy` with them), `Generate` (`:generate`, its words
  parsed by the terminal), `Queue` (the discography's `e`, `a`, `ti` and
  the search's enter). The discography's `tl`/`tb` reuse `Track`, aimed
  at a track named outright (`TrackAim::Named`). `Stop` and `Head` derive
  `Debug` and `PartialEq`. Modals keep their own line: the session's
  words go there instead of the toast (`take_words`). Left in the
  terminal: `:suggest`'s card link (`accept_link`, which needs Claude
  Code), and the display of a catalog gesture's answer in `on_job`.
  Tried by Joel and merged into `main`. **Next: slice 5, home and
  setup.**
- **Slice 5, steps 1–3** (2026-11-29): `core/src/journey.rs` — the seed
  (`Seed`, the terminal's `Choice`) and the saved journey (`Saved`, its
  `LastSession`); `Start`, `StartAlbum`, `Resume` are commands, the
  session clearing and keeping the journey. `core/src/doors.rs` — the
  home's doors (regulars drawn once per launch, never played or
  neglected, the track seed, their order by comfort, the weighted draw),
  blocks and reasons as values (`Block`, `Why`) worded by the terminal;
  and the collection (`Artist`, `Order`), the terminal only saying the
  age. Tried by Joel and merged into `main`. **Left in slice 5: the
  search** (the Spotify query and the catalog's, answered as a reply)
  **and the setup's operations** (clone or fork, git identity, the
  authorizations, the library and playlist harvests, the coverage —
  `setup.rs` mixes them with its screens). **Then `on_job`**, the jobs'
  answers (360 lines, still in the terminal), before the profiles.
- **Slice 5, step 4 — the search** (2026-11-29, on the branch):
  `core/src/search.rs` — `Hit`, `Note` (a card's links and tops, a known
  title's like and plays, a Spotify track's album, year, length and
  whether its artist has a card), `Found`; `search::catalog` (artists
  first, then the titles the cards know, folded), `search::spotify` (the
  answer matched against the cards), `search::stop_of`;
  `Session::search_spotify` and `Command::Search`. The modal keeps the
  typing, the cursor, `ac`'s drawn connections and its own glyphs;
  `wording::found` says a note as before. Tried by Joel and merged into
  `main`. **Next: the setup's operations.**
- **Slice 5, step 5 — the setup's operations** (2026-11-29, on the
  branch): `core/src/install.rs` — `git`, `gh` and `gh_state`, the
  remotes, the git identity read and written (`set_identity`, `--local`
  only), `Cloner` and `clone_catalog` (clone or fork, then local mode,
  `upstream`, the merge driver, the catalog's path), and for the
  coverage `adopt_draft` (a generated card written, its `audience` links
  checked, taken in) and `texts_of` + `vectorize_and_commit` (the batch's
  vectors, one commit). The authorizations, the library and playlist
  harvests, the comfort and the coverage list were already the core's.
  `setup.rs` keeps its seven screens, its navigation and the progress
  loop: 1,300 → 1,160 lines. These are the autonomous mode's operations;
  the hosted service will bring its own first step. Tried by Joel and
  merged into `main`: **slice 5 is done.** **Next: `on_job`** — the jobs'
  answers, still in the terminal — **then the profiles, then closing the
  core** so the frontier is its only public surface.
- **`on_job` in the session** (2026-11-29, on the branch):
  `Session::on_job(job, watching)` handles every job — a resolved track,
  a harvested discography, a generated then vectorized card and what was
  meant for it (a branch, a gap), a catalog gesture's result (the
  catalog reloaded after an update), MusicBrainz's releases — and says it
  in 25 more notices. What only the screen can do comes back as an
  `Answer`: the album modal, the search's Spotify results, a discography
  to show again or stopped, a card ready to play, open or offer, the
  diff, the proposal and its question, the conflicts. The terminal's
  `on_job` is now six lines and `on_answer` draws. `watching` tells the
  session which discography the screen has open. Tried by Joel and
  merged into `main`. **Next: the profiles** (one core per profile, 0033
  §7), **then closing the core.**
- **Profiles, step 1 — the paths** (2026-11-29, on the branch): decision
  [0034](decisions/0034-profiles.md). `core/src/profile.rs`: the active
  profile, its config, data and state folders, the shared cache, the
  list, the last used; `profile::open` at launch (`--profile`, else the
  only one, else the last used). Every path goes through it —
  `config::state_dir`, the config file, the catalog's default place, the
  saved journey; the resolution cache moves to the shared cache. The
  layout from before migrates once into the profile asked, the catalog's
  path in the config following (tried in a sandbox home); without
  `--profile` it says so and stops. The Spotify device is "forkstify ·
  <name>". Next, step 2: the choice screen, `:profile`, `:profile new`.
- **Profiles, step 2 — choosing and switching** (2026-11-29, on the
  branch): `src/profiles.rs`, "who is listening?" at launch when there
  are several and none was asked, the active one highlighted. `:profile`
  opens that screen, `:profile <name>` switches, `:profile new <name>`
  creates one: the session closes as for `:setup` — sound stopped, the
  journey kept, the learned committed — and `main` opens again on the
  other profile; one without a catalog walks its setup, as a first
  launch does. `setup::Replay::Profile` carries it. Not done yet: the bar
  widget and MPRIS saying the active profile; the engine's `[tuning]` is
  read once per process, so a switch keeps the first profile's. Tried by
  Joel and merged into `main`. **Next: closing the core** — its internals
  private, the frontier its only public surface (0032).
- **Closing the core, level 1 — no write outside the commands**
  (2026-11-30, on the branch). The inventory: 24 commands through
  `handle`, five kinds of writes outside them, a few hundred reads, some
  thirty direct method calls, core modules used for the screens. Joel
  chose level 1 of three. Every field of `Session` is `pub(crate)`; it is
  built by `Session::new`; the interfaces read it through accessors
  returning shared references (`catalog()`, `learned()`, `timeline()`,
  `tail()`, `comfort()`…) and change it only through commands or named
  intentions: `Comfort` and `Size` commands, `on_sound_event` (librespot's
  events, moved from the terminal's loop), `close`, `pick_one`,
  `open_pull_request`, `link_written`, `decline`, `cached_uri`,
  `fetch_album`, `reload_catalog`, `forget_tail`, `Place::At`, and
  `ArtistGesture::Unlike`. The home's collection no longer writes the
  learned layer: its measures come back as `Outcome::Measure`. The
  compiler now refuses an interface that would change the core behind the
  frontier. Levels 2 (serializable views instead of references, for a
  daemon) and 3 (the discography modal's model out of the core) wait for
  a need — noted in the design note. Tried by Joel and merged into
  `main`. **The core's extraction is done** — step 2 of the sequence in
  the design note. Next in that sequence, step 3: the desktop app in
  autonomous mode, on this frontier.

## The Spotify library stays on the machine (2026-11-29)

Step 0 of the sequence in
[design/desktop-app-and-website.md](design/desktop-app-and-website.md).
Decision [0030](decisions/0030-the-spotify-library-stays-on-the-machine.md):
the setup's harvest moves from `learned/library.toml` to the state
directory, `library::migrate` moving a copy left in the catalog on first
read (two tests); `classement.json` and the five `artistes-*.json` leave
Joel's fork; the history is not rewritten; `learned/artists/` stays in the
fork, the README now saying a fork is public, its learned layer with it.
Tests pass (150). Not yet tried in the real application: Joel installs it
and launches once, so the fork's `learned/library.toml` moves out; on the
other machine, `:library`. Then the licence, the other half of step 0:
**CC0** ([0031](decisions/0031-the-catalog-is-cc0.md)), a `LICENSE`, and a
section in the catalog's `README` and `CONTRIBUTING`. **Step 0 is done;
next is step 1, the proof of concept — Tauri and librespot on macOS and
Windows.**

## Opening forkstify up: a desktop app and a website (2026-11-28)

Design only, nothing coded. To reach people the terminal puts off — and
independent music professionals — Joel set the shape: **a local desktop
app plays** (librespot, as today; Tauri as the direction), **a hosted
service shows** (accounts, catalogs, profiles, patches) and never calls
Spotify's API; **the terminal version stays**, one core for both. Patches
are a layer composed at load time; what you listen to is private by
default; free, funded by donations. The direction for storage drops git
for the service's accounts in favour of layers (reference + patches + my
edits + learned), which would supersede 0008, 0016, 0017 and 0025 when
recorded. Mockups of both interfaces exist (direction B for the app).
Everything, decided and open, is in
[design/desktop-app-and-website.md](design/desktop-app-and-website.md) —
including a problem of today's product: `learned/` carries the Spotify
library harvest and is pushed with the fork.

## The track's album: `tA`, and `ad` aimed (2026-11-17)

Asked by Joel after "Nature Boy" by Lisa Ekdahl, played from a search,
whose album `ad` did not show. The cause was the match, not the file:
Spotify titles the album *Back To Earth (feat. Patrik Boman & Ronnie
Gardiner)*; `album_key` now drops a trailing `feat.`/`ft.`/`featuring`
credit, and the match cache carries a rule version (`MATCH_RULE = 2`), so
every artist is matched again at its next need. Then, in
[keybindings.md](keybindings.md): **`tA`** (Joel chose the capital, `ta`
being taken) opens the discography on the track's album, the cursor on
the track; when the discography does not hold it, the Spotify album alone
(`Explore::alone`, two calls behind as `Job::Album`), nothing written to
the catalog. **`ad` while listening** opens on the targeted track's album
the same way (`Explore::aim`, landing once a pending match arrives). The
modal's rows now carry their uri: what is queued from it plays that very
recording. Not yet tried in the real application.

## Pick up here — the discography, ready to code (2026-10-20)

The nine questions on the discography and new releases were settled by
Joel on 2026-10-20: the file, its harvest and its Spotify match in
[0028](decisions/0028-the-discography-file-and-its-match.md) (completing
[0027](decisions/0027-the-discography-is-catalog-material.md)) and
[0029](decisions/0029-soundtracks-and-several-artists-in-a-discography.md)
(soundtracks kept, several MBIDs per file, `ad` harvests a card with no
file — after a measure on Joel's 276 artists: none missing from
MusicBrainz, the holes were soundtracks and split projects), the list
and the boost in [design/new-releases.md](design/new-releases.md)
("Decided on 2026-10-20"). Nothing is coded yet, and nothing waits on Joel.

**Coded on 2026-10-20 — `forkstify discography [catalog] [--artist
<slug>]…`** (`src/releases.rs`). Every card with no file yet, or the ones
named; MusicBrainz in a few calls per artist — the release groups by pages
of 100 (`inc=url-rels` for the Spotify links), then the official releases
**with their recordings**, about fifty a page, the earliest of each group
giving the tracks (Eels: 5 calls, not 120). The projects of 0029 §3 come
from an `artist-rels` lookup. A group with **no official release** —
promos, bootlegs — is left out: no track list to take, never on sale (15 of
the Velvet's 28 groups, 8 of Eels' 63). Video media of a deluxe are not
discs. The file is written whole (a `.partial` renamed), commits go by 25
through `sync::commit_folder` with `Forkstify: discography`, and what an
interrupted run wrote goes into a commit of its own at the next start.
The Spotify links come from the **releases**: MusicBrainz puts them there,
rarely on the group — a first full harvest of the reference (2026-10-20)
wrote 16,017 releases and not one link; read from the releases
(`inc=url-rels` on the same browse, no extra call), Eels went from 0 to 28
of 55, Fontaines D.C. 19 of 33, the Velvet 6 of 13. `Card` now reads
`mbid`. Tried on a copy of Joel's fork: Boo 2, Eels 55,
Hope Sandoval 12 (with the Warm Inventions), Lionel Limiñana 5
(soundtracks), Michel Cloup 12 (with the Duo), the Velvet 13, Traband 8 —
about 10 s an artist, so **the whole reference (408 cards) is a little over
an hour**. Not run on a real catalog yet.

**Next, in this order**:

1. ~~Harvest the reference~~ — **done on 2026-10-20**: 401 discographies
   pushed to `aropixel/forkstify-catalog` (18 commits, `validate` clean,
   10 MB) — 16,017 releases, 85,916 tracks, **6,134 releases with a
   Spotify link** (38 %), 16 artists with their projects gathered
   (Patti Smith Group, Neil Young & His Electric Band, five Count Basie
   formations…), 2 cards with nothing kept (Caballeros del Plan G,
   Guilhem Valaye), 6 with singles only. Georges Bizet's file was removed
   by hand before the push (Joel's call — the composer question is open in
   [design/new-releases.md](design/new-releases.md)). About 14 s an
   artist, two hours for the whole. The largest: The Rolling Stones 473,
   Snoop Dogg 439, Ella Fitzgerald 184 — MusicBrainz's word, kept. Joel's
   fork gets them with `Cu`. Along the way: the build image had lost
   `git`, and `fork.rs`'s test on real repositories was skipped silently;
   rebuilt. `validate`, `Cp` and the reference's two workflows take
   `discography/` (an added discography merges on its own, like an added
   card — flagged to Joel).
2. ~~A card born with its discography, `ad` harvests a card with no
   file~~ — **coded on 2026-10-20, to be tried by Joel**. The generation's
   background job harvests the discography right after the draft
   (`Draft.mbid`, `Draft.discography`), `adopt` writes it into the card's
   commit, and a regeneration that changes the artist removes the old
   file; a harvest that fails is a caveat on the done line ("no
   discography (…)"), the card is born anyway. `ad` on a card with no
   `discography/` file harvests it behind (`Job::Released`) and commits it
   alone — `releases::commit_one`, `Forkstify: discography`; what plays in
   the modal is still the Spotify tail until step 3. Along the way, a
   card the pipeline writes is now committed with **`Forkstify:
   generate`** (0025) — it carried `edit` since the beginning (88 commits
   in Joel's fork); `Edit.kind` says which.
3. ~~The tail read from `discography/`~~ — **coded on 2026-10-20, to be
   tried by Joel** (not tried live: forkstify was running, and a test of
   ours would have rotated its refresh token). `spotify::discography` now
   takes the releases of the file: **every** page of the artist's albums
   and singles (`next`), the match of 0028 §5 (`discography::match_albums`
   — MusicBrainz's own link first, then the title with its editions
   dropped, the date only between two releases of one title, the original
   ahead of a deluxe, the same kind, the nearest year), then the tracks of
   the matched albums by twenty — the whole Spotify edition, dated and
   titled by the release, with `disc`. A call that fails keeps what came
   (`complete = false`) instead of ending the harvest. The cache changes
   format (`{complete, tracks}`). **Fixed the same day on Joel's first
   try** (`ad` on Radiohead stayed on "loading" for minutes): the old
   caches were dropped, so every artist of every branch was matched again,
   each match ~2 min on the shared client id (one call per ~20 s), all
   through the one `WebApi` lock — `ad` and the tracks to play queued
   behind them. Now the old caches are **converted** with no call
   (`Tail::convert`, `from_legacy`: their albums matched to the releases by
   the same rules, kept incomplete so the real match follows), the lock is
   held for the token only (`WebApi::discography` takes the `Arc`), and
   **one background match at a time** — a quiet one is not launched while
   another runs; what the listener asks for always goes. And `ad` **shows the
   releases of `discography/` at once** (Joel's ask, same day):
   `discography::view` lays the releases the tail does not cover yet
   beside it, with no uri — dimmed, "… matching" on the album line,
   playable by the title search —; the match fills them in when it lands,
   and once it is complete a release Spotify does not have is not shown,
   as for the new releases (Joel's 2026-10-20 call). Its age is the
   file's, against `spotify_match_days` (30, `[tuning]`, in
   `docs/tuning.md`): past it, or incomplete, the old tail plays on and the
   match runs again behind. A card with no file asks MusicBrainz first
   (`release`), and the match follows its commit. `ad` orders a record by
   (disc, number).
4. **The watch and the list**: MusicBrainz per artist by score band,
   `Forkstify: release`, only what Spotify plays, the freshness boost
   (linear, ×3 → ×1 over 6 weeks), `x` to dismiss; then discovery routes
   1, 2 and 4.

**Two bugs of `Cu`, found by Joel's first update with the discographies
(2026-10-20)**: (1) the reference dropped its `learned/` on 2026-09-20,
and merging that removed, in the fork, the six learned files untouched
since (`mbid.json`, `faits-mb.json`, three artists, a playlist) — the
merge now runs `--no-commit`, `fork::keep_our_learned` puts `learned/` back
exactly as before, then it commits; `resume` does the same for a merge
stopped before the fix. Joel's six files were put back by hand before
the merge was completed. (2) `o` opened a conflicted card with
`xdg-open`, which runs nvim in forkstify's own terminal: `:wq` quit
forkstify, and the relaunch fell on the setup because two cards still
carried their markers (`Catalog::load` fails → setup). `o` now hands the
terminal to `$EDITOR` like `ae` (`Live::in_editor`) and adds the card once
it reads with no marker. The three conflicts (Blondie, Eels, Cigarettes
After Sex — a link of Joel's beside lines the reference changed) were
resolved keeping his links.

**Then a third, the same evening — the sync at start.** Joel relaunched
while the update I had completed by hand was not pushed: `sync::pull`
rebased it (`git pull --rebase`), which replayed the reference's whole
history flat onto the fork's origin and stopped at its first commit
(`d9feef5`, the removal of the reference's learned) — the catalog left
mid-rebase, HEAD detached on the pre-update state, "⇅ offline" on screen
for any error. The session ran on that: every `ad` harvested MusicBrainz
anew (13 files, identical byte for byte to the reference's — the
deterministic writing paid off), a `Cu` merged again, and the ten-minute
learned commit recorded the six files the stopped pick had removed. Fixed
by hand (rebase aborted, `main` pushed; nothing of the detached line was
new) and in the code: a pull that fails is undone (`rebase --abort`,
`merge --abort`), an unpushed merge is pulled with `--no-rebase`,
`commit_learned` refuses while a merge or a rebase is stopped
(`sync::in_progress`), `fork::finish` pushes, `:sync` is now the full
round (`sync::resync`) and updates the status line, which says the reason
(`sync::failed`). A test replays the case on real repositories. And `ad`
gained `J`/`K` and page down/up, album to album (the escape reader now
reads a sequence with parameters to its end).

**`ad` shows every record whole** (Joel's call, 2026-10-20, over "albums
whole, singles trimmed" and "keep the rule"): Beatles VI showed 5 of its
11 songs — the screen kept one line per song, under its first album, a
rule from the Spotify-only tail, which served each song five times; the
other six were filed under Beatles for Sale, and `a`/`A` would have played
five. `Explore::build` no longer dedups; `summary` counts songs (by
normalized title), not copies.

**Two more from the Velvet (2026-10-20).** (1) Its first album showed
each song four times when `ad` opened, then not: the converted old cache
held only the 45th-anniversary deluxe (stereo, mono, alternates), until
the real match chose the original. `from_legacy` now keeps one copy of
each song, the plainly titled first. (2) Read in its cache: the 1967
single *White Light/White Heat* had taken the album's tracks and the 1968
album had none — between two releases of one title, `match_albums` ruled
by the year before the kind, and Spotify dates an album by its reissue.
The kind decides first now. **Then the legacy went** (Joel: "I am the
only user for now — if it suits us, we drop the legacy"): no conversion of
the pre-0027 caches (`from_legacy`, `Tail::convert`), no version of the
rules in the cache; an old-format file is simply not read, and Joel's
cache is cleared by hand once.

**`ad` no longer grows then shrinks on a match that is redone**
(2026-10-21, Joel on Camille and Nouvelle Vague: a bigger list, years
mixed, then clean a few seconds later). The releases Spotify does not
have — Camille 7 of 23, Nouvelle Vague 11 of 27, among them two 1994
singles MusicBrainz most likely misattributes and an album announced for
the 30th — showed until the match landed, and again each time a match
past its month was redone. `discography::view` now adds them only before
the artist's very first match; the first opening of each artist still
changes once (all of them, right after the cache was cleared).

**`ti` in the discography** (Joel, 2026-10-21): the highlighted track
right after what plays (`Live::explore_insert`, `queue.push_front`, marked
"inserted (ti)"), the modal staying open — the listening's `ti` without
the search.

**The warm-up** (Joel, 2026-10-21 — listened artists, two minutes, the
count in `:catalog`; [design/long-tail.md](design/long-tail.md)): on the
loop's second tick, `Live::warm` takes the first of `warm_order` (current
artist, queue, branches on show, then familiarity > 0, most familiar first;
`warmable` = Spotify id + `discography/` file + not banned) whose match is
not fresh, and launches its match quietly — never within 60 s of the
player's own Spotify calls (`spotify_used`, set by `spawn_resolve`, the
search and a non-quiet harvest), never while another harvest runs; 600 s
of rest after a failed or short match. `:catalog` shows "discographies
ready N / M". Not tried live yet.

**`ad` shows only what plays — the immediate display is withdrawn**
(Joel, 2026-10-21: "one cannot show one discography at a time T and a
completely different one all of a sudden", and greyed rows are not
acceptable either: "why show what will never play?"). Showing the
releases of `discography/` before the match was what made the screen
grow then shrink: without a match, what will play cannot be known.
`discography::view` and `Album.pending` are gone; before an artist's first
match the modal holds the tops ("… matching on Spotify — tops first") and
only grows; a match redone behind changes nothing on screen. The warm-up
makes that first opening rare. Asked along the way what `discography/`
is still for: Joel keeps it — the filter that makes the Spotify list
clean (works, true dates and kinds, projects), the memory the new-release
watch builds on, and the hand corrections shared through the PR.

## Done

- **Design**: vision and philosophy ("take back the algorithm"), vocabulary,
  13 decisions (`docs/decisions/`), 5 living notes (`docs/design/`, 12
  today). Rust, TOML, MBID, two repositories, card format v1 (typed English
  links + cascading proximity, doors as an additional criterion, everything
  optional but `format`/`name`/`mbid`). 14 decisions; the last on
  2026-09-04: **the shape of the learned layer** — a `learned/` folder, one
  file per artist, decayed counters (six-month half-life) (0014).
  Vocabulary on disk (paths, fields) is in English like the code.
- **Catalog bootstrapped** (`~/Work/forkstify-catalog`, private GitHub):
  `catalog.toml` (the type → proximity grid), **30 cards** written
  (`generated = true`, the top of Joel's ranking), **tools/** — 7 Python
  bootstrap scripts (reading the Spotify library/playlists through the
  Omarchy-Spotify session, harvesting Spotify/Deezer friends, MBID
  resolution, ranking), **learned/** — 741 scored artists (liked tracks,
  albums, #fipway, road trip BDX//ATX, follows), 728 MBIDs resolved.
- **Analysis of Omarchy-Spotify** (code read): two browser OAuth PKCE flows
  with no dashboard (ncspot client id for the Web API, Spotify desktop
  client id for librespot), a ~800-line Rust backend around librespot. See
  `docs/design/spotify.md`.
- **Cold start designed**: the card generation pipeline (MusicBrainz facts,
  Deezer `/artist/top` tops, Deezer `/artist/related` similars — verified
  with no key), the base's three workstreams. See
  `docs/design/catalog.md`.
- **Card generator prototyped** (2026-09-01, `tools/generate-cards.py`) and
  **batch 2 generated: 58 cards** — the slugs called in by batch 1's links
  (56 real ones, not 61) plus 2 members of Destiny's Child called in
  cascade. Facts, dates, origin and typed relations from MusicBrainz; tops
  and similars from Deezer; genre + country + decade tags (bands only — a
  person's begin is their birth); scene links by cross-referencing.
  Descriptions absent from the generated cards: review is what enriches
  them.
- **Widened batch 3 generated** (2026-09-02): **126 cards** — the 89 slugs
  called in by batch 2's links, plus the ranking's artists with a score ≥ 5
  and no card. A fix along the way: "Experience" (Joel's library) wrongly
  resolved to The Jimi Hendrix Experience — it is **Expérience** (Michel
  Cloup, Toulouse), the MBID fixed in `learned/mbid.json`. The catalog holds
  **214 cards**; batch 3 in turn calls in **100 slugs** (batch 4, not
  generated — the ranking's tail at score 1–4 is also set aside: those
  artists will come in when a link calls them).
- **Vectors prototyped** (2026-09-02): `tools/vectoriser.py` composes each
  card's text from its structure (tags, dates, origin, outgoing and incoming
  links, description if present) and computes the vectors in a container —
  model `paraphrase-multilingual-MiniLM-L12-v2` (fastembed, 384 dimensions,
  mean pooling, available in Python and in Rust). The derived index
  committed: `vectors/vectors.jsonl` (214 cards) + `meta.toml`.
  `tools/voisins.py` (stdlib) = a prototype of `forkstify check`: coherent
  neighbors (The Cure → Joy Division/Siouxsie; IAM → French rap; Nina Simone
  → Ella/Nat King Cole); thin cards have blurry neighbors at low scores,
  which is exactly what `check` is meant to reveal.
- **The sound wired onto the navigation** (2026-09-04): `forkstify ecouter
  <seed>` — the same engine and the same menus as `parcours`, but **it
  plays**. Modules `sound.rs` (the embedded librespot player), `spotify.rs`
  (ncspot Web API: title → `spotify:track:` resolution, disk cache, 429
  backoff) and `listen.rs` (the async loop: playback in the background, the
  menu over it, segment finished → auto-advance so it never stops; `1-3`
  jumps to a branch, `j`/`k` next/previous track (a classic player, a
  past/current/queue timeline, events filtered by `play_request_id`),
  `e`/`<n>e` slots in, `b<n>` the size, `u` previous branch, `q` quits).
  **Media keys** ⏮ ⏭ ⏯ supported through **MPRIS** (D-Bus, `mediakeys.rs`
  module, `mpris-server` crate) — like `playerctl`; the loop moved to a
  current-thread runtime + LocalSet to host the MPRIS server.
  Display (2026-09-04): the **queue of upcoming tracks** is shown (the
  current one on the `▶` line), the **branches only show on the segment's
  last track**, and `p` previews them on demand (the real "preview +
  choosing ahead" will come with the interface).
  Search `/text` (2026-09-04): searches the catalog **and** the Spotify API,
  a merged `[catalogue]`/`[spotify]` list — a catalog artist starts a
  segment, a Spotify track plays and hooks onto its artist's card if they
  have one (otherwise outside the catalog). Choosing a branch **does not cut
  off the current track**: it is set pending and starts at the end of the
  track (`j`/⏭ forces it right away). **Prefetching** (2026-09-04): the
  title → `spotify:track:` resolution of the next track (a pending branch or
  the head of the queue) is done in advance, cached, for a transition with
  no API wait (librespot audio prefetching stays in reserve if needed).
  **Configuration** (2026-09-04, `src/config.rs`):
  `~/.config/forkstify/config.toml` (created on first run), the
  `[playback] prefer_studio` option (default true) — on resolution, we fetch
  several results and set aside the live versions (title or album marked
  live/unplugged/concert), unless the requested title is itself live. The
  engine stays untouched — it produces tracks, `sound`/`spotify` play them.
  `parcours` stays the dry mode (fast, no Premium needed, for iterating on
  the engine). Built through the **`forkstify-build`** image (`Dockerfile`:
  rust + pkg-config + libasound2-dev).
- **Dry navigation prototyped** (2026-09-03) — the first Rust code in this
  repository: `forkstify parcours <seed>` proposes 3 readable branches with
  their reasons (the graph first — typed links both ways, cascading
  proximity —, the vectors to fill in and for the adventurous branch), `1-3`
  to choose, enter = a weighted auto draw, `u` to go back, `q` to quit;
  segments = 3 tops drawn without replacement (the spirit of 0012).
  `forkstify check <artist>` = the neighbors in the space, with graph links
  marked. It builds in a container (`docker run --rm -v "$PWD":/app -w /app
  -v forkstify-cargo:/usr/local/cargo/registry rust:1-slim cargo build
  --release`) and runs on the host. Journeys confirmed coherent: IAM → Zebda
  → Fabulous Trobadors → La Rue Kétanou → Camille; The Cure → Siouxsie →
  Cult Hero → The Fall → Joy Division. **Code and comments in English**
  (aiming at open source — the rule is in AGENTS.md).
  Touch-ups from Joel's test: **a branch is a segment** — grind the current
  artist, or a walk of n tracks across several artists (one per artist
  crossed), size adjustable with `b<n>` — the directions are proposed from
  **the whole branch** (graph neighbors taken together, the vectors'
  centroid), not from the last artist alone — **nothing is deterministic**
  (heads and jumps drawn at weighted random, 0012 applied to the branches) —
  a **"stay in the journey's universe"** branch circles inside the cluster,
  with revisits allowed as long as unplayed tracks remain — the adventurous
  branch has a **floor** (cosine ≥ 0.72 + a shared genre tag, constants to
  be driven by comfort) — and **grinding is no longer a branch but the `e` /
  `<n>e` key** (the `:encore` command) which slots in n tracks by the
  current artist (see `docs/design/application-shape.md`).
- **Spotify Connect spike done** (2026-09-03, `src/bin/spike-connect.rs`,
  run by Joel on his Premium account). **Incoming zeroconf discovery: ✓** —
  the device shows up on the phone, the credentials arrive, the librespot
  session opens (so the sound is validated end to end, with nothing
  installed on the host, without Omarchy). **A session token for the Web
  API: ✗** — keymaster answers 403, login5 returns a token the API refuses
  with a persistent 429 (a desktop client id in restricted quota). Verdict:
  the sound goes through embedded librespot, the Web API will go through
  browser OAuth + ncspot's client id (the whole ecosystem's route). Detail
  in `docs/design/spotify.md`.
- **Web API validated** (2026-09-03, `src/bin/spike-webapi.rs`): browser
  OAuth PKCE with ncspot's client id (`librespot-oauth`), refresh token
  cached. `/v1/me`, `/v1/search` (title → `spotify:track:`) and
  `/v1/me/albums` (247 albums) answer. The lesson: the 429s we hit were a
  temporary **account/IP** throttle (a decreasing Retry-After, clearing with
  rest), not a client id block — the real client must respect `Retry-After`
  (the spike does).
- **Playback validated** (2026-09-03, `src/bin/spike-play.rs`): an embedded
  librespot player (`librespot-playback`, rodio → alsa backend), loads a
  `spotify:track:` and **the sound comes out of the binary** — tested by
  Joel, "it works very well". **The sound workstream's four bricks are
  validated** (zeroconf, session, Web API, playback); forkstify is itself
  the device, we drive no other device through the API.
- **Silent authentication failure fixed** (2026-09-05, Joel's first long
  `ecouter` test): after ~2 h, every track became "not found on Spotify" and
  the journey stopped. Cause: Spotify's PKCE flow **rotates the refresh
  tokens**, and `refresh_if_needed` only kept the access token — neither in
  memory nor on disk — and `WebApi::new` took the refresh from the
  *response*, which is empty when it carries none. The stored token
  therefore went stale, and `resolve()` drowned the error in a `None`
  indistinguishable from a missing track. Three fixes: (a) `resolve()`
  returns a **`Resolved`** (`Track` / `Absent` / `Failed`) — a failed call is
  no longer an absence, and `search_tracks` likewise; (b) the renewed
  refresh is **kept and rewritten** on every rotation (`keep_refresh`), and a
  dead refresh **asks for browser authorization again** instead of failing;
  (c) the disk cache only remembers **real** absences — a call that did not
  go through does not enter it (one already poisoned entry purged: The
  Limiñanas — "Au début c'était le début"). On the navigation side, a
  failure **stops the journey** instead of burning through the queue: the
  track stays at the head, `j` retries. **And "enter/auto" now draws among
  the branches shown** — `auto_advance` was recomputing three new branches
  and therefore playing what Joel had not seen (Joel's call, 2026-09-05).
- **Repositories** (moved on 2026-09-08): `aropixel/forkstify` and
  `aropixel/forkstify-catalog`, the reference, private, `main` branch;
  `kbyjoel/forkstify-catalog` is Joel's **fork**, the one the application
  reads (`origin`), with upstream as `upstream`. The chorizo recovery plan
  is up to date.

## Waiting on Joel

- **No card-by-card review** (Joel's decision, 2026-09-02): he looked at the
  whole, and the tuning will happen **in use** (keybinds, decision 0013).
  The known points are kept on record: uncertain MBIDs (28 in batch 2, 14 in
  batch 3 — the generator's reports), empty tops (cabadzi, le-motel,
  la-ruda-salska), duplicate versions for J.P. Nataf, a stray Russian top
  for Expérience.
- Deezer/Spotify identifiers of **consenting friends** to widen the base
  (`tools/amis-*.py`).

## The discography goes into the catalog (2026-10-19)

Joel: Spotify's discographies are slow and often incomplete (the harvest
reads only the first page of 50 releases and stops at the first failed
batch), and Deezer is out — a Spotify Premium project does not lean on a
free API of a platform no one subscribes to. Decided
([0027](decisions/0027-the-discography-is-catalog-material.md)):
`discography/<slug>.toml` in the catalog, MusicBrainz data only — release
groups (album, EP, single, no secondary type) and their tracks. Spotify's
Developer Terms forbid a shared database of Spotify Content (IV.3.1.1,
IV.2.5), so the match with Spotify uris is made and cached on each machine,
lazily, every page read. New releases found by one MusicBrainz query per
artist. Next: the harvest of the reference, then the long tail read from
the files. MusicBrainz links few release groups to Spotify (2/33 for Eels,
1/49 for the Velvet), so the local title matching carries the load.

## New releases: Spotify's albums endpoint tested (2026-10-17)

`x` dismisses a release. Spotify's `/artists/{id}/albums` returns the three
examples with their announcing singles, but the shared client id is
rate-limited hard: about one call every 20 s, 429 from the first call. Open
again: a slow Spotify watch, or Deezer for the watch. Detail in
[design/new-releases.md](design/new-releases.md).

## New releases: the open questions settled (2026-10-17)

Joel settled the note's five questions: banned artists are not watched,
lowered ones are; "seen" is deduced from plays and age, plus a dismiss kept
in `learned/` and merged by union; the watch goes through Spotify's
`/artists/{id}/albums` (the cards carry the Spotify id), MusicBrainz for the
announcements; no card generated for an artist you did not go to; one
`[tuning]` age (6 weeks) for both the list and the freshness boost, albums
and EPs only. Next: verify the Spotify endpoint on the three examples and
its rate limit, then the PoC. Detail in
[design/new-releases.md](design/new-releases.md).

## New releases: the sources tested (2026-10-16)

Joel wants to see and be told about new albums — the highest-scored liked
artists first — to play one that just came out, and to be proposed new
artists. Tested the same day on his three examples (Fontaines D.C., Eels,
Drake): Deezer's `/artist/{id}/albums` (no key) and MusicBrainz find all
three, MusicBrainz also has the singles that announce an album; Deezer's
editorial releases are empty and Spotify's `/browse/new-releases` is gone
for development-mode apps. So the feed is built per artist, ranked by
score. Directions and open questions in
[design/new-releases.md](design/new-releases.md); nothing decided.

## Deezer re-checked, and still closed (2026-10-10)

Joel asked again whether forkstify could be wired to Deezer, paid account
included. Checked at the source: application creation has been closed since
early 2024 and was still closed in September 2026, the API serves metadata
only ("*the API can't be used for playback*", Deezer staff), and both SDKs
are dead — so there is **no audio** for an individual, and Premium changes
nothing, because Deezer has no librespot. The public Simple API, the one the
generator uses for the tops and the `similar` / `audience` links, still
answers with no key (tested the same day). Sources, quotes and the three
routes considered — partner access, driving an unofficial client, the ARL
route — are in [design/spotify.md](design/spotify.md#deezer-as-a-source-no-audio-path-re-verified-2026-10-10).
The pair of conditions to watch, should it ever change: creation reopened
**and** a documented playback path.

## The review is the pull request (2026-09-24)

Jarvis Cocker's similar links looked odd: they were Deezer's neighbourhood
filtered by what Joel's library held on 2026-09-01, the four survivors of
a twenty-long list. Joel rewrote them by hand, and the agent pointed out
that the card still said `generated = true`. So did 381 others: 382 out of
383, nothing in the application lifting the flag, nothing in the engine
reading it. Joel: "I would like to remove every `generated`. If there are
changes to be made, they will be proposed and examined in a PR with `Cp`."

Decision [0025](decisions/0025-the-review-is-the-pull-request.md): the
review is the pull request, the flag goes, who wrote a card is a question
for git. In the code, `Card.generated` leaves with every label built on it
(the seed line, the finder, the explore header, the `Cd` overlay), the
generator stops writing the line, the commit bodies lose "to review", and
the `Cp` title and body stop sorting the new cards into generated and
written: "Propose 2 cards (1 new, 1 edited)", and the reviewer reads the
diff. The reader still tolerates the field, so an older fork loads.

In the catalog, the 382 lines go in one commit on Joel's fork, for him to
propose through `Cp` — the first real pull request the gesture makes, on
a change that is one line per card.

The first `Cp` on it failed: "fatal: not a git repository: (null)". The
proposal worktree in `~/.local/state/forkstify/proposal` dated from
2026-09-20 and its `.git` file pointed into `~/Work/forkstify-catalog`,
the clone the catalog lived in before it moved. `propose` now checks that
the worktree belongs to this clone (`git rev-parse --git-common-dir`) and
rebuilds it otherwise; the fork test breaks the worktree on purpose and
proposes again.


After a listening session that generated three cards, `Cd` answered that
nothing lay beyond the reference. The clone on this machine declares
`upstream` but had never fetched it — only `Cp` and `Cu` did — so
`upstream/main` did not exist locally and the diff's base fell back on
`origin/main`: the fork itself, where the cards were already committed and
pushed. An empty diff, honestly computed against the wrong thing.

Two changes in `src/fork.rs`. `diff` fetches `upstream` first, as `Cp` and
`Cu` do, and `propose` no longer fetches on its own since the diff it asks
for does; offline, the last fetch serves, and a fork that was never fetched
says so. And `base` no longer lets `origin` stand in for the reference when
an `upstream` remote is declared: `origin` is the reference only in local
mode, where it is the only remote. The fork test drops its explicit fetch
so the diff is seen doing it.

## v0.1.0 released, and the AUR package ready but held (2026-09-21)

The release channel is live. The `v0.1.0` tag ran the workflow through in
6 min 42 s and attached `forkstify-0.1.0-x86_64-linux.tar.gz` (17.4 MB) and
`SHA256SUMS`. **Installing forkstify no longer needs Docker**: the archive
was downloaded and checked against the published digest, and it holds
exactly the binary and `LICENSE`, which is what `omarchy/install.sh` expects.

The AUR package is finished and proven. `sha256sums` carries the real digest
now, `options=('!strip' '!debug')` stops makepkg carving an empty debug
package out of an already-stripped binary, and a real build produced one
clean `forkstify-bin-0.1.0-1-x86_64.pkg.tar.zst` of 16 MB holding
`/usr/bin/forkstify` and its licence, nothing else.

**What holds it is not ours**: AUR account registration is temporarily
closed while they deal with a wave of automated sign-ups. There is no manual
queue and retries tell you nothing; the reopening is announced on the Arch
news feed and on `aur-general`. Nothing is blocked by it — the release is
the main road anyway, and any Arch user can already install the very same
package with `makepkg -si` from a clone. A personal pacman repository stays
the fallback if the wait drags on. All of it in `packaging/aur/README.md`.

A `.gitignore` now keeps makepkg's `src/`, `pkg/` and archives out of the
repository: it is the Omarchy plugin, cloned by every user, and a stray
build left 118 MB sitting in it.

## Three scripts for the maintainer (2026-09-21)

Everything we had been doing by hand, and getting wrong, is now a script in
`bin/`. All three are maintainer tooling, not secrets: they belong in the
open repository.

- **`bin/dev-install`** makes the clone you stand in the forkstify that
  runs: build, link on the `PATH`, link into Omarchy, enable, reload. It
  refuses to `ln -s` over a leftover plugin **directory** — that is what
  swallowed the link on 21/09/2026 and made the icon vanish — and it names
  the package when one shadows the dev build, since `/usr/bin` comes before
  `~/.local/bin` on most paths.
- **`bin/release <version>`** sets the version in `Cargo.toml`,
  `manifest.json` and `Cargo.lock`, checks they agree, commits, tags and
  pushes. The tag is what fires the workflow.
- **`bin/release-aur [version] [--publish]`** fetches the published
  archive, **checks it against `SHA256SUMS` rather than trusting it**,
  writes the digest into the PKGBUILD, bumps `pkgrel` when the version has
  not moved, regenerates `.SRCINFO`, and builds the package to prove it —
  all in a temporary directory, because makepkg leaves 100+ MB next to the
  PKGBUILD and this repository is the plugin everyone clones. Proven
  end-to-end against `v0.1.0`.

`.gitignore` also gains `/scratch/`, a drawer for throwaway scripts and
notes that is never committed. What has to follow you between machines
belongs in a private repository instead: a gitignored folder dies with the
clone, as this one nearly did.

## The index is regenerated only where it moved (2026-09-21)

Joel, seeing a commit rewrite `vectors/vectors.jsonl` after a two-line
translation: "is versioning the vectors really a good thing?"

**What we measured.** Same cards in, 358 vectors out of 360 different:
97.4 % of the 138 240 components moved, by 1.3e-5 median and 1.29e-4 at
worst, on components whose own amplitude is 0.035. So the embedding is not
reproducible to the last digit — ONNX Runtime, thread by thread, machine by
machine — and every regeneration rewrote 1.5 MB into the history for
nothing. The workflow's "commit only if changed" guard could never fire.

**Rounding, which we first proposed, does not work.** Simulated on the two
real indexes: 4 decimals leaves 2 lines out of 360 stable, 3 decimals the
same. Two decimals stabilises 195, but quantizes to a cosine error near
0.06 — the order of the proximities the engine reads. Dropped.

**What is wired instead.** Each line carries the fingerprint of the text it
came from (`h`, FNV-1a over the model name and the text; `DefaultHasher` is
not stable across Rust releases and this goes into a versioned file).
`regenerate` composes every text — cheap — hashes it, and runs the model
**only over the cards whose fingerprint moved**, keeping every other line
byte for byte. A card's text carries its neighbours' links, so a new link
still makes both sides stale, which is right. An index written before today
has no fingerprints: it regenerates once, wholesale, then holds still.

**And the trigger was wrong.** The catalog workflow fired on `catalog.toml`,
which carries the proximity grid the engine reads and the embedding never
does. Removed: `cards/**` only. The pull-request check is untouched, its
trigger has no path filter.

Versioning the vectors stays right: a listener would otherwise download a
241 MB model to compute 366 of them. It was regenerating them wholesale
that was wrong.

## Tracks resolved but never played: the missing market (2026-09-22)

Joel: "several times in the day, I started tracks, they did not play and
moved on to the next, which often did not play either."

**Where it was not.** Resolution works: of 185 entries in the cache, 179
carry a Spotify uri and 6 are genuine misses. So the tracks were found, and
they still would not play.

**Where it was.** **No Spotify call passed `market`.** Without it the API
answers with tracks that exist somewhere and play nowhere here: the uri is
valid, librespot cannot play it, and forkstify skips on — to another track
chosen the same way, which fails the same way. The `MAX_DRY_ADVANCES` guard
of 2026-09-11 stops the runaway; it never addressed the cause.

Four endpoints were blind: both searches, the artist's albums, and the
albums themselves. The last two matter most — a tail track goes to the
queue **without being resolved**, so an unplayable one there is a silence
later. All four now pass `market=from_token`, which also makes Spotify
relink to the copy that does play here. And a hit Spotify marks
`is_playable: false` is dropped, in the resolution and in the harvest.

**Why it surfaced now.** The clean reinstall of 2026-09-21 wiped the
resolve cache built over weeks. Every track is resolved afresh, so a flaw
that only bit on new resolutions started biting on all of them.

**Consequence for anyone running before today**: the caches hold entries
chosen without a market. `~/.local/state/forkstify/resolve-cache.json` and
`~/.cache/forkstify/discography/` have to go once, and fill again on their
own.

## `tg` — the track in the browser (2026-09-23)

Joel: a `tg` for track google, as `ag` is for artists, searching **the
artist's name and the song's**. Wired: `tg` searches `<artist> <title>`,
and the toast names it the other way round, title then artist, as the rest
of the interface does.

Like `ag`, it aims at the highlighted row otherwise at what plays, and it
**needs no card** — a name and a title are enough, so a track outside the
catalog is searchable too. The two now share one `google` helper instead of
each spawning `xdg-open` on its own. The `ta` row of the table also gets
back the column it was missing.

**And at the home**, asked for right after. There the collection holds
artists and the cursor never lands on a track, so the only track to aim at
is the one sounding underneath — what the playback foot shows. `tg` says so
when nothing plays. The key helper gains its own `t` level at the home,
holding that single key, rather than falling back to the full home list:
the menu never promises what the code does not do.

## `x` removes, wherever you are (2026-09-23)

Joel: make `tx` into `x`, and let `x` be **the** removal gesture — a track
out of the queue, an artist out of the liked at the home.

Removing is not a verb of the track alone, so `x` leaves the `t` namespace
and stands on the bare keyboard. While listening it does what `tx` did: the
highlighted track leaves the queue, and can still be proposed — it is not a
ban. At the home it takes the highlighted artist **out of the liked**, and
only that: `learned::unlike_artist` sets the flag without moving the weight,
where `as` also pushes the artist down. `al` brings them back. It is the
same shape as the `tl` toggle of 2026-09-14: leaving a list is not the same
statement as stating a taste.

**`u` and `.` leave the grammar**, asked for in the same breath: undo and
repeat are not being built for now, and a helper that lists them promises
what the code does not do. `fu` still steps back one branch, and `u` keeps
its meaning **inside the discography**, where it undoes a pending edit —
that one was wired all along. `Cmd::Repeat` is gone; `Cmd::Undo` stays for
the modal. The free-letter list and the 2026-09-05 collision table are
updated, the latter with a note rather than a rewrite: a record is not
corrected after the fact.

## A paused player no longer moves on by itself (2026-09-23)

Joel: "when the bluetooth of the speaker or the headphones cuts out and the
music was already paused, the music starts again on its own."

The loop reacted to the end of the current track without ever asking
whether we were paused. `track_over` covers `EndOfTrack`, `Stopped` and
`Unavailable`; losing the output makes librespot **stop** the stream, which
read as "the track ended", so forkstify advanced — and advancing plays. One
condition short: the end of a track is only acted on while something is
actually playing.

Nothing else relied on that event while paused: `tb` and `ts` call `next()`
themselves, they do not wait for librespot to say so.

**Left open, and untested here for want of a bluetooth device**: what `p`
does after the output has gone. The stream librespot stopped may not
resume, in which case the track has to be reloaded — and the position
kept, which `Sound` cannot do today, it only knows how to go back to zero.

## The heart shows up where the like is made (2026-09-23)

Joel: liking a track should change its glyph in the list, and that glyph
should show in `ta` too.

A stop carries the source it was **drawn** with, so liking one afterwards
left `♪` or `·` sitting there — the list disagreed with `learned/`.
`engine::current_source` now says what a track deserves as things stand:
the like outranks the rest (0018), **a door keeps its arrow** since that
says where it leads rather than how it was picked, and otherwise it is a
top of the card, a track of its tail, or neither. `tl` puts that glyph back
on every line holding the track — played, playing, still to come — and so
does the discography's `tl`, since the same track may be sitting in the
queue behind the modal.

`ta` opens on ` mark: ♥ liked`, the same glyph the list carries with the
word behind it. The two helpers live in `engine.rs`, where the sources are,
rather than in the session: a test pins the like, the door and the
off-catalog cases.

## The evening drifts, and the branches follow (2026-09-23)

Joel, showing a journey of 31 artists: started at Can, ended at Metronomy,
M83 and Archive by way of Paul McCartney and Lou Reed — and the first
branch on offer was still *Lou Reed → Eagles → The Rolling Stones*. "The
last tracks should weigh more than the start."

**Which of the three was at fault.** Only one. The graph branch and the
adventurous one already work from `context`, the **last** round, so they
were following him: they proposed Air → Sébastien Tellier → Flavien Berger
and The Dø → Beirut → Girls in Hawaii. The third, "stay within the
journey's universe", took the **plain average of every artist played**, so
a 31-artist evening was represented by a middle that sat back near its
beginning.

**What changed.** `drifting_centroid` weights each artist of the universe by
how far back it is, halving every `universe_half_life` artists — a new
setting, default **5**, so roughly the last two branches say where the
evening stands. A very large value restores the old flat average. The other
two branches are untouched: they were never the problem.

Picking the default took a measurement rather than a guess: at 8 artists,
on a journey of 31, the 25 older ones still outweighed the 6 recent. At 5
they do not. A test pins the direction, not the number — a recent cluster
leads, and reversing the order reverses the centre.

## `aL` asks how close (2026-09-23)

Joel, finding that some of the connections he draws depend on his own ear:
the format has carried a per-link `proximity` since 0010, the gesture never
set one, so every link written by `aL` fell back to the grid's 4 for
`similar`.

Enter on a target now opens one question — `1` a distant echo to `5` almost
the same universe, **⏎** for the grid, **esc** writes nothing — on the
model of the comfort dial: the digits mean closeness while it waits, not
which branch to take. The number is written into the link, the commit says
it, and the in-memory catalog gets it too, so the engine follows without a
relaunch. Removing a link is untouched: that path returns before the
question is ever asked.

## `ac` — a connection of your own (2026-09-23)

Joel, after some use: "certain connections in my catalog hold for me, they
depend on my tastes and my own history — I'd link artists that nothing
naturally links, but that I like to hear follow one another. What is the
gesture? Does it cause a problem on `Cp`?"

It did. `Cp` checks out the **whole** of `cards/` onto a branch from the
reference: no selection, no filter, so a personal link left with the rest
and arrived in a pull request dressed as shared knowledge.

The answer was not a new kind of link but the line the project already
draws: **`cards/` is knowledge, `learned/` is taste**. So `ac` writes into
`learned/artists/<slug>.toml`, under `[connections]`, slug to closeness.
Three things fall out of that and none had to be built: `Cp` structurally
cannot carry it, it follows him between machines through 0017, and the
three-way merge keeps it — added on one side it stays, undrawn on one side
it goes, moved on both the side that left the base wins. A test pins that.

The engine needed no new parameter either. `weave_into` puts the
connections into the catalog **in memory** as links of a kind no card
carries, so branches follow them both ways with their closeness, while
`cards/` on disk never moves. `text_of` ignores the kind on its own, so the
vectors do not drift either.

**`aL` is retired**, as Joel asked: writing a link into a card is rare
enough to go through `ae`, which opens it in `$EDITOR`. `add_link`,
`remove_link` and `link_line` go with it rather than sit unused.

## The key helper opens on its own (2026-09-23)

Two touches to the which-key, asked for by Joel. **A namespace typed opens
its level**: `t` shows `tl`, `ts`… at once, and `⌫` closes it; space is
only for the help of the beginning, the entry table. In the code, both
screens follow what is typed through one method, `follow_typing`: helper
open, it goes down to the level and back up on `⌫` as before; closed, a
namespace with a level of its own (`f`, `e`, `t`, `a`, `C` — not `c` or
`g`, which wait for a second key but are not namespaces) opens it. A
helper that opened on its own closes on `⌫` instead of going up to an entry
level nobody asked for, and its footer says so.

**And the rows are ordered**: the keys first, then the lines typed after `/`
and `:`, the legend last — both entry tables were mixing them.

**Then, the same evening, the `:` commands fold into a level of their own.**
Joel found the entry help heavy and the two screens' helpers too different.
The `:` line is now followed like a namespace: `follow_line` opens the
commands level as soon as the line starts, narrowed to the word typed, and
the line's end closes it — so the entry table keeps one `:` row. For the
level to be honest on both screens, **every command now works at the
home**: the home's own three-command table is gone, the session runs the
line wherever it was typed (`run_colon`, one path for both screens), and
`:warm` / `:discography` aim at the highlighted artist of the collection
(`Home::highlighted`), generating the card first when there is none, as
`ad` does there.

**Last, one table for both screens.** Joel wanted the helper to be the same
everywhere. One entry table, where each row says which screen it belongs
to, and **each screen shows only its own rows** — a key that acts on a
list the screen does not show (`f`, `e`, `J`/`K` on the branches and the
queue) is not made to act blind. A first cut marked those rows `·` and
said where they lived; Joel saw it and preferred them left out. What could
mean something on both now does: the whole **`t`
namespace at the home** acts on what plays underneath (0020 lands on the
playback foot, since the collection never highlights a track, and a
highlight left behind by `q` is ignored there — `target` and the insert's
anchor look at the screen), and **`h`/`l`** move along the journey playing
underneath. Typing `f` or `e` at the home answers with a word. The `t`
level of the helper is the same on both screens too; the home's own `t`
table is gone.

`Cp` and `Cu` stay as they are: Joel weighed `CP` / `Cp` for the lazygit
reflex (push / pull) and kept the words, since a proposal is not a push and
an update is not a pull.

## `:catalog shell` — a terminal in the fork (2026-09-23)

Joel asked for a way into the catalog fork's directory from the player.
`:catalog shell` launches the desktop's default terminal there:
`xdg-terminal-exec --dir` — the default-terminal specification, which
Omarchy's own launcher uses and sets `$TERMINAL` to — and, failing that,
`$TERMINAL` started from the directory; with neither, the toast gives the
path. The terminal gets its own process group, so closing the one forkstify
runs in does not take it down. No key: the catalog namespace keeps its
three gestures, and a shell is not a gesture on the catalog.

## Seeing and setting the connections (2026-09-23)

`ac` became a gesture Joel uses a lot, and he asked how to see an artist's
connections, set their closeness, or remove them. Two steps were proposed:
the modal of `ac` as the one place to see, draw, set and undraw; and later,
if the web grows, a read-only `:connections` overlay of every pair. Joel
took the first, with one change: not digits alone but **`h`/`l`, the
neovim way**, to move the closeness.

So the modal now lists the connections **on either side** — `→` drawn from
here, `←` drawn from the other artist, which it never showed although the
engine follows both — straight from `learned/`, and each row remembers
where it is held (`Finder::drawn`). **Enter on one reopens the question**
on its current closeness instead of undrawing on the spot: `h`/`l` or the
arrows move it a notch as the comfort dial does, a digit jumps, ⏎ sets,
**`x` undraws** — the same key as everywhere —, esc leaves it. A new
connection starts at 4 and takes the same keys. The question is one struct,
`LinkPending`, that knows whether it is drawn, and the toast is derived from
it. A branch reached through a connection already says "yours" as its
reason, so the connection is visible where it acts. The modal's title
still said `aL`; it says `ac`.

**The second step followed the same day.** `:connections` lists every
connection drawn, grouped by the artist it was drawn from, sorted by name,
with its closeness, in a block that scrolls like `Cd` on both screens.
Read-only by design: setting or undrawing goes through `ac` on either
artist, and the block's last line says so. No key — it is a look, not a
gesture, and the `:` level of the helper lists it.

**And the arrows in the list.** Joel wanted to move a closeness without
enter then a digit: **← → on a drawn row** move it a notch, the number
changes under the cursor, and it is written at once — a measurement, as
`tl` in the discography. The reader swallowed ← → in text mode; they now
reach the modal as `Next`/`Prev`, which only the drawn rows answer. Writing
a connection is one method, `set_connection`, shared with the question.

## The closeness question waits (2026-09-23)

Joel used `ac` and found the question toast gone after its few seconds,
and the scale unclear. The toast is now **derived from the state**: as long
as `link_pending` holds a target, `toast()` returns the question, whatever
the timer says, so it stays until a digit, ⏎ or esc — the same way the
loading toast stays while loading. And the question names its ends: **1 the
farthest, 5 the closest**. One function composes it, `closeness_question`,
for the log line and the toast.

## Release notes, and a way to keep them honest (2026-09-23)

Joel asked for a document recording what changes from one version to the
next. `CHANGELOG.md`, in the repository's front matter rather than in
`docs/`: it is for whoever **uses** forkstify, where `docs/progress.md` is
the working log — why a thing was done, what was measured, what was left
open. The two say different things about the same work and should not be
confused.

It opens on `0.1.0` and on everything since, grouped the way a user meets
it: what is fixed, what changed under the fingers, what listening gained,
how one installs, what the catalog gains. The market fix carries the two
commands that clear the caches filled before it — notes that hide a
required action are worse than none.

**It cannot fall behind**: `bin/release` promotes `## Unreleased` to the
version being cut, dates it, opens a fresh empty one above, and commits it
with the version bump. It refuses to cut a release if the section is gone,
and says so when it is empty.

**And it is what the release publishes.** The workflow no longer generates
notes from the commits: it cuts the section of the version out of
`CHANGELOG.md` and passes it to `gh release create`. The cutting happens in
the job that has the repository checked out — the publishing job has none,
and the notes must match the commit that was built. With no section for
that version it warns in the log and falls back to the commits, so a
re-release never fails for want of prose.

## A silent session, and two indicators that lied (2026-09-25)

Joel: a session started from a Sparks track, nothing played, every track
went by one after another — and **nothing was displayed**.

**What the evidence said.** The learned layer recorded 27 artists played the
evening before and **none** that morning, on the same code, so the commits
pulled from the other machine were not at fault. Resolution was working:
166 fresh cache entries, 6 misses, and the Sparks track tried resolved to a
valid uri. Every harvested discography was younger than the market fix and
held well-formed uris. The process was alive and **idle** — two seconds of
cpu in seven minutes — with its https connections up and the ALSA and
PipeWire threads running. So the failure was at playback, and librespot was
ending tracks without playing them.

**Why it was so hard to see.** Two indicators lied by construction.
`Status::read()` only checked that a credentials **file** existed, and a
file stays where it is when a session is long gone — the header said "✓
librespot" all morning. And a track ended by librespot rather than by its
own length passed **in silence**: `on_track_over` counted the listen when it
was one and said nothing when it was not.

**Both are fixed.** `Sound` keeps its `Session` and answers `alive()` from
`is_invalid()`, so the header asks rather than reads; `✓ api web` follows
what the API last answered. And a track that ends without having played
says so, telling apart Spotify refusing it here (`Unavailable`, which we
never cause) from nothing having come out at all. A stop we caused ourselves
lands there too, but always with a position behind it, so a manual skip
stays quiet.

**The cause itself is still open**: the account is not in use elsewhere, and
until the session runs again with these two in place, what invalidated it is
a guess.

## The search adds, it no longer takes over (2026-09-25)

Joel, on searching a track by an artist with no card: the only way out was
enter, which creates the card. He first asked for `e` to queue it, as in the
discography — `e` cannot serve there, the modal is a **typing field** and the
letter belongs to the query, so it went to `⌃e`. Then, on reflection: make
it **enter**, and change what enter does. "I did not like that it wiped the
rest of the playlist to come, and that it fired on its own."

Both grievances were the same arm. `:search` on a track cleared the queue
and started playing; on an artist it replaced the segment. Enter now
**adds at the end** and the modal **stays open**, so several rows can be
picked in a row and `esc` closes on what has been queued. An artist stands
for their best unplayed track, as `ti` already read them, and a track by an
artist with no card is queued at once with the card generated behind
(0016). `⌃e` goes, now that enter does it.

The three destructive arms of `take_found` are gone, replaced by one that
delegates to the same queueing: enter is routed before it ever reaches
them, and the arm is what stops another door leading back to a cleared
queue. The home is untouched — enter starts a journey there, and there is
nothing to disturb. So are `ti`, which inserts at its anchor, and `ac`,
which picks a target; the modal's footer now says which of the three it is.

## A gesture that wandered off to another artist (2026-09-25)

Joel: a `ti` inserted a Kanye West track, then `en2` on it "did not work" —
"it did not take the artist of the track under the cursor but the last
artist of the list, Orelsan".

**One line did it.** `encore` and `aimed_artist` both read the row under the
needle (0020), kept its slug only if the catalog had that card, and
otherwise fell back on `state().1` — the journey's last artist. A track
inserted from Spotify carries **no slug** until its card lands (0016), so
the gesture silently changed target. It was written for the branches, where
an anchor in the graph is needed; for "more of this artist" it is plainly
wrong.

**Both now resolve the card properly and admit failure.** `engine::card_of`
takes the stop's own slug, else the slug its artist's **name** resolves to
— which is what was missing here: the card exists, filed as `kanye-west`
though it is named `Ye`, so the lookup finds it and `en2` would have worked
outright. With no card at all, the gesture says so instead of aiming
elsewhere; `ti` has one on the way anyway. A test pins the three cases.

## The wall: a lost Spotify session emptied the playlist (2026-09-25)

Joel, twice in one day: "I am hitting a wall again, the tracks no longer
play." The morning's occurrence went undiagnosed. The afternoon's was caught
while it was happening, and the cause is settled.

**What was measured, on the running process.** Its connections to the
Spotify **access point** fell to zero while it was watched — eight, then
three, then none; only one connection to another Spotify host was left.
Without an AP session there is no audio key, so no track loads: MPRIS
confirmed it, `mpris:length = 0`, position 0, no `TrackChanged` for the
current track. The Web API was **separately** rate-limited — 429 with
`Retry-After` 13 to 17 on `/v1/me` itself — while the application was making
no Web API call at all, which means the quota is not only Joel's: the client
id is ncspot's, shared with everyone who uses it, the price of the
workaround `docs/design/spotify.md` explains. Two faults at once, and
neither belongs to the tracks.

**The defect.** `sound.alive()` was read in exactly one place,
`status_now()`, to draw the header. **Nothing consulted it before consuming
the queue.** So a dead session let every track be requested, nothing come
back, `on_track_over` skip it, and the list empty in silence — twenty-eight
tracks that afternoon. The `MAX_DRY_ADVANCES` guard added on 11/09 counts
**branches**, so a single branch could still march a whole evening past.

**Two guards, because the first is not enough.** `load_stop` now refuses to
start when the session is gone, returning `Load::Failed` — the existing
path that puts the track back and says "playback interrupted", the same
treatment a Web API failure already got. But librespot leaves
`Session::is_invalid()` false when the connections drop quietly, which is
probably why the header's `⏹ librespot — session lost` never showed. So the
real guard counts what the ear notices instead: `MAX_DRY_TRACKS = 3`
consecutive tracks ending with nothing played holds the queue and says so,
whatever the session claims about itself. Three, because one unplayable
track among playable ones is an accident and three in a row is a wall.

Not unit-tested: both guards need a live librespot session to exercise.

**And `CHANGELOG.md` was silently broken.** Since `db6ad55` this morning,
entries were being written **above** `## Unreleased`, and `bin/release`
promotes only what sits under it — a day's worth of notes would have been
dropped from the release. My doing, repeated in every commit since. The
orphaned block is folded back in, duplicate headings merged, all 31 entries
accounted for. The file mixes two conventions, `Changed/Added/Fixed` and
thematic sections (`Listening`, `Keys`, `Installing`); left as it is, since
choosing between them is an editorial call.

## The newcomer is what gets marked (2026-09-25)

Joel: what indicator would show, from the listening page, whether an artist
is liked — "a heart would be confusing with the track likes, no?"

**Answered wrong once.** Counted on the catalog, a "liked" mark would land
on **187 of 388 cards**, **110 of them from the imported Spotify library
alone**; an indicator on one row in two seemed to say nothing, so the row
got `↑` / `↓` on the artist's **weight** (`al` / `as`) instead. Joel, on
seeing it: "what I would like to see at a glance is whether the artist in
the list is in the home's *liked* list. With the change made I do not see
it." The density was a real measurement and the wrong argument — he is not
asking to be told something rare, he is asking to recognise **his own
artists** while they play, and half the rows being his is the point.

The notion is `learned.liked`: one of yours is an artist you asked for with
`al`, or whose track you liked, or who comes from your Spotify library —
minus anyone set aside with `as` or banned. It is the **same call the
home's `v` filter makes**, so the two screens cannot disagree, and it works
off-catalog too, `liked` falling back on the name when there is no slug
yet. The weight arrows go with it: `al` already puts the mark there, and
`as` takes it away.

**Three tries on the glyph, and the density was the real subject.** A blue
`★` after the name first — "too visible". Then the `↑` back, blue on what
plays and what is to come, grey behind — "still overloads, especially at
comfort 4, arrows almost everywhere". Both were the same mistake made
politely: the measurement said half the rows, and no tone makes a mark on
half the rows quiet. Joel's own way out: **mark the ones who are not in the
liked list instead.**

That is the version that ships. A grey `◦` after the name when the artist
is *not* yours, nothing when they are. It works because it is the more
useful signal — you already know your own artists, what you want to catch as
it goes by is the newcomer — and because it is the minority in every zone.
No tone at all, in any slot: rarity does the work a colour was being asked
to do.

**Measured, since a proposal turned on it.** The suggestion came back to
show favourites in zones 0–2 "where they are rare" and newcomers in 3–5.
Weighting the 388 cards by `favours(familiarity)`, the share of liked
artists among the branch heads the draw would pick runs 45 · 46 · 49 · 52 ·
59 · 65 % from zone 0 to zone 5: **favourites are never rare**, they sit at
half the rows at the open end. The reason is in the data — mean familiarity
0.23 for a liked artist against 0.06 for the others, because the seed is
`score / seed_max` and most of a Spotify library is liked but barely
played, so `favours` hardly separates them. And a mark on `al` alone would
show on 10 artists out of 388. One glyph, one meaning, every zone.

The glyph went `★` → `↑` → `+` → `◦`, an empty circle reading as the
negative it is (Joel, 2026-09-25). `+` had a collision I had missed: it
counts a diff's lines in the `Cd` overlay. `◦` has its own risk, `○` the
gap, same shape one size up, and both live in the branch column — `°` or
`✧` are a one-character change if it shows.

**And the branch column carries it**, on each track's own line, beside the
artist it speaks of. It first went on the branch's label — one mark per
proposal, on the reasoning that a branch is chosen on where it heads — and
Joel put it back where it belongs: the mark is about a name, so it stands
next to that name, here as on the axis. A branch walks several artists
anyway (`artists: Vec<String>`), so the label was under-reporting as well
as misplaced. `unknown_branches` is a flag per track, per branch.

The confusion with the track's heart is settled by **place**: the track's
marks are at the head of the row, the artist's after their name. Two tests
pin it: the mark, its silence for one of yours, the grey in all three
slots, the untouched head mark, the mark on the right track of the right
branch, and the label's line left clean.

## Keyboard grammar wired (2026-09-05)

**Decision [0015](decisions/0015-keyboard-grammar-namespaces.md)**: four
namespaces — `f` the branch, `e` encore, `t` the track, `a` the artist — the
target is a prefix, a frequent gesture gets a key and a setting gets a `:`
command. The single table is in
[`docs/keybindings.md`](keybindings.md).

Wired the same day (`src/keys.rs`, `src/listen.rs`):

- **Raw-mode input, no Enter** (feedback no. 1): termios through `libc`, an
  RAII guard that gives the terminal back even on a panic, ← → arrows
  recognized, `/` and `:` opening an editable line.
- **A prefix-free grammar**: no complete command is the beginning of a
  longer one, so everything fires with no delay. That is what moved the
  modifier **before** the count (`fn3`, `f!3`, `en2`, `e!2`). An exhaustive
  test over every three-key sequence verifies it.
- **The three variants** (feedback nos. 2 and 3) for the branches and for
  encore: end of the branch, `n` now, `!` now with what followed dropped.
  **It fixes along the way** the reported bug: choosing a branch no longer
  throws away the rest of the segment — the `!` variant was serving as the
  default.
- **`fp` peek, `fr` reroll** (feedback no. 5), **`fu`** (previous branch),
  **space** (the keyboard pause that was missing), **`h`/`l`** and the
  arrows.

Not yet wired, and saying so on screen: `t` and `a` (the tuning, blocked by
`learned/` — step 2 below), `fw`, `u`, `.`, `?`, `Q`, `:`.

## The long tail, the fourth source (2026-09-05)

`src/discography.rs` + `WebApi::discography()`. 0012 §1's pool is complete:
tops, liked, doors, **and the rest of the discography**.

The source is **Spotify**, through the cards' `spotify` field — present from
the start, never read until now. It avoids the per-artist `search` Deezer
would require (no card carries a Deezer identifier) and returns
`spotify:track:` directly, so a tail track can never become a "not found on
Spotify".

Cached in `~/.cache/forkstify/discography/<slug>.json` — outside the
repository, as 0012 and `catalog.md` require: regenerable, never committed,
not synced. Harvested **at the moment of need** (when `e<n>` asks for more
than the card has) or by `:warm`. No expiry.

**The comfort dial finally has its third lever**: the tail's share *is* the
comfort's openness (0012 §4) — zero at the cocoon, full at exploration.

Deduplication by normalized title: Spotify delivers the same song in ten
guises, and a title already in the tops does not enter the tail. The `·`
mark.

**Not verified over the network**: the harvest needs a Spotify session, so
`:warm` has never run for real. The rest is covered by 14 tests.

## The comfort zone wired up (2026-09-05)

`engine::Comfort` implements
[0001](decisions/0001-comfort-is-familiarity.md): 0 = cocoon, 5 =
exploration, read from `[journey] comfort` in the config file and adjustable
while listening with `:comfort <n>` (with a word beside the digit: cocoon,
cautious, balanced, curious, adventurous, exploration).

Two levers, the ones `avancement.md` already called "constants to be driven
by comfort": the **adventurous branch's floor** (cosine ≥ 0.80 at the
cocoon, ≥ 0.60 wide open — **comfort 2 reproduces exactly the old 0.72 /
0.80**) and the **familiarity that tilts the draw of the heads**, bounded to
[0.25, 2.0]: we discourage, we do not forbid.

**A polarity trap recorded** in
[`comfort-zone.md`](design/comfort-zone.md) and pinned down by a test:
0012 §4's "high comfort" means the *feeling* of comfort, so the value **0**,
not 5. Read literally, the whole dial inverts.

0001's open question **settled de facto**: what the application knows of
what you know is `learned/` — our decayed, saturating plays, and failing
that `classement.json` brought onto the same scale by its maximum.

**The dial is missing its third lever**: the depth of the draw within the
pool (0012 §4), which will have nothing to set as long as the long tail does
not exist — see [`long-tail.md`](design/long-tail.md).

## The pool opened up, the doors woken (2026-09-05)

A question from Joel — "did we plan for tracks to be played without being
tops?" — which brought a gap to light: **[0012](decisions/0012-track-rotation.md)
§1 called for four sources, the engine drew from only one**. Worse, the
`doors` field had been written in **13 cards** since 09-02 and the word
appeared nowhere in `src/`:
[0011](decisions/0011-doors-an-additional-criterion.md) was asleep.

`engine::reservoir()` now adds up three of the four sources, each with its
weight: the **tops** (1.0), the **liked tracks** from `learned/` (0.8), the
**doors** (0.4, ×2.5 when the branch's direction overlaps their tags —
0011's bonus). A frequently skipped track steps back
(`weight ÷ (1 + skipped)`), a banned one leaves. The draw is weighted,
without replacement within a journey.

**Every track shown carries its provenance**: `♪` top · `♥` liked · `↳` door
· `+` outside the tops · `~` outside the catalog. Verified dry — from Joy
Division or The Fall, `↳ A Forest — The Cure` shows up.

**The fourth source is missing**: the discography's long tail (a Deezer/
Spotify API cache), which needs a cache layer that does not exist. 0012 §2's
dated cooldown is not applied either, nor 0001's comfort zone which is to
set the depth of the draw.

## The learning loop opened (2026-09-05)

`src/learned.rs` implements
[0014](decisions/0014-shape-of-the-learned.md):
`learned/artists/<slug>.toml` in the catalog, one file per artist,
**counters with decay built in**
(`plays = plays × ½^((now−last)/6 months) + 1`), `learned/marks/inbox.toml`
for the marks. Written on every gesture, silent, never contributed back.
`classement.json` (741 artists) serves as the starting familiarity.

**Seven measurements wired**: `tl` like, `ts` skip (notes and moves on),
`tb` ban the track, `tm` mark, `al`/`as` the artist's weight, `ab` ban the
artist. Plus the **automatic counting** of a full play — only `EndOfTrack`
counts, a skip is not a play.

**Three reads by the engine**: excluding the banned (artists and tracks),
the artist's weight applied to the branches that start from them, and `?`
which shows familiarity and weight. The bans go through the exclusion
channels the engine already has (`visited` by slug, `played` by title), so
without touching its signature.

**What is still missing on the read side**: familiarity does not yet feed
the comfort zone ([0001](decisions/0001-comfort-is-familiarity.md)), and
[0012](decisions/0012-track-rotation.md)'s cooldown is not applied. On the
write side, the **edits** (`tt`, `tT`, `td`, `ae`, `aL`) touch the cards and
need the layer that writes and commits the catalog.

## Additions merge by themselves (2026-09-20)

Joel: "let's make it so that PRs with only card additions are validated
automatically". Auto-merge, kept in reserve on the morning of 09-20, was
settled that evening. On the reference,
`.github/workflows/automerge.yml`:

- triggered by **`workflow_run`** when `catalog` completes on a PR — in the
  reference's context, with the right to merge, where the token of a PR
  coming from a fork is read-only;
- finds the PR by its head sha (`commits/<sha>/pulls`, since
  `workflow_run.pull_requests` is empty for a fork), reads its files: **all
  `added` in `cards/`**, otherwise "a reader decides" and nothing moves;
- merges (`gh pr merge --merge`), says so in a comment, then **regenerates
  the index on `main`** itself — a push made with the workflow's token
  triggers no other workflow, so `catalog`'s `index` job would not see it
  (it stays for merges done by hand).

`CONTRIBUTING.md` states the rule; so does `Cp`'s confirmation. Joel's PR
no. 1 touches up three cards: it waits for his reading.

## `aL` also removes, and `ae` finally opens the card (2026-09-20)

Joel, reading his PR back: King Hannah "was linked to Beirut by mistake. If
I want to remove the link from forkstify, how do I do it?" — nothing did.
Two gestures wired the same day:

- **`aL` both ways.** The modal first lists the links the card already has
  (✓, type, name, provenance note), filtered as you type; **enter on one
  removes it** — `edit::remove_link`, the line alone goes away, commit "King
  Hannah — unlink: → Beirut (similar)"; below it, the search to add one, as
  before. One gesture for links, after the model of `tl` which likes and
  unlikes. And **the engine follows immediately**: the card in memory loses
  or gains the link, and the branches recompute — no need to relaunch.
- **`ae` — the card in `$EDITOR`, in place.** What the key reader had
  prevented since 09-05: it **parks itself** (`keys::suspend_reader`, the
  reader waits for `poll` before reading, no keystroke stolen), the terminal
  leaves raw mode (`keys::raw_pause`) and the alternate screen
  (`Tui::suspend`), `$VISUAL` or `$EDITOR` opens on the card, then
  everything comes back (`raw_resume`, `Tui::resume`, a full redraw). The
  card is read again: changed and readable, it replaces the session's and is
  **committed** ("… — edited by hand", trailer `edit`); unreadable, the
  toast says so, nothing is committed, `ae` again. With no editor named,
  `xdg-open`. The loop waits for the editor: the sound carries on in its
  thread, and the end of a track waits for it to close.
- 93 tests green (`a_link_is_removed_and_the_others_stay`).
- **Joel's first try**: "`ae` works well but the screen does not redraw
  after the `:wq`". Checked with a spike (`src/bin/spike-editor.rs`, in a
  pty with `stty rows 24 cols 80` — with no size, ratatui draws nothing,
  which is what made the previous smoke tests silent about the display): the
  give back / resume / clear / redraw sequence **is indeed emitted** after
  nvim exits. Two things fixed alongside: nvim asks the terminal who it is
  on the way out (`ESC [ c`) and the answer arrived on `stdin` **after** it,
  read as keystrokes — "62;1;4c" would have taken branches 6, 2, 1, 4 —
  hence `keys::drain_input` before handing the keyboard back; and the screen
  is repainted **in place** on resume (`paint()` in `edit_card`, resuming
  with styles reset and `2J`), without waiting for the next gesture. To be
  tried again; if the screen stays empty, look at whether a key brings it
  back (the repaint) or not (the terminal).

For PR no. 1: `aL` on King Hannah, enter on Beirut, then `Cp` — the
`proposal` branch rewrites itself and the PR updates. **Done by Joel that
same evening**, with one hitch: `Cp` asked for `y` again and `gh pr create`
refused, "a pull request already exists". Detecting the open PR went through
`gh pr list --head kbyjoel:proposal`, which returns nothing — `--head` wants
the bare branch name; fixed (`--head proposal`, the owner filtered on the
answer), and the open PR now receives **the rewritten title and body**
(`gh pr edit`) on top of the branch.

## The detached fork: `y` refused by GitHub, the fork remade (2026-09-20)

Joel, on `Cp`'s `y`: "pull request create failed: GraphQL: Head sha can't be
blank, Base sha can't be blank, Head repository can't be blank, No commits
between aropixel:main and kbyjoel:proposal…". Diagnosed through the API:
`kbyjoel/forkstify-catalog` was **no longer a fork** as far as GitHub was
concerned (`fork: false`, no parent), and both catalog repositories had gone
public. **When a private repository goes public, its private forks are
detached** and become independent repositories; and a PR only opens between
repositories in the same fork network.

Repaired without touching the local clone or the other machine: the detached
repository renamed `kbyjoel/forkstify-catalog-detached`, the reference
forked again under the freed name (`gh repo fork`), `main` and `proposal`
pushed to it (same history, same `origin` URL).
`compare/main...kbyjoel:proposal` answers "ahead 1". **The detached
repository can be deleted by Joel**, it holds nothing the new fork does not.

And `Cp` now says it in one sentence instead of GraphQL's list: before
proposing, it asks GitHub for `origin`'s parent and, if it is not
`upstream`, explains the detachment and exits.

## The first real `Cp`: `gh` not found out of raw mode, and the colors (2026-09-20)

Joel ran his first `Cp`: the `proposal` branch went out ("Propose 49 cards
(46 generated, 3 edited)"), but "the confirmation prompt is missing", and
"the colors like on the mockup".
- **`gh` was not found.** It only exists on this machine through mise's
  shims; launched from Omarchy's bar, forkstify does not have a mise
  shell's `PATH`, `gh auth status` fails, and `Cp` takes the browser route —
  with no confirmation, since the click stands in for it.
  `fork::gh_command` now looks for `gh` on the `PATH`, then in
  `~/.local/share/mise/shims`, `~/.local/bin`, `/usr/local/bin`, `/usr/bin`;
  the setup uses it too. And the browser route's toast now says why ("gh not
  found or not logged in").
- **The confirmation, like screen 4**: the steps done at the head (fetch,
  worktree, commit, push), `from` → `to`, the title, **the whole body** (the
  overlay scrolls), the `gh pr create` command, the question with the `gh`
  account, and what the action will check.
- **The colors** (`tui::info_line`): a `##` title in bright, a new card `+`
  in green, a touched-up one `~` in yellow, a PR slug in blue, a key
  (`from`, `title`, `origin`…) in blue and its value in bright, the trailer
  dimmed, a glyph line (`✓ ⏹ ⊘ ↻ → ⇅`) in the toast's color, the keys of a
  hint line (`Cd`, `Cp`, `Cu`, `o`) in magenta. They apply to `Cd`,
  `:catalog` and `Cu` too. Test
  `a_catalog_line_is_coloured_by_its_shape`.

Joel's second try, binary up to date, `gh` found: "the confirmation with the
y is still missing". It was there — **below the fold**: the PR's whole body
(49 cards) pushed it to the bottom of an overlay that scrolls, and the
screen only showed the top. Now the **question is at the head**, right under
`from`/`title`, and the body is **abridged as on screen 4** — two new cards
then "… 44 more, one line each", the touched-up ones in full
(`abridged_body`, test). `Cd` has all the detail. The pushed `proposal`
branch is still there: the next `Cp` rewrites it and asks for `y`.

## Overlays scroll (2026-09-20)

The first piece of feedback on `Cd`, Joel: "if my `Cd` is large, I cannot
scroll to see everything the diff holds". The overlay cut off at twelve new
cards and the block at the screen's height. Now **every overlay scrolls** —
`Cd`, `:catalog`, `ta`, `Cp`'s PR, `Cu`'s conflicts: `j`/`k` or ↑↓ by one
line, `gg`/`G` to the two ends, the title says what lies above and below
("↑ 10 · ↓ 12 · j/k"), and the axis's selection does not move while an
overlay is open (`overlay_scroll` in `listen.rs`, `render_block` with
`scroll`). `Cd` shows the whole diff. One rendering test
(`a_long_overlay_scrolls_and_says_so`).

## README, LICENSE, and a history with no personal note (2026-09-20)

Joel wants to make the application public. Checked beforehand: no token, no
password, no address in the 188 commits; the history is kept as it is — the
dated decisions and the commits that point at them are the project's memory,
and a squash would say the opposite of what the repository is. Done:

- **`README.md`** in English (0022): what it is, what it needs (Linux,
  Premium, git, docker), installation (Omarchy plugin or `bin/build`), the
  first run (the seven steps), the card, the configuration, where the docs
  are. **`LICENSE`**: MIT, as the manifest announced.
- **A personal working note removed from the history** (Joel, 2026-09-20),
  through `git filter-branch`, and `main` force-pushed. It now lives outside
  any repository, in `~/Work/forkstify-private/`. **The other machine has to
  re-clone**, or `git fetch && git reset --hard origin/main` — its local
  history no longer matches.
- Not done, judged unnecessary: the old `amis-*.py` scripts stay in the
  history of both catalog repositories (Joel: "no big deal"), as do the
  reference's eight learned files; to be reconsidered together the day the
  reference goes public.

## The reference's action and its CONTRIBUTING (2026-09-20)

Joel: "set up the GitHub action and the CONTRIBUTING.md on the reference".
The three pieces of "Review on the reference side" are there:

- **`forkstify validate [catalog]`** (`src/validate.rs`) — every card read
  as raw TOML and as a `Card`: `format = 1`, a `name`, an `mbid` **unique
  across the whole catalog** (the same person under two files is refused), a
  file name in slug form, `links` whose target is a slug (a target with no
  card is a proposal, 0016) and whose type is in 0010's closed list or
  declared in `catalog.toml`. A name that no longer matches its file (`Ye`
  against `kanye-west`) is a warning, not an error. Exit 1 on an error. Both
  catalogs pass: 0 errors, 18 name warnings.
- **`.github/workflows/catalog.yml`** on `aropixel/forkstify-catalog`:
  `check` on every PR — only cards may change, then `forkstify validate .`;
  `index` on every push to `main` that touches the cards — `forkstify
  vectors .` and the index committed by the bot. A composite action
  `.github/actions/forkstify` builds the binary from `aropixel/forkstify`
  (cargo cache, alsa); the embedding model is cached between runs.
- **`CONTRIBUTING.md`** (English, 0022): how a proposal is made (`Cp`), what
  the action checks, how it is read — generated ones: a glance; touch-ups:
  the facts are taken, a `similar` with its note, a top if it fixes an
  error. The README points at it.

~~**For Joel to do**: the `FORKSTIFY_TOKEN` secret~~ — moot:
**`aropixel/forkstify` has been public since 2026-09-20** (Joel), and the
workflow's token is enough for the action to clone the application. The
README now installs over `https://`.

## The catalog without tooling, the reference without learned data (2026-09-20)

Joel: "remove the Python scripts in `tools/` from the catalog and clean the
reference's learned data". Done on both repositories:

- **`kbyjoel/forkstify-catalog`** (the fork, the one the application reads):
  `tools/` removed — the ten scripts each have their replacement in
  forkstify (the setup and `:library`, on-the-fly generation, `forkstify
  vectors`, `forkstify check`); `amis-*.py`, with no equivalent, go with
  them. `learned/` **stays**: it is Joel's learned data, and
  `classement.json` is read as long as `library.toml` does not exist.
- **`aropixel/forkstify-catalog`** (the reference): `tools/` and **the whole
  of `learned/`** removed — a fresh fork no longer inherits Joel's library.
  What is left is `cards/`, `vectors/`, `catalog.toml`, `.gitattributes`
  (the merge driver) and the README.
- The fork's first `Cu` will see `learned/` changed on one side and deleted
  on the other: the merge keeps his without asking (fork.rs).

## The `C` namespace — diff, propose, update (2026-09-20)

Workstream B of [`design/before-release.md`](design/before-release.md),
coded after `Catalogue.dc.html` (Claude Design, seven screens). Everything
settled on 09-19 and 09-20 is wired, in `src/fork.rs`:

- **`:catalog`** — the state in one line (origin, ahead/behind, last update,
  cards beyond the reference), and in local mode it says so.
- **`Cd`** — `:mine`'s overlay, renamed: the count and the date, the new
  cards (generated / written, tags, links) then the touched-up ones (+n −m,
  the sections affected read from the diff — tops, tags, description, link
  types —, the provenance note).
- **`Cp`** — fetch, a `~/.local/state/forkstify/proposal` worktree on a
  `proposal` branch from `upstream/main`, the state of `cards/` copied from
  `main`, a `Propose N cards (a generated, b edited)` commit whose body is
  two lists for the reviewer, `push --force`. With `gh` connected: the
  overlay shows the PR and **`y`** opens it (`gh pr create`), any other key
  sends nothing; a PR already open is updated by the push. Without `gh`: the
  GitHub comparison page, title and body in the URL.
- **`Cu`** — the learned layer committed, fetch, **merge** `upstream/main`;
  conflicts settled alone on `vectors/` (upstream, regenerated), `learned/`
  (yours), `tools/` (upstream); a card changed on both sides **stops** it:
  the merge stays in progress, the overlay names the cards and what each
  side changed, `o` opens the first one, `:catalog` resumes after `git add`
  (and `git commit`, or not). Then the index is regenerated if cards
  changed, the date is remembered, and **the session reloads its catalog**.
- **`:catalog fork <url>`** — leaving local mode.
- The gestures run in `spawn_blocking`, one at a time, and playback carries
  on. Departures: `:catalog` in an overlay, not in the flow; `Cd` does not
  scroll; `o` goes through `xdg-open`.
- 86 tests green, including an **integration test over three temporary git
  repositories** (reference, fork, clone) chaining diff, propose twice, the
  update that merges, the update that stops on a card and the resume —
  `git` entered the `forkstify-build` image for that (`Dockerfile`, image to
  rebuild: `docker build -t forkstify-build .`). **Not proved for real**:
  `Cp` through to `gh pr create`, `Cu` on Joel's fork.

## The setup after installation, after the mockup (2026-09-20)

Workstream A of [`design/before-release.md`](design/before-release.md),
coded the same day after `Installation.dc.html` (Claude Design, project
"Accueil Forkstify" — nine screens, imported by the agent). The mockup
settled the four open points: local mode kept, a single `library.toml`,
threshold ≥ 5 and at most 30 cards, both scopes accepted.

- **The first run**: `forkstify` with no readable catalog opens the setup
  instead of failing (`main::accueil`). Screen 0 lists the seven steps, `⏎`
  starts.
- **`src/setup.rs`** — the seven steps and the two exit screens.
  1 the catalog: the URL of a fork pasted in, `gh repo fork` + `gh repo
  clone` if `gh` is there and connected, or the reference cloned in **local
  mode** (`git config forkstify.local`, the sync commits without pushing,
  home says `⇅ local`); the clone goes into
  `~/.local/share/forkstify/catalog` (XDG), `upstream` added,
  `[catalog] path` written into `config.toml` (`config::set_catalog_path`,
  textual, the comments stay). 2 the git identity, only if the global config
  has none, written `--local`. 3 the connection: the phone (zeroconf in the
  background, escape skips) and the browser (`o`); **seven scopes** now
  (`user-follow-read`, `playlist-read-private`), and a token granted with
  the previous five **goes through the browser once** —
  `spotify::needs_reauthorization`, the scopes remembered in the state, and
  the screen says it is not a failure. 4 the library: `/me/tracks`,
  `/me/albums`, `/me/following`, one bar per source, the main artist alone.
  5 the playlists: their own first, space ticks, `/` filters, `⏎` harvests
  the ticked ones, remembered. 6 the comfort on the gauge. 7 the coverage:
  the ranking crossed with the catalog by bands (≥ 20, 10–19, 5–9), `o`
  generates the missing cards with a score ≥ 5 (30 at most) — one at a time
  in the background, vectors at the end, **one single commit**
  `library: N cards generated`. Screen 8 recaps in toasts, screen 9
  (`:setup`) lists the ticked steps and replays one; `:library` replays 4,
  5, 7.
- **`src/library.rs`** — `learned/library.toml`, a file in English (`name`,
  `spotify`, `liked_tracks`, `liked_albums`, `followed`, `playlist_tracks`,
  `score`, `sources`, the date and the ticked playlists), with
  `classement.py`'s formula unchanged; `learned.rs` reads it first, and
  `classement.json` as long as there is no `library.toml`.
- **`keys::parse_setup`** (digits, `j`/`k`, `o`, space, `⏎`, escape) and
  **`tui::render_setup`** (the step and its gauge to the right of the
  header, the lines: choice, field, checkbox, bar, step, key/value, names).
  A field opened after another no longer keeps the previous one's line (a
  text-mode generation — a bug seen in the smoke test).
- **Accepted departures**: the generation (7) and the harvest (4) are
  watched, escape stops them; `:setup` and `:library` close the session (the
  sound stops) and home comes back on the replayed catalog. The `tools/`
  scripts stay in the catalog until `:library` has run on Joel's fork.
- 81 tests green, no warnings; a smoke test of the whole thread (clone by
  URL, identity, comfort, summary) on temporary XDG folders. **Not proved in
  a real session**: the harvest, the playlists, the coverage generation,
  `gh`.

**On Joel's next launch**: the browser opens once for the two extra scopes,
then `:library` from home harvests his library and replaces
`classement.json`.

## `fg<n>` — generating a gap without taking it, and a gap's branch walks (2026-09-20)

Workstream C of [`design/before-release.md`](design/before-release.md),
coded on the day of the call. Joel: artists without a card proposed as gaps
forced you to queue them to get the card; he wants "to generate them, and
have it propose new branches accordingly", and "a branch regenerated like
the others, with one track by the generated artist and other tracks by other
artists".

- **`fg<n>`** (`Cmd::ForkGenerate`, `After::Gap`): gap n's card is born —
  composed, vectorized, committed, adopted by the session as today — and
  **nothing is queued**. On arrival, the "○ no card yet" row becomes a
  playable branch after the branches shown, the others do not move (the
  reason `⏎` draws among what is shown), and the toast gives its number. On
  a branch number, `fg<n>` answers "f<n> takes it".
- **The gaps refresh** around the context *and* the fresh card
  (`refresh_gaps`): its own links into the void appear in grey in their turn
  — the catalog grows along its links, one notch further. The next recompute
  starts from the list as it stands, like `fr`.
- **A gap's branch is a walk** (`engine::branch_from`, the `walk` behind
  `propose` and `wander`, the fresh card at the head, the link's reason and
  proximity as reason and weight). A fix along the way: `branch_to` — the
  path of `f<n>` on a gap — built the branch with `encore`, hence n tracks
  by the generated artist alone. `f<n>` and `fg<n>` both go through the
  walk.
- Tests: `fg2` parses, the grammar stays prefix-free; a fresh head's branch
  crosses more than one artist, an unknown head gives nothing. 72 tests
  green, no warnings. **Not proved in a real session.**
## The workbook of the last three workstreams before release (2026-09-19)

Joel: "refine the last things before we can release the project" — the setup
after installation, a "catalog" namespace (`:mine` renamed diff, a PR of the
new cards towards the reference, an update of the fork from the reference),
and generating a gap without taking it (`fg<n>`), with the branches then
proposed using the fresh card. The workbook is
[`design/before-release.md`](design/before-release.md): for each
workstream, what is asked for, what is proposed, what is left to settle; the
proposed order (C, then B, then A); and what release needs on top.

Proposals to approve, in short: the setup in **seven steps** (a forked
catalog or local mode, the git identity, the connection, the library, the
playlists to tick, the comfort, the coverage by generation),
`learned/library.toml` in English in place of `classement.json`, two more
OAuth scopes; the **`C`** namespace for the catalog (`Cd` diff, `Cp`
propose, `Cu` update — the letter settled by Joel that same day, after
ruling out a `c` shared with comfort), a PR that carries **the state of the
cards** on a `proposal` branch from `upstream/main` (never the learned
layer, never the vectors) and opens in the browser, a **merge** rather than
a rebase because `main` is shared by two machines; `fg<n>` which turns the
gap into **a branch at its number** without redrawing the others, then
refreshes the gaps. Settled the same day: `C`, the merge for `Cu`, and for
`Cp` the PR through `gh` with confirmation when it is there and connected,
the browser otherwise. On 2026-09-20, against the fear of laborious
validations: on Joel's fork, 46 new cards all generated against 3 touched
up — hence a **GitHub action** on the reference (checks, index regenerated
on merge), a PR **composed for the reviewer** in two lists, and a **merge
rule** written into a `CONTRIBUTING.md` (generated: a glance; touch-ups: the
facts are taken, a `similar` with its note, a top if it fixes an error).
Then one single `proposal` branch, rewritten, and the name `Cp` kept:
**workstream B has nothing left to settle**. Workstream C, on 2026-09-20:
the branch born of a gap is a **walk** like the others (`engine::walk`, the
fresh card at the head, other artists afterwards), not an encore of the
generated artist — which fixes the current `f<n>` on a gap along the way.
Noted along the way: the reference still carries Joel's learned data, to be
removed before it goes public.

## The engine's numbers are tunable in `config.toml` (2026-09-17)

Joel: "push the logic of *taking back the algorithm* all the way and give
whoever installed forkstify the ability to change the value of every number
(like `ARTIST_COOLDOWN_HALF_LIFE`, `LESS_OFTEN`, `WEIGHT_FLOOR`…) through
the configuration file". **Decision
[0023](decisions/0023-engine-numbers-are-tunable.md).**

- **A `[tuning]` section** in `~/.config/forkstify/config.toml`, twenty
  named settings, all at their former default value: the cooldowns
  (`track_cooldown_floor` / `_half_life`, `artist_cooldown_floor` /
  `_half_life`), taste (`less_often`, `more_often` — `0` = the mirror of
  `less_often` —, `weight_floor`, `weight_ceiling`), familiarity
  (`plays_reference`, `plays_half_life`), the pool (`top_weight`,
  `liked_weight_cocoon` / `_open`, `door_weight`, `door_bonus`,
  `tail_weight`) and the adventurous leap (`leap_floor_cocoon` / `_open`,
  `leap_trust_cocoon` / `_open`). The first run's template lists them all,
  commented.
- `config::Tuning` + `config::tuning()` (loaded once, at launch);
  `engine.rs` and `learned.rs` no longer hold a numeric constant. An absurd
  value is reported on stderr and reset to its default, alone.
- Out of scope, deliberately: the interface delays and the shapes of the
  draw (`take(6)`, the powers). See the decision.
- Two config tests (parsing, guard rails). 71 tests.

**On an existing machine**: the configuration file is not rewritten; with no
`[tuning]` section, everything is at its default. Copy the section from the
template (`src/config.rs`, `TEMPLATE`) to have it at hand.

## `fr` starts from the list as it stands (2026-09-17)

Joel: "When I do an `fr`, the songs added to the playlist through a `ti` or
through an `e` from a discography are not taken into account. It should take
the playlist's full current state into account. Same for the titles added
with `fw`."

The cause: the engine's state (`state()`) only read the rounds register —
branches taken, `e<n>` encores, `fw`. A `ti`, an `e` in the discography or a
`J`/`K` touch the queue without writing a round: `fr` started from the last
round, and could propose titles already in the queue again.

- **The list is authoritative.** `state()` now bases the state on the axis
  (past, current, upcoming): the **context** is the list's last segment
  (`engine::segment_of` — from the last segment head, a branch or "inserted
  (ti)", to the end; the whole list if there is no head, the seed's case),
  its artists join the **universe** and the visited, and **every title on
  the axis counts as played**. The rounds stay the fallback when the axis
  holds nothing known (a track outside the catalog), and the register `fu`
  pops from.
- An accepted consequence: after `fn<n>` (a branch inserted after the
  current track, the rest kept), the directions set off from what **ends**
  the queue, not from the inserted branch — that is what the list says.
- `fu` empties the queue **before** re-reading the state, and takes the
  previous artist from the register, not from the list.
- Test `the_last_segment_of_the_playlist` (69 tests).

## The whole repository goes English (2026-09-21)

Joel: "convert every document of the project into English, and state in
AGENTS.md that everything generated must be generated in English."
**Decision [0024](decisions/0024-everything-in-english.md)**, which
supersedes the "Language" part of
[0022](decisions/0022-english-interface.md): the interface went English on
09-10, the prose follows.

- **The 44 documents are translated and renamed.** `docs/conception/` →
  `docs/design/`, `avancement.md` → `progress.md`, `atouts.md` →
  `strengths.md`, `reglages.md` → `tuning.md`, and every decision keeps its
  number with an English slug. `git mv` throughout, so `git log --follow`
  still reads on every file.
- **A decision is translated, not revised**: same content, same date, same
  status. Names on disk quoted in an old decision keep the spelling they had
  that day (`catalogue.toml`, `fiches/`, `usage/`), and 0010 says in a line
  that 0022 renamed them.
- **The cross-links are rewritten**, in the documents and **in the code**:
  some thirty `docs/conception/…` references and French decision slugs in
  `src/`, including the one in `config.rs`'s `TEMPLATE`, which the user
  reads in their `config.toml`. Zero broken links, checked over every `.md`.
- **The last French comments** in the code are translated (`embed.rs`,
  `validate.rs`, `listen.rs`, `engine.rs`, and "chantier" → "workstream"
  everywhere). What does not move: `embed.rs`'s vectorized text (the index
  depends on it, 0022 §5), artist names, track titles and Joel's quoted
  words.
- **`AGENTS.md` is in English** and carries the rule in one line, under "How
  the agent works here": everything generated is generated in English,
  including the commit messages the agent writes. French remains the
  language of the exchange in the terminal.
- Two duplicated 2026-09-14 headings in this file are merged along the way.
  93 tests green, no warnings.

**Left to do**: the edit commits the *application* produces still speak
French ("Cat Power — tops : +2 −0") — see the pending fixes below.

## Installing without Docker: a GitHub release and an AUR package (2026-09-21)

Joel, while trying a clean install: "can we ship a binary so the user does
not have to have Docker?". The binary lends itself to it: 56 MB, and only
ALSA, libstdc++, libgcc, libm and libc as dynamic dependencies — ONNX
Runtime is already statically linked.

- **`.github/workflows/release.yml`**: on a `v*` tag, checks that the tag,
  `Cargo.toml` and `manifest.json` agree, runs the tests, compiles in
  `rust:1-slim` (the same image as the `Dockerfile`, so CI publishes what
  `bin/build` produces), strips the binary and attaches
  `forkstify-<version>-x86_64-linux.tar.gz` and `SHA256SUMS` to the release.
  It is the application repository's first CI.
- **`omarchy/install.sh` rewritten**: the published binary first, with its
  digest verified — never an install past a mismatch —, and building in a
  container only as a fallback or on `--from-source`. It does not touch a
  `forkstify` put there by a package manager.
- **`packaging/aur/forkstify-bin/`**: `PKGBUILD` and `.SRCINFO` for Arch.
  Depends on `alsa-lib`, `gcc-libs`, `glibc` and `git` (the catalog is a git
  repository); `github-cli` and `xdg-utils` optional. `sha256sums` is at
  `SKIP` as long as no release exists: `updpkgsums` fills it before
  publishing. The procedure is in `packaging/aur/README.md`.

The package puts `/usr/bin/forkstify` in place but not the widget, which
stays `omarchy plugin add` (0021); the two complement each other, the widget
testing `command -v forkstify`. **Left to do: tag `v0.1.0` to try the
workflow for real.** The fastembed model (241 MB) remains the big cost of
the first run, independent of all this.

## Artist freshness and a tail modulated by familiarity (2026-09-14)

The small-circle feedback (usage-feedback no. 13), wired.

- **Freshness at the artist level** (`Learned::artist_freshness`, half-life
  4 days, floor 0.3): an artist heard recently steps back as a branch head,
  and recovers over a few days. Applied to the graph's heads, to the
  adventurous branch and to the `stay` branch. It breaks the reinforcement
  loop that was tightening the circle.
- **A tail modulated by the artist's familiarity**: in `reservoir`,
  `share = tail_share() × familiarity`. A new artist is led by their tops, a
  known artist opens up their long tail. Lowering comfort widens the artists
  without bringing in deep cuts at random.
- The tail test is rewritten (familiar ⇒ tail, new ⇒ tops), with an
  `artist_freshness` test added. 68 tests.
- **The data is already synced**: `plays`/`last` live in `learned/`, version
  controlled in the fork and synced by 0017. Freshness travels between
  machines with no new file (Joel's question, 2026-09-14).

## `:warm` on an empty tail, and a card with the wrong identifier (2026-09-14)

Joel: impossible to get Jarvis Cocker's discography. Two causes.

- **The card pointed at the wrong Spotify.** `2kTHIUipN0SYKBbmcTCLfQ` is
  "Jarvis Branson Cocker", an almost empty homonym (2,176 listeners, with no
  discography of their own); the real one is `13W7XLRXdWeLmIu9vacE1w` (the
  profile verified). Checked on open.spotify.com, fixed in the catalog. The
  API was answering, then, but with zero albums.
- **An empty tail was cached and blocked the retry.** `:warm` saw `[]` in
  the cache and said "already cached, 0 tracks" without ever trying again.
  `:warm` now **forgets the cache before harvesting**, so it always makes
  the call again; and a harvest with zero tracks says so clearly ("its
  Spotify identifier may be wrong") instead of passing for a success. The
  empty cache on disk was deleted.

## `:warm` harvests the artist under the needle (2026-09-14)

Joel: `:warm` was taking the context's last artist (`state().1`), not what
is playing or the highlighted row. It now uses the same target as
`e`/`t`/`a` (0020): `target()` — the selection, otherwise the current track
— falling back on the context if the target is outside the catalog.

## A little color on the track info panel (2026-09-14)

Joel: "put a little color on the track information window". `info_line` in
`tui.rs` tints the labels of the `ta` panel (featuring, album, tags, from
here, off-catalog) in bold cyan, brightens their value, and turns the
metrics line (familiarity, weight, links) yellow with discreet separators.
Lines that are not "label: value" — the rows of the help menu, which shares
the same panel — stay grey, as before. Cover art in `ta` is still waiting
for the terminal's graphics protocol.

## Resume resumes the whole journey, and nothing goes to stdout any more (2026-09-14)

Joel, two points.

- **"Resume" (`r`) picks the whole current journey back up**: history,
  current track and upcoming tracks, instead of starting from the last track
  alone. `LastSession` now carries `past`, `current`, `queue` and `rounds`
  (Stop/Source/Head/Round derive serde); `remember` records them on exit,
  `restore` puts them back and replays the track that was playing. An older
  `last.json`, without those fields, falls back on the old behavior
  (starting from the last track).
- **No journey written to stdout on exit any more.** `run` no longer returns
  the artist list and neither caller prints "Journey: …": the alternate
  screen is given back, and nothing shows behind it.

## Comfort is kept from one launch to the next (2026-09-14)

Joel: "I'd like forkstify to remember the last comfort zone chosen". A
`~/.local/state/forkstify/comfort` file, written on every change
(`config::remember_comfort` on `c<n>`, `:comfort`, a confirmed `cc`, home
and listening) and read back at startup (`config::comfort_at_start`, called
everywhere the old code read `config.journey.comfort`). The state outranks
`config.toml`, which becomes the first run's seed.

## Four pieces of usage feedback: taste, info, gauge, album (2026-09-14)

Joel, after a few days.

- **`tl` toggles liked / not liked.** On an already liked track, `tl`
  removes the like **with no penalty** — `ts` remained "less often + remove
  the like", and the plain removal was missing. `learned.track_liked` /
  `unlike_track`; it holds while listening and in the discography.
- **`ta` — track about**, a new key (an English word, not "fiche"): album,
  featuring, year when the discography has them, plus tags, familiarity,
  weight and the first branch. **It replaces `?`/why**, whose reason is
  folded into it. Featuring read from the title (`feat.`/`ft.`/`with`),
  album and year from the discography cache, with no network call.
- **The comfort gauge** is now **at the top right on both screens, with the
  editing look permanently** (`comfort_spans`), with `cc` adding "↑↓".
  **Home's status only shows when degraded** (Joel doubted its usefulness
  continuously): red, second line, otherwise nothing.
- **⏎ on an album row** in the discography **listens to the whole album**:
  its tracks open a new seed in order, then the branches set off from the
  artist (`start_album`). On a track, ⏎ keeps the 09-11 meaning (set off
  from it).

Cover art in `ta` is left for later: it needs the terminal's graphics
protocol (sixel/kitty), a separate workstream.

## `aL` links to an artist chosen from the search (2026-09-14)

Joel: "I don't understand the gesture for linking one artist to another… I
was listening to King Hannah and I wanted to link them to Peter Kernel".
`aL` linked to the artist **you had come from**, an implicit target no
screen announced, and one that could not reach an artist outside the
journey.

`aL` now opens the search modal, with the header "link <artist>"; enter on a
row writes a `similar` link in the current card towards the chosen artist. A
catalog target (`Hit::Artist` or a title with a card) or one outside the
catalog (a slugified name — a link towards a missing card is a proposal,
0016). A `link_from` carried by the `Finder`, resolved at the head of
`take_found`; the edit commits as before (it counts at the next launch). It
works on home as while listening. A current artist with no card cannot be
linked: the toast points at `:generate`.
## `:generate <name> <mbid>` offers instead of overwriting (2026-09-11)

Joel: with an mbid, `:generate` started a new list and overwrote what was
playing. Now, if there is a list in progress (a track playing or a non-empty
queue) and an mbid is given, the card is made but **the journey does not
start**: a success toast that lingers longer (`SEED_OFFER_SECONDS`, 12 s)
offers to set off from the artist — **⏎** accepts and replaces the list, any
other key keeps the list and does its job. A new `After::Offer` branch, a
pending seed `pending_seed` consumed by enter in `on_cmd`. With no mbid, on
home or with nothing playing, the previous behavior does not move. The toast
now carries a duration of its own (`linger`).

## Branches no longer scroll past into the void, and the card reopens (2026-09-11)

Two pieces of feedback from Joel after a real session.

- **Branches could be chosen endlessly without playing.** Since the tail is
  harvested for the proposed artists, a branch can draw a tail track (at
  comfort 3, the tail weighs). A track unavailable in the region ends the
  instant it starts: the branch runs out, `auto_advance` draws another, with
  no sound — and nothing stopped it. A safeguard: `MAX_DRY_ADVANCES` (4)
  counts the branches chained without a track reaching the speakers; past
  that threshold, playback stops and hands control back ("tracks may be
  unavailable in your region"). The counter falls back to zero as soon as a
  `Playing` arrives.
- **The Omarchy card did not reopen forkstify when it was off.** The "Show
  forkstify" button pointed at the bare word `forkstify`, which also caught
  a terminal left in `~/Work/forkstify`: focus went to that shell instead of
  launching. Back to `omarchy-launch-or-focus-tui forkstify`, on the app-id
  `org.omarchy.forkstify` — precise, as before the button was added.

## Enter in the discography sets off from the track (2026-09-11)

Joel: "I want to be able to start a new seed from a song on the discography
screen (with enter?)". Enter kept the 09-08 meaning, writing the batch. The
two stack: enter writes the batch if there is one (a commit), then, **on a
track, sets off from it** — `start_journey` on `Choice::Track`, like the
search. On an album, enter only writes; a banned track does not set off. The
modal's handler is synchronous, so the seed goes out through
`start_requested` after it, like `:search` and `:wander`. Detail in
[artist-exploration.md](design/artist-exploration.md).

## `fw` — going far away, or to someone (2026-09-11)

Joel: "let's implement fw. I also want to be able to do `fw <artist name>`
to aim at a particular universe". Feedback no. 6 is settled in its (a)
reading, leaving the universe, with an optional target.

- **`engine::wander`**: with no target, the head is drawn among the artists
  furthest from the journey's center — outside the journey and everything
  one link away from it, below the comfort floor (what the adventurous
  branch refuses), with unplayed tops; the furthest weighs the most, and the
  dial leans as for any head. With a target, the head is that artist,
  whatever the distance. Then the same walk as a branch. A test pins both
  cases down.
- **The key**: `fw` opens the `:wander ` line already filled in (`read_line`
  takes the start of a line); enter alone goes far away, a name goes to
  them. `:wander [artist]` is the spelled-out command. The name resolves
  through `search_names` on the catalog; if absent, the toast points at
  `:generate`.
- **Where**: the branch goes at the end of what is decided, like `f<n>`. To
  settle in use: if "go off to something completely different" means now,
  `fn`/`f!` have the gesture, and `fw` could take it.

Joel, before relaunching: "the home page mentions a random with enter, which
is not true" and "cc + arrows does not work".

- **Enter on home** took the page's first door, whereas the screen and
  [home-screen.md](design/home-screen.md) promise "at random — a weighted
  draw, the door that asks you to choose nothing". It is now true: a draw
  over all the page's doors, weighted by what the dial does to the artist's
  familiarity (`Comfort::favours`, the engine's own) — the familiar at the
  cocoon, the unknown wide open, never a zero weight. A highlighted row
  keeps priority.
- **`cc` on home** did nothing: home took the key before the dial was
  consulted, and did not know about `ComfortMode`. The dial now goes ahead
  of home in `on_cmd`, `cc` opens it from home, the gauge lights up as while
  listening, and confirming only recomputes the branches if there is a
  session.
- **The gauge looked "odd" while setting it** (Joel, right after): dial mode
  turned the whole gauge black on cyan, so the full blocks went black and
  the empty ones colored — the reverse. The blocks keep their color, only
  the words light up, on both screens.
- **The blocks in reverse order** (Joel: "when I go to cocoon, the never
  played come first… that's counter-intuitive, no?"):
  [home-screen.md](design/home-screen.md) says "at the cocoon the regulars
  first, at exploration the neglected", and the code tested `comfort ≥ 4` to
  put the neglected first — a leftover of the dial's old meaning (5 = cocoon
  since 2026-09-06). Inverted, and a test pins the meaning down at the four
  corners (5, 3, 1, 0). `home.rs`'s first test.

## The tail follows the branches (2026-09-11)

Joel, "very happy" after a few days of listening (noted in
[strengths.md](strengths.md)), but at comfort 3 "never any long tail".
Checked in the code: a branch never harvested the discography — only `e<n>`,
`:warm` and `ad` did, and 16 artists out of 314 had one cached. The weight
itself was right.

Option 1 chosen by Joel: after every `recompute`, the artists of the
proposed branches with no tail are **harvested in the background**, without
a word, as soon as comfort opens the tail up. `harvesting` becomes a map
slug → silent, so that the "discography — loading" toast only serves
requested harvests. Detail in [long-tail.md](design/long-tail.md).

A first wiring redrew the branches still proposed when the tail arrived; in
use, "the songs in the branches change immediately", and Joel does not want
that. Between waiting for the harvest before showing and showing the tops
then letting the cache serve the next draws, **the second** is wired (the
simplest, reversible): a proposal once shown does not move. `engine::redraw`
and its test are removed. **To be tried: the `·` mark should appear from the
next draws on, not on an unknown artist's first one.**

## The bar's card finally follows the needle (2026-09-11)

Joel: the Omarchy card's progress bar "stays at 0:00 while a track is
clearly playing" — the return of the 09-10 bug. This time the bus is not at
fault: `busctl` gives the position, the length, "Playing", and `Seeked` does
go out on every track. The fault is in Quickshell: `MprisPlayer.position` is
**computed on every read** (last sample + elapsed time) but the
`positionChanged` signal is never emitted during playback — a QML binding
therefore keeps the value read when the player was discovered, or the one
from the last `Seeked`: 0 at the start of the track. Verified in a separate
Quickshell instance: the bound property stays at 152.91 s while a direct
read advances; a call to `player.positionChanged()` resynchronizes the
binding. The widget gains a one-second `Timer`, active only **while the card
is open and the track is playing**, that asks for that signal. The 09-10
`Seeked` stays useful for seeks (`h`, a correction). Recorded in
[omarchy-bar.md](design/omarchy-bar.md).

## Ye and Kanye West are one (2026-09-10)

After the previous fix, `enter` on "Kanye West" answered "Ye already has a
card" and stopped. Two causes:

- **The collection doubled the artist.** The `kanye-west` card carries the
  name MusicBrainz gives them today, "Ye"; the Spotify library still says
  "Kanye West". The collection matched the ranking against the cards **by
  name**: two rows, "Ye" with a card but zero familiarity, "Kanye West" with
  no card. The `learned/` seed is now **indexed by slug**, and familiarity
  and likes are looked up by the card's slug or by the displayed name's
  slug: one row, the right familiarity. Test
  `le_seed_se_retrouve_par_le_slug_quand_le_nom_a_change`.
- **An existing card blocked the gesture.** `:generate` on an artist who has
  a card said "already has a card" and did none of what was wanted of it.
  Now the intent (`After`) runs anyway, through the same path as a fresh
  card (`Job::Existing`, `after_card`): enter sets off from them, `ad` opens
  their discography.

The card is still called "Ye": that is MusicBrainz's name of the moment, and
the card is Joel's — an `ae` renames it if he prefers "Kanye West".

## Enter on an artist with no card generates, and everything is said in a toast (2026-09-10)

Joel, on Kanye West highlighted in the collection: "it tells me 'Kanye West
has no card: nothing to branch from'". Yet arriving at an artist means
making them a card (0016), as `ad` has since that morning and as the search
modal does: `enter` on a row with no card goes through `:generate` — the
card is born, and the journey sets off from them.

And "the notification appears at the bottom and is not very visible. Note it
as a rule: every notification must appear as a toast." The 09-08 rule
already said "no more status line", but home kept its bottom line for what
it had to say (`(unknown: …)`, "nothing highlighted", whatever `tell` handed
it). Now **everything goes through the toast**, under home as while
listening: home drops what it has to say, the session picks it up after
every key and lays it out as a panel; `tell` no longer distinguishes the
screens. The rule is recorded in
[`application-shape.md`](design/application-shape.md) § "Everything is said
in a toast", test `the_home_says_everything_in_a_toast`.

## The next track moves up into the playback line (2026-09-10)

Mockups **4a** and **4a′** of `Lecture.dc.html` (Claude Design, project
"Accueil Forkstify"): the "up next" line under the bar cost a footer line to
repeat what the list shows two lines higher, and as long as a line followed
the bar, the eye took it for a separator. Wired as is:

- **The footer goes from three lines to two**: the playback line carries the
  whole time axis — `▶ what is playing — artist  (2 / 10) │ then ♪ next —
  artist` on the left, `♪ top │ 1:48 / 3:49 -2:00` on the right —, then the
  bar, which closes the footer. Same thing under home.
- **`→ fork in 8`** moves up into the title bar with the segment counters,
  in place of "n ahead": it is a state of the journey, not of playback.
  `→ fork next` when the queue is empty.
- **4a′'s order of sacrifice** as the window shrinks, with the right-hand
  block untouchable: 1. the next track's artist · 2. `then` and the counter,
  the `│` is enough · 3. the provenance and the remaining `-20:44` · 4. the
  current title cut with an ellipsis, never below 16 characters · 5. the
  next track leaves the line and the list marks it **`▸` in the gutter**
  (4b's fallback: ` 2 ▸↻ ♪ Israel`). One `…` per line at most; the next
  track's title is never truncated. No fixed thresholds: every step is taken
  as soon as the previous one does not fit.
- **Settled pending better**: if even the title alone does not fit, the
  current artist disappears entirely rather than take a second ellipsis (the
  mockup showed both cut, but its note forbids two cuts). Reversible.

Tests: the line at widths 170 / 145 / 138 / 120 / 96 / 72; the `▸` gutter at
60 columns. `Bar` loses `ahead`.

## The interface goes English (2026-09-10)

Joel wants to publish a first version soon, usable by as many people as
possible: **everything shown is now in English**
([0022](decisions/0022-english-interface.md)) — TUI, toasts, key tables,
command-line output, the `config.toml` template, the Omarchy widget and its
`install.sh`, the engine's labels (`liked` · `tail` · `non-top` ·
`off-catalog`, `shared members`, `close to the branch's center`…). The
subcommands follow: **`journey`** (formerly `parcours`) and **`listen`**
(formerly `ecouter`). The configuration's `[catalogue]` section becomes
`[catalog]`, with the old name still read. The notes written into the cards
by `td`/`aL` are in English (`set while listening, <date>`). What does not
move: `embed.rs`'s vectorized text (the index depends on it), the spikes in
`src/bin/`, and the documentation, which stays in French. In the same pass,
**all the code comments are translated** (~1,000 lines, only comments
moved, tests green), then the **51 test names** and their assertion
messages; only the spikes' output is left in French.

## The agent: an AI driving forkstify from the outside (2026-09-10)

An idea of Joel's: an `:agent` command that passes a prompt to a connected
AI (the Claude Code on his machine) — "build me a playlist of 20 tracks in
the mood of Kanye West, Drake, Kendrick Lamar" —, with the AI using
forkstify's tools, the catalog and the listening session, after an exchange
if it needs clearing up. Discussed, nothing coded; the direction is recorded
in [`agent.md`](design/agent.md).

In short: **the agent drives, it does not choose in its head** — it
searches, generates cards (`:generate`), asks for branches, reads their
reasons and queues; the playlist is the by-product, and the catalog has
grown. And **the agent is outside**: no LLM client and no key in the binary.
Floor 1, with no `:agent`: a control socket and `forkstify cmd ':…'` plus a
few JSON reads — the agent's API is 0013's `:` commands, and the
conversation happens in Claude Code. Floor 2, `:agent` in the TUI with an
external command configured, only if floor 1 turns out to be too heavy in
use. Six questions to settle in the note (the generation ceiling, the trace
in the queue, "off the top of its head" tracks, the name, the trailer,
whether floor 2 is necessary).
## A day of listening: the queue, the target, generation, the liked (2026-09-09)

Joel's first real long listening session, and his feedback handled as it
came — step 1 of the next steps is **under way**. In order:

- **The playlist showed a truncated queue.** The queue is a `VecDeque`;
  after a `push_front` (a branch taken "now", going back, `ti`) the buffer
  wraps and `as_slices().0` only returned its first half: a chosen branch
  was missing, or came back a few tracks later. `make_contiguous()` before
  drawing.
- **`tx` existed** but was missing from `t`'s hints; added, and its index
  now follows the same axis as the movement.
- **The encore targeted the end of the chain.** Since choosing a branch
  appends to the queue, the "current" drawn from the rounds is the last
  artist stacked, not what is playing: an `en3` served the wrong artist.
  Hence **decision [0020](decisions/0020-the-target-of-a-gesture.md)**: a
  gesture targets the **highlighted row, otherwise what is playing**, for
  `t`, `a` and `e`; `ts` and `tb` only move the music forward if they target
  what is playing; `en<n>` and `e!<n>` land **behind the highlighted row**
  when it is still to come. Feedback no. 12 (the target of `t`/`a`) is
  closed by this.
- **La Ruda**: five tops set by hand, and the card renamed "La Ruda Salska"
  — the MusicBrainz name is not Spotify's, and resolving a track searches by
  name. The question is noted in
  [on-the-fly-generation.md](design/on-the-fly-generation.md).
- **`:generate <name> <mbid>`**: an identifier found by hand replaces the
  search by name; if MusicBrainz stays silent, a minimal card flagged for
  review; an artist proposed as a gap takes their branch. Read from home as
  from listening.
- **"Lojo not found"**, two causes: MusicBrainz answers 503 in bursts (we
  wait through six attempts over half a minute, and say "busy" rather than
  "not found"); and a name coming from a slug has lost its apostrophes
  ("Lojo" for Lo’Jo) — **Deezer lends the spelling**, verified against the
  cards' key. A network test, ignored by default.
- **`docs/atouts.md`**: Joel's positive impressions, dated and quoted, to
  list the strengths when the time comes. First entry: rediscovering what
  Spotify never offered, coherence under control, unexpected all the same.
- **Home shows the liked by default**, `v` switches to the whole catalog.
  Liked = a "more often" or a ♥ here, a track, an album or a follow on
  Spotify (`classement.json`).
- **The guests on a liked track are not liked** (Bosh, Bossikan, Bow Wow —
  Joel's son): the harvest scripts now count only the main artist; the
  harvest relaunched by Joel, the ranking recomputed: 605 ranked artists
  instead of 741.
- **`al` / `as` / `ab` on home**, on the highlighted row. `as` sets an
  `unliked` flag in `learned/artists/<slug>.toml` that outranks Spotify and
  survives the harvests; `al` clears it; the 0017 merge treats it like a
  ban. An artist with no card is written and read back under the slug of
  their name.

Two design questions noted, partly settled: **removing an artist from the
liked** (done, above) and **a smooth setup** — connection, library import,
playlists to tick — settled as "first run *and* replayable", with a Claude
Design mockup to come from Joel before coding
([first-run.md](design/first-run.md)).

## The vector is born with the card (2026-09-09)

Joel chose (b): **the application does its own vectorizing**
([0019](decisions/0019-the-application-vectorizes.md)).

- **`embed.rs`**: the text composition carried over word for word from
  `vectoriser.py` (verified identical over the reference's 316 texts,
  `forkstify vectors --texts` against `vectoriser.py --textes`), the model
  through `fastembed` (rustls features, the quantized variant,
  `max_length = 128`, cache in `$XDG_CACHE_HOME/forkstify/fastembed`),
  writing one line into `vectors.jsonl` in slug order, and full
  regeneration. `Card` now carries `begin`, `end`, `origin`, `description`.
- **In session**: `Job::Generated` composes the text and sends the model to
  the background (`spawn_blocking`), `Job::Vectorized` adopts the card
  **and** its vector in the same commit (`Edit.also`). If the model is
  missing, the card comes in anyway and the toast says "without vector". On
  the first computation, the toast warns that the model is downloading.
- **`forkstify vectors [catalog] [--texts]`** regenerates the index and
  `meta.toml` (English keys, `max_length`, `normalized`). The import does it
  within its commit, with no docker.
- **Build image**: `g++` added to the Dockerfile. Binary: 23 → 58 MB.
- **The reference index regenerated** by the application and pushed to the
  fork (`dd82e8d` on the catalog side): cosine ≥ 0.999999 against the old
  one, norms at 1. `tools/vectoriser.py` marked as replaced, kept on record.

**Left**: editing a link in session does not recompute the vectors (it only
counts at the next launch) — noted in the design note. The regenerated index
is on the fork, not yet on the `aropixel` reference: to be pushed.

## The fastembed trial in Rust (2026-09-09)

To settle how a generated card gets vectorized, a throwaway spike in
`~/Work/tries/fastembed-spike` (outside the repository) vectorized the
reference's 316 texts with the `fastembed` 6 crate and compared them to
`vectors/vectors.jsonl`. Result: **cosine ≥ 0.999999 everywhere at
`max_length = 128`** (at 512, the crate's default, the rich cards diverge
down to 0.82), cold build 26 s, binary +35 MB, `g++` required in the build
image, a 241 MB model downloaded on first use, 14 ms per text. The default
features pull OpenSSL in: take the `rustls` variants. Found along the way:
the Python reference **is not normalized** (norms 2.5–3.6), which the
engine's centroid suffers from. Figures, conditions and the direction (b,
with a cargo-feature fallback) in
[design/on-the-fly-generation.md](design/on-the-fly-generation.md).
**Joel's call.**

## A title's versions are told apart in the search (2026-09-09)

Feedback from Joel: "when the song appears several times (*Quand on n'a que
l'amour*), I cannot tell which is which". The modal's `[spotify]` rows
carried only title, artist and a generic mention: five Brel versions
(studio, Olympia, a best-of…) made five identical rows.

- `search_tracks` now brings back **album, year and length** (`SearchHit` in
  `spotify.rs`, in place of the title/artist/uri triple).
- A Spotify row's note says them **first** — `Olympia 64 · 1964 · 3:07 ·
  branch next` — then what enter does: `branch next` when the artist has a
  card, `⏎ generates the card` otherwise. The old parentheses
  `(branch next) the card exists` / `(off-catalog — ⏎ generates the card)`
  go away; the group's header already says "off-catalog unless stated".
- The catalog is untouched: its titles are already deduplicated by (title,
  card), and the artist is enough to tell them apart.

On a narrow terminal, it is the end of the note that gets cut — so the
mention, never the album. Verified dry (tests); to be confirmed in use on a
title with several versions.

## Generating a card on the fly (2026-09-09)

Joel, that morning: "how do I add an artist? I feel like listening to
Jacques Brel but he is not in the catalog. I could find him through the
Spotify search, but I cannot play the track and it does not create the
artist card." Then: "yes, I want to be able to generate on the fly."

That was the unwritten half of
[0016](decisions/0016-broad-base-and-on-the-fly-generation.md). The point
the decision had left open — **when** generation fires — is settled:
**both**, the search and arrival. The subject has its own note,
[design/on-the-fly-generation.md](design/on-the-fly-generation.md).

- **`src/generate.rs`** — `tools/generate-cards.py`'s pipeline ported to
  Rust: MusicBrainz (identity, dates, origin, genres, typed relations) then
  Deezer with no key (five tops, four similars). Four calls, about three
  seconds, in `spawn_blocking` like the discography harvest. MusicBrainz's
  one-request-per-second limit is respected, and the 503 — frequent — is
  retried instead of passing for an absence.
- **One deliberate difference from the script**: a `similar` link towards an
  artist **with no card** is kept instead of being dropped. That is
  precisely what grows the catalog along its links.
- **The search brings somebody new in**: `enter` on a result outside the
  catalog generates the card, commits it, and sets off from them — from home
  as from listening. `:generate <name>` does the same without going through
  a track. No more "nothing to branch from".
- **Arrival grows the catalog**: `graph_neighbors` was throwing away links
  whose card is missing (Brel had three). `engine::missing_neighbors`
  returns them, the column shows them in grey — "○ no card yet" — and they
  are taken with the digit after the branches.
- **The session now owns its catalog** (`Live { catalog: Catalog }` instead
  of `&'a Catalog`) and inserts the fresh card into it: a generation you
  would have to relaunch to see would not be one. `listen::run` loads the
  catalog itself; the caller no longer lends it.
- **A generated card is an edit** (0013): `edit::create_card` writes,
  refuses to overwrite, and commits with the `Forkstify: edit` trailer.

**Still open, and Joel will decide**: the **vectorizing** of a generated
card. It is born with no vector — it navigates through its links and its
tags, and the screen says so — and catching up still goes through
`tools/vectoriser.py`'s docker command. Both ways out (a `:vectors` command,
or `fastembed` in Rust) are measured in the note; neither has code to undo.

**Not proved in a real session**: the pipeline is (network test
`le_pipeline_compose_une_vraie_fiche`, ignored by default), the two triggers
are not.

## `:search` opens from home too (2026-09-09)

Joel: "when you do `:search` from home, the search window does not open";
"on home, there is still some old text saying `/` does a search, whereas `/`
now filters".

- **The modal only existed on the listening screen.** On home,
  `:search <text>` still did the old gesture — resolve a name in the catalog
  and start — and `:search` alone did nothing at all. It is now **the same
  modal on both screens**: the keyboard is given to it **before** the screen
  switch, and it draws over home's body, collection included; the playback
  footer and the prompt stay.
- **Enter starts a journey**, from home: on the artist, or on the track —
  the title first, then its artist's branches. That is home's rule, and a
  digit already does the same there. A Spotify title **with no card** has
  nothing to branch from: home says so and points at listening, where
  `:search` plays it anyway.
- **Home's text still spoke of the old `/`**: the "search" block announced
  `/` for "catalog and spotify". It now announces `:search`, and a second
  line says what `/` really does — filter the collection, escape clears. The
  disconnected screen too.
- **`:search bowie` opens the modal filled in, and typing carries the word
  on**: the key reader's text mode was emptying its line on the way, so the
  first key erased "bowie". The starting line is set along with the mode
  (`keys::set_text(true, "bowie")`).

## Batch 4: 100 cards, the reference reaches 314 (2026-09-08)

Joel: "are there cards left to create? do we import them onto aropixel?"
Taking stock: 100 slugs called in by links with no card (the batch that
batch 3 had been calling since 09-02), 22 called by at least two cards; 561
ranked with no card, all below score 5, left to the tail as planned. A
generated card is knowledge, not taste: it goes to the **reference**
`aropixel` (0016), and the fork receives it through `upstream`.

**The tooling scripts had been broken since the 09-06 rename**:
`generate-cards.py`, `vectoriser.py` and `voisins.py` still read `fiches/`
and `vecteurs/vecteurs.jsonl`. Fixed on the `lot-4` branch off
`upstream/main`. The generator now retries on a timeout — the first run had
died on the first artist with a MusicBrainz `TimeoutError`.

**Generated in a `python:3.12-slim` container** (standard library only,
MusicBrainz at one request per second): **100 cards written**, and the
catalog holds **314 cards**. Report: to review, uncertain MBID — blundetto,
dalle-beton, lej, ozuna, palatine; with no Deezer, hence no tops —
mahmoud-ahmed. Vectors recomputed in the `fastembed` container (the model
downloaded, ~220 MB, cached in `tools/cache/`, now ignored by git).

Pushed to `aropixel/main`, then the `kbyjoel` fork rebased onto it: Joel's
learned commits do not go out towards the reference.

## Escape gets through on the first press (2026-09-08)

Joel: "when I want to close with escape, I often have to press several
times." After an `ESC`, the key reader read **two more bytes** to recognize
an arrow (`ESC [ A`), blocking — but the escape key alone only sends one: it
took two more keystrokes for it to get through. Fixed: after an `ESC`, the
reader **polls the descriptor** (`poll`, twenty milliseconds) — a sequence
arrives in one block, a lone escape has no sequel. The reader now reads
input **unbuffered** (`libc::read`), because `std::io::stdin`'s buffer would
have hidden the rest of a sequence from the `poll`. Same thing in text mode
and in the `/` and `:` lines, where an arrow no longer falls back into the
grammar. `ESC O A` (application mode) is recognized too.

## No more status line: everything in a toast (2026-09-08)

Joel: "I don't want any notification below 'up next' any more, they must all
appear as toasts; 'up next' must always be followed by the shortcut hints."
The "last thing said" line disappears from the footer, in session as under
home; the keys follow "up next" directly. Everything said goes through a
toast, parentheses included (in grey, four seconds). The log stays in memory
for the blocks (`?`).
## `J` / `K` move a track in the list (2026-09-08)

Joel: "how do I select a track in the playlist and move it?" Three routes
proposed — `J`/`K` one notch right away, `tg` grab-and-drop with the arrows,
`tm<n>` to position n — and the first one chosen: one notch covers the real
use, moving up a track you want to hear sooner, with no mode and no
confirmation, and the opposite key undoes it. Only what is still to come
moves; the branch name travels with its track; the move shows in the
numbering and is not said out loud. `tg` will come if long moves turn out to
be frequent.

## The search modal, and `ti` (2026-09-08)

Joel: ":search runs with no argument, a modal opens, with a line separating
the text area from the results area; ti — track insert — inserts a track
where you are in the list, opening the same modal." Mockup
`Recherche.dc.html` (Claude Design): 1a `:search`, 1b `ti` anchored, 1c both
edges.

- **The modal is modal, and that is new**: while it is open, the prefix-free
  grammar no longer applies — otherwise typing "cros" would fire c, r, o, s.
  The key reader has a **text mode** (`keys::set_text`): everything is
  typing, except ↑↓, enter, tab and escape. Hence the `⟩` prompt, to say
  "here, you write".
- **A single rule separates the input from the results**, and carries the
  count: `── catalogue 3 · spotify 5 ──`. No boxed field.
- **The catalog before Spotify, always**, in two groups never mixed (blue
  written by a human, cyan guessed). The catalog answers on every character
  — artists by name, titles known to the cards and the learned layer, with
  the `♪ ♥` provenance and the play counts; Spotify answers **behind**
  (`Job::Searched`), the cyan group says "… querying" until then, and an
  answer to an older keystroke is thrown away: the list never jumps under
  the cursor.
- **Enter acts according to the door**: through `:search`, an artist
  branches there (a segment at theirs), a title plays now and the branches
  set off again from its artist if they have a card; through `ti`, the title
  **enters the queue at the anchor** — before the highlighted row if it is
  still to come, otherwise right after what is playing — marked "inserted
  (ti)" in grey beside it; a chosen artist inserts their best unplayed
  track. The toast says "→ inserted at 4: title — artist" or "→ … — via
  :search".
- **`ti` states its anchor at the top** ("the insertion lands at 4 — between
  X and Y"), as the mockup wanted: inserting blind into a queue you can no
  longer see is the easiest gesture to get wrong.
- **Tab** hides Spotify. Empty, the modal says what to type; with no result,
  it says that too.
- The old log-based search (numbered results, a digit chooses) and its
  `pending` state go away.

**Set aside from the mockup**: `e` (queue), `tb`, `A`/`N` inside the modal —
those are letters, they get typed; `ti`'s "cards from the journey" scope
(the whole catalog answers, with Spotify behind); the durations; the last
five searches. One rendering test. Not verified in a real session.

## `ag` — the artist in the browser (2026-09-08)

Joel: "add a command, ag?, to google the current artist in the default
browser". `ag` opens `https://www.google.com/search?q=…` through
`xdg-open`, detached (inputs and outputs closed, so nothing prints under the
TUI). It targets like `ad`: the highlighted row if there is one, otherwise
what is playing. The toast says "→ artist — in the browser".

## Four keyboard touch-ups (2026-09-08)

Joel: remove queue mode from the hints; "I no longer see the shortcut for
slotting a track in, is it me?"; a `c<n>` shortcut for the comfort; `/`
becomes filter, the search becomes `:search`.

- **`Q` goes away** — from the hints, the grammar and the table. Queue mode
  fell on 09-06, and the queue chains up in the listening screen.
- **Slotting in**: it is not him. What exists: `e<n>` / `en<n>` (encore,
  same artist, at the end of the branch or right away), `fn<n>` (a branch
  after this track), and `e` in the discography (queued, at the end).
  **Slotting a specific track into a specific place does not exist** — it
  was queue mode's `i`, never wired. To be designed along with `:search`: a
  result could be slotted in after the current track rather than playing
  right away.
- **`c` becomes a namespace**: `c<n>` sets the comfort in one go (0 to 5, on
  home too), `cc` opens the gauge with the arrows. `c` alone could no longer
  be complete without breaking the prefix-free grammar.
- **`/text` filters, `:search <text>` searches.** On home, `/` filters the
  collection (escape clears, ↑↓ and enter start); in the discography it
  already filtered; while listening, there is no list to filter and it says
  so. `:search` does what `/` used to: catalog + Spotify while listening,
  with a digit to choose; the catalog alone on home, and the artist found
  starts.

## No more `tt` in the modal, and toasts (2026-09-08)

Joel: "the tt and tT shortcuts are still there in the discography modal, I
want to remove them. The loading messages should be more visible — toasts at
the bottom of one of the two columns, with some color?"

- **`tt` / `tT` leave the modal** (the `parse_modal` grammar, the keys, the
  legend, `Explore::top` / `untop` and their tests). What is left is `A`,
  which promotes an album's most played titles in one go; a single title
  gets liked (`tl`), it is no longer promoted. The write test goes through
  `A`.
- **The toasts**: a panel framed in the message's color, bold text, at the
  bottom right of the body, above the branch column's keys — over the modal
  too. **Sticky while something is loading** ("⏳ in progress — loading —
  title — artist", "X's discography — loading", in cyan, the color of a
  network wait), otherwise **four seconds** for the last thing said (`✓`
  green, `⏹` red, `↻` yellow, `→` magenta — `tui::tone_of`, the same reading
  as the footer's line). The parentheses stay on the footer line, with no
  toast. The one-second tick clears it.

## "Previous" restarts first (2026-09-08)

Joel: "when I press the arrow for the previous track and a track is playing,
I want it to restart the track from the beginning; you press a second time
to go back to the track before." Like any player: past three seconds
(`RESTART_AFTER_MS`), ← and ⏮ put the needle back to zero
(`Sound::restart`, a librespot `seek(0)` — the progress follows its
`Seeked`); within the first three seconds, or by pressing twice, you go back
to the previous track as before.

## Home becomes a session screen (2026-09-08)

Joel: "the two screens, home and playback, are independent: when I leave the
playback screen, my session stops and is lost. I'd like to start a session,
go back to home, keep listening and the bar at the bottom, and come back to
my session screen without ever losing my session."

Before, `main.rs` looped: home returned a choice, the session was born
(sound, API, MPRIS), lived, died, and home came back. Now **the session is
the application**, and home is one of its two screens (`Screen::Home` /
`Screen::Session`):

- **`q` while listening gives home back**, and listening carries on
  underneath: the sound, the queue, the branches, the learned layer, all of
  it stays. **`r`** (or escape with no cursor) **brings the session screen
  back**. `q` on home quits for good, with 0017's commit and push.
- **The playback footer shows under home** — what is playing, its bar, what
  follows, the last thing said — on the four lines above the prompt
  (`tui::Bar`, the same footer as in session, `render_bar`). `p` holds the
  pause there; the media keys work everywhere.
- **Choosing a seed on home while a session is playing starts a new
  journey** that replaces the old one (`Live::start_journey`) — with nothing
  to reconnect, so with no waiting screen.
- `home::run` becomes `home::Home` (a state: what is typed, the sort, the
  cursor) with `draw` and `on_cmd` → `Outcome::{Stay, Start, Back, Quit}`;
  `listen.rs`'s single loop routes the keys by screen. The sound and the web
  API only connect once per launch.

One rendering test of home with the footer. Not verified in a real session.

## The screen first, Spotify behind (2026-09-08)

Joel: "when starting a listening session, or opening and closing the
discography modal, there is often a lot of latency. I'd like to handle that
better: through cache where possible, and by showing first then loading
afterwards, with an indication that something is loading."

**The cause**: every call to the Spotify API — resolving a title into a
`spotify:track:` address, an artist's discography — was **awaited in the
command loop**, which only redraws once the gesture is finished. The backoff
on a 429 (an account/IP quota, frequent right after a discography's burst)
sleeps for up to sixty seconds inside that same wait: that is the freeze on
closing the modal, when `prefetch_next` was resolving the next track. The
cache already existed (resolutions in `target/resolve-cache.json`,
discographies in `~/.cache/forkstify/`), it only helped the second time.

**What changes**: the web API is shared behind a lock
(`Arc<Mutex<WebApi>>`) and the calls go out as **background tasks**
(`spawn_local`), which hand their result back to the loop through a channel
(`Job::Resolved`, `Job::Harvested`), like 0017's push.

- **Playing a track**: if the cache knows its address, it plays right away;
  otherwise it **shows right away** with "· loading…" in the footer, and
  plays when the answer arrives. A track skipped during the wait does not
  enter the past; a not-found moves on to the next; a failure puts it back
  at the head of the queue, as before. Prefetching the next one no longer
  blocks anything.
- **The discography** opens instantly on what we have — the tops and the
  learned layer — with "… discography loading" and the word "loading…" in
  its title; the albums arrive behind and the screen rebuilds without losing
  the sort, the filter or the pending edits (`Explore::reload`). A harvest
  never fires twice.
- **`e<n>` and `:warm`** start the harvest behind and say so: "its tail is
  on the way — try e<n> again in a moment".

**Still awaited in the loop**: the `/text` search, whose result you wait for
by nature, and the connection at startup (librespot, the token), which the
waiting screen shows step by step. Not verified in a real session: it is for
you to say whether the freezes are gone.

## The catalog becomes a fork, the reference moves to aropixel (2026-09-08)

Joel: "to solve the problem of the catalog not being a fork because I am the
designer, I'd like to move forkstify and forkstify-catalog into my aropixel
GitHub. That way I'll publish as aropixel, which lets me fork with my
kbyjoel account."

Done through the GitHub API: both repositories are **transferred** to the
`aropixel` organization (they stay private), and
`aropixel/forkstify-catalog` is **forked** into `kbyjoel/forkstify-catalog`,
which takes the freed name. Locally, `~/Work/forkstify` points at
`aropixel/forkstify`; `~/Work/forkstify-catalog` points at the fork as
`origin` — that is what the startup pull pulls from and what the learned
layer joins — and at the reference as `upstream`, which `:mine` already
compares against first. Joel is at last a user like any other (0016): his
edits live on his fork, and go up to the reference through a PR.

The two Cat Power commits stayed on the reference; to be carried over to the
fork or left there, Joel's choice. The chorizo recovery plan now clones the
right repositories.

## The dated cooldown (2026-09-08)

Joel: "apply 0012's dated cooldown then". §2 said: every play is dated, a
recently played track is penalized, and the penalty decays over time. The
dates had been there since 0014 (`last` per top), but the pool did not read
them.

`Learned::freshness`: **a tenth of its weight on the day it played**,
recovered with a **one-week half-life** — 55 % at seven days, 78 % at
fifteen, 94 % at a month; full if it has never played here. The pool
multiplies by that factor, after the "less often". A liked track played
yesterday (6.8 × 0.13 ≈ 0.9) therefore weighs like a top never played, and
takes its place back over the week. Two constants (`COOLDOWN_FLOOR`,
`COOLDOWN_HALF_LIFE`), "to be tuned along the PoC" as 0012 intended.
## One gesture for taste (2026-09-08)

Joel, after a day of listening: "I had trouble knowing whether I should like
the track or make it a top: to me it was the same thing." Then: "I wouldn't
even put a tt shortcut. We leave the ability to change the tops on your
fork, but we leave only one simple gesture to say I want to see this track
more often. In exchange, you also need to be able to say this track does not
interest me, and the likes must fully outrank the tops, which become nothing
more than entry doors on a fresh fork."

Decision [0018](decisions/0018-one-gesture-for-taste.md), wired:

- **`tl` more often, `ts` less often**, and each undoes the other (liking
  resets the skips, skipping removes the like). `tb` remains the never
  again.
- **A liked track outranks the tops** in the pool: ×10 at the cocoon, ×2
  wide open, the dial in between (`liked_weight`). A liked top takes that
  weight and carries `♥`. Before, a liked track weighed 0.8 and a liked top
  stayed an ordinary top — which is what made `tl` inaudible.
- **No more `tt` / `tT` while listening**: the session refuses them and
  points at the discography; the grammar still parses them, because that is
  where, in `ad`, they serve (`edit::set_tops`) — a first version had
  removed them from the parser and broke the modal, fixed right after.
  `add_top` / `remove_top`, which only served `tt` / `tT`, are removed.

Three tests (pool, learned layer, grammar). The subject of the reference
repository against the personal fork (a GitHub organization for upstream,
your clone becoming your fork) is still for you to do by hand; the
application needs nothing for that, except later an `:upstream`.

## Building it yourself, and counting usage (2026-09-08)

Two wrappers in `bin/` — the machine's convention, and mise puts them on the
`PATH` as soon as you enter the folder: **`build`** (cargo build --release
in the `forkstify-build` container, built on first call, the cargo registry
in the `forkstify-cargo` volume) and **`test`**. The three commits brought
back from the other machine (exploring an artist, "ad") compile with no
warning, 41 tests green.

The commands that count the commits forkstify produced across public forks
(the `Forkstify:` trailer) are noted in
[`first-run.md`](design/first-run.md), section "Measuring usage across the
forks".

## The learned layer syncs itself (2026-09-07)

Joel, switching machines: "learned filled up, but with no commit at all; I
no longer have my records. Shall we set up automatic commits and an
automatic pull on open? A better solution?" Then: "I approve, but I want the
message in English. How do we identify the number of commits in the
different users' public repositories?"

Decision [0017](decisions/0017-syncing-the-learned.md), wired the same day
(`src/sync.rs`, `learned::merge_artist`, the `merge-learned` subcommand):

- **Pull on start** (home and `ecouter`), after committing what was learned
  here; home's header says `⇅ up to date` / `⇅ learned committed, catalog
  updated` / `⇅ offline`. **A commit every ten minutes** if `learned/`
  moved, a push in the background, the result in the footer. **Commit and
  push on exit**, shown for a second. **`:sync`** on demand. Short network
  timeouts: offline, nothing hangs.
- **Merging by counter**: the git driver `merge=learned` calls
  `forkstify merge-learned`, which adds up what each side counted since the
  ancestor (decayed to the day), keeps a ban or a like set on either side,
  follows the weight that moved, and lets new tops in. Three unit tests,
  **and a real git scenario**: two clones, two concurrent listens to the
  same artist, `pull --rebase` with no conflict, `plays` gone from 3 to 6.01
  (5 + 4 − 3 decayed by a day).
- **The tops are written sorted** (`BTreeMap`): hash ordering made every
  write a spurious diff.
- **English messages, trailer `Forkstify: <kind> <version>`** on the learned
  layer's, the edits' and the imports' commits. To count usage:
  `gh api search/commits -f q='"Forkstify:"' --jq .total_count` (public
  repositories, default branch) and the reference repository's
  `forks_count`.

**Left for Joel to do by hand**: launch forkstify on the other machine — it
will commit its learned data, rebase onto what this machine pushed, and the
driver will merge. This machine pushed its own along with this commit.

## The discography opens as a modal (2026-09-07)

Joel, after a Cat Power seed: "I like almost nothing but tracks from the
album *What Would the Community Think*; I would have liked a command to get
a visual list of the tracks sorted by album, and to be able to `tt` the ones
I like and `tT` the tops I want to remove." Then, on the mockup: "let's go
with `ad` and a modal", form **1a** of `Discographie.dc.html`.

Designed in
[`design/artist-exploration.md`](design/artist-exploration.md), wired the
same day:

- **`ad` (or `:discography`) lays a modal over the listening screen** — it
  does not replace it, the sound does not stop, and the header and footer
  stay. It targets the artist of the **highlighted** row, of the current
  track failing that.
- **The albums are folded**: one hundred and eighty-seven titles become
  twelve rows, the one under the cursor opens by itself, with its share of
  the plays as a gauge. The header answers the question you came with — "2
  albums carry 79 % of the 118 plays — 6 albums never opened".
- **The modal has its own table** (`keys::parse_modal`, the product's
  first): `j`/`k` go down, `h`/`l` fold and unfold, `tt`/`tT` fix the tops,
  `A` promotes the album's four most played titles, `tl`/`tb` measure, `e`
  queues, `s` changes the order, `v` the view (all, ♪, ♥, ⊘), `/` filters,
  `u` undoes, ⏎ writes, escape closes.
- **One batch, one commit** (`edit::set_tops`): the edits accumulate at the
  bottom with the subject of the commit to come, and go out as one write.
  The first escape warns if any are left. That does not contradict 0017,
  which covers the learned layer: measurements and edits have never had the
  same rule.
- **The tops the discography does not return** fall at the end of the list
  ("tops outside the discography") and stay removable: that is where a
  generated card gets reviewed.
- **The tail cache** gains the date, the position, the length and the type
  (album/single); an older harvest is silently redone — the cache is
  regenerable and outside the repository.

Ten more tests (deduplicating reissues, matching tops by normalized title,
opposite gestures cancelling out, a cursor surviving a fold, and a full
rendering of the modal). **Not verified in a real session.**

## The footer never grows, the gesture shows in the list (2026-09-07)

Joel, after an `e3`: "it only added one track; I'd like to remove the
notification of the action: the footer never grows, and the gesture is
verifiable — you see what was added through a special icon in front of the
track, ↻ in place of →. An action with no visible effect in the list (a ban,
a card edit, a playback error) must still show; that notification needs a
bit more formatting."

- **What shows is no longer said**: taking a branch (it appears with its
  reason), an encore (its tracks carry **`↻`** in yellow in place of `→` —
  `Stop::encore`), removing from the queue, pause and resume (the footer's
  glyph). Nine `say!` fall away.
- **What does not show is shown better**: the "last thing said" line is
  formatted by nature, by the glyph that opens it, like the design system's
  Notice component — `✓` green, `⏹` `⊘` red, `↻` `⚑` yellow, `→` magenta, a
  parenthesis in grey, "not wired yet" in dimmed italics; the detail after
  the "—" or in final parentheses is dimmed. Tested.
- **The encore that only adds one track.** Two possible causes, both
  handled. Harvesting the tail was decided on the card's number of tops
  minus a global ceiling, not on **this artist's unplayed** tops — fixed.
  And when the tail was missing (no Spotify identifier, an unreachable API,
  a tail closed at the cocoon or exhausted), the encore served what it could
  **without saying so** — the footer's single line being immediately
  overwritten by "↻ encore…". Now `harvest` returns its result instead of
  speaking, and the encore only speaks **when** it does not serve the
  request: "(only 1 at X — their tail is exhausted)". `:warm` says
  `✓ X's discography — n titles cached` or `⏹ …`.

## The input hints (2026-09-07)

Joel: "I want to change how the shortcuts window works: you open it with
space and close it with escape; if I open it and press e, it shows e's
shortcuts window, and I must be able to go back; if I then press 3, it fires
the intended action — it is no longer a plain shortcuts window, but input
hints."

That is which-key for real. The leader was no longer **emptying** anything:
it erased the sequence in progress to show a menu, and everything had to be
typed again. Now:

- **space** opens the hints on the current level (everything, or the
  half-typed namespace) **and leaves the sequence in progress**; space at
  the entry level closes it again, **escape** closes it from anywhere.
- **Every key pressed in the hints goes through the grammar**: `e` takes the
  hints down to e's level (the session follows `Cmd::Pending`), `3`
  completes `e3` — the command goes out and the hints close.
- **⌫ goes one level up**: the key reader erases the sequence's last key and
  says so; outside the hints, it is simply erasing.

Each level's footer is a reminder: "one key = the action · ⌫ back · escape
close". The entry level's rows say "press f for its keys" instead of "space
for the detail".

On the code side, `Live::help_open` is the only state added; a block laid
over the screen fell on the next gesture, and the hints are the exception
until the sequence completes. Not verified in a real session.

## The playback screen after mockup 2b (2026-09-07)

Joel, with `Lecture.dc.html` enriched with two header and footer variants:
"rework the playback screen after mockup **2b**. In the end we drop the
vertical rule. As for the branch column, the presentation we have suits me,
do not change it. Just put the reasons in grey."

2b: "the seed as a block — and a full-width progress bar". The artist
journey disappears from the top (the played list already says it); in its
place, a header line and the seed's block; at the bottom, what is playing
and what follows, then the prompt. The screen now fits like this:

    forkstify ecouter the-cure     segment 2 · 6 tracks · 3 upcoming · comfort 3 ███░░ balanced

    ── seed ────────────────
    The Cure  [catalogue]  card written · 41 links · 12 tops        last played -3s
    1 fork point since — 2 artists crossed
          ♪ A Forest — The Cure  seed: the-cure          1 play · yesterday │ ── branches 2
     1 ▶  ♪ Cities in Dust — Siouxsie and the Banshees        never played │   1  The Creatures
     2 →  ♪ Israel — Siouxsie and the Banshees                never played │      shared members — …
                                                                           │      ♪ Right Now — The Creatures
     3    horizon  nothing drawn beyond — 1-3 to add a branch              │      █████ shared members
    ▶ Cities in Dust — Siouxsie and the Banshees  (2 / 3)                  ♪ top │ 2:34 / 3:47 -1:13
    ████████████████████████████████████████████████████████████████░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░
    up next  Israel — Siouxsie and the Banshees                  → fork point in 1 track
    (the last thing said)
    [1-3 branch · h/l · p · space = the keys · q] █

- **The header on one line**: the command on the left, the state on the
  right — segment, tracks, upcoming, and the comfort gauge, which leaves the
  prompt (it inverts there when `c` sets it).
- **The seed as a block**, under its rule: the name, `[catalogue]`, what its
  card says (written or generated, links, tops — `Card` now reads
  `generated`), its last play according to `learned/`, and the count of fork
  points taken and artists crossed.
- **The list with no rule**: the morning's half-rule falls, the tracks
  follow each other; the number goes grey, only the arrow keeps its color; a
  blank before the horizon.
- **The footer**: what is playing with its position in the list and its
  provenance spelled out (`♪ top`, `♥ liked`, `↳ door`, `· tail`… —
  `Source::word()`), then what follows and "fork point in n tracks". The
  last thing said keeps its line, and the prompt stays last with a block
  cursor.
- **The branch column does not change**, except the word under the gauge
  (`shared members`, `0.78`) which goes grey like the reason: only the
  gauge's cells still say the nature of the link.

**The progress bar, in the end** (Joel: "can we really not have a progress
bar?"). We can: librespot gives the position on every start, pause and seek
(`Playing`, `Paused`, `Seeked`, `PositionCorrection`) and the length on
every track change (`TrackChanged`). `Live::follow_needle` follows them —
for the current request only, since a skipped track still talks — and **a
tick every second** redraws while it plays, with the position extrapolated
from the last sample. The footer gains `♪ top │ 2:34 / 3:47 -1:13` and a
**full-width bar** in cyan, like waybar's media module. With no data yet
(before the first `Playing`), the bar is empty and the times absent.

**Not done, for want of data**: "1 door set aside by the comfort" — the
engine does not count what it sets aside.
## The playlist on the chain's grid (2026-09-07)

Joel, with the `File d'attente.dc.html` mockup: "can we present the playlist
a bit like mockup **3a**? It was an old mockup from the aborted queue
project, but I like the graphics and I want to get them back for the
playlist." Then, on a first attempt that made one link per branch: "I'd like
to take back the idea of numbering in front of the current and upcoming
tracks, and the separation with the vertical dash. If we can find some
interesting little stats or info to put on the side in grey like on the
mockup, that would be nice."

3a drew "the chain" on a four-column grid: the number and the arrow, the
name, the reason in grey, a piece of info on the right; a `│` rule between
the lines; the horizon at the end. Queue mode fell on 09-06, but the grid
suits what the axis has become. **Every track is one row there**:

          ♪ A Forest — The Cure  seed: the-cure              1 play · yesterday
     ╵
          ♪ Push — The Cure                                        never played
     ╵
     1 ▶  ♪ Cities in Dust — Siouxsie and the Banshees   links…    3 plays · -2s
     ╵
     2 →  ♪ Israel — Siouxsie and the Banshees                     never played
     ╵
     3 →  ♪ Right Now — The Creatures  shared members              never played
     ╵
     4    horizon  nothing drawn beyond — 1-3 to add a branch

- **What is playing is 1, and what comes counts from it** — `▶` (or `⏸`) in
  green on the current one, `→` in magenta on what follows. What has played
  is not numbered and is dimmed.
- ~~A rule between each track~~ — tried as `│` then as a half-dash `╵`,
  removed that same evening along with mockup 2b.
- **The branch's reason reads in grey beside the track that opens it** (in
  cyan when it comes from the vectors), and the seed beside the first one. A
  branch's head therefore now carries its reason along with its name
  (`engine::Head { label, reason }`); `tx` on a head passes them to the next
  track.
- **On the right, what listening knows of the track**: `3 plays · -2s`,
  `never played`, `skipped 2×`, `off-catalog` — read from `learned/`
  (`track_stats`, counters decayed to today), with the age written as in
  home's collection. Those are the only per-track stats the application
  holds: no length (the API does not return it), no set-aside branches (the
  engine does not count them).
- **The horizon** replaces "nothing more to follow". The header says
  "n tracks · k upcoming".
- **Nothing changes in the gestures**: the ↑↓ selection, enter and `tx` act
  on the same rows as before.

The columns tighten by themselves: the reason takes what is left between the
track and the note, and disappears below eight cells. At 100 columns (59 for
the axis), the note fits, the reason rarely; at 160, everything reads.
Verified by a rendering test at 160 columns; not yet run in a real session.

## The branches unfold in their column (2026-09-07)

Joel, with the `Lecture.dc.html` mockup (Claude Design) in hand: "put the
forks in a column on the right like on mockup **1a** instead. But I want
each branch's tracks to be shown so I can choose knowing what I'm getting."

The 09-06 panel had 1a's permanence but **1b's placement** — a framed block,
laid at the bottom of its column. It becomes the column itself: **the whole
height**, a `│` rule on the left to separate it from the axis (the only rule
it draws — the system forbids frames), `── branches 3` at the head, and the
keys at the foot (`1-3 take · fr propose again`, `fn1 without waiting for
the end`), which do not move.

**Each branch is unfolded** as the design system's `Branch` component writes
it: the number and the name, the reason folded to five cells, then **its
tracks** — they are already drawn at the moment of the proposal, and there
was no reason to hide them — with their provenance (`♪` `♥` `↳` `·`), the
title in front, the artist behind in blue. Below, the mockup's **proximity
gauge**: `█████ shared members` for a graph link (blue, catalog),
`████░ 0.78` for the adventurous branch (cyan, vectors) — the weight the
engine already carries, on the 1–5 scale. "Stay in the journey's universe"
is said once only, by the reason; the gauge stays silent.

A **60/40 split, the same as home** (Joel, 2026-09-07) — the `LEFT_SHARE`
constant serves both screens, and below 60 columns the right disappears on
both. The mockup gave the right 38 fixed columns; proportionally, a
100-column terminal gives it 40, a 160-column one gives it 64 and long
tracks no longer get cut. A list gets cut, a reason gets folded — the fold
is done by hand, ratatui does not touch it.

**Set aside, for want of data**: the mockup's "↳ 1 door set aside by the
comfort" line. The engine does not count what it sets aside; inventing it
would be lying.

**Verified by three rendering tests** (`TestBackend`, 100×30 and 70×30) —
the column, its tracks, its gauges, its keys at the foot; and a narrow
terminal that keeps the axis. Not yet run in a real session.

## The catalog speaks English, and imports (2026-09-06)

**Renaming.** `AGENTS.md` requires English for "everything that is a public
interface of the repository — paths, subfolders", and
[0010](decisions/0010-revised-format-links-without-doors.md) says the same
of the format. Yet the paths had stayed in French; only `learned/` (0014)
and the cards' fields followed the rule. Fixed: `fiches/` → **`cards/`**
(the code already calls that a `Card`), `outillage/` → **`tools/`**,
`vecteurs/` → **`vectors/`**, `catalogue.toml` → **`catalog.toml`**.

The **decisions stay untouched**: they mention the old names and are
immutable. A note at the head of [`keybindings.md`](keybindings.md) says to
read the new ones there, as 0014 did for `usage/` → `learned/`.

**`forkstify import <url>`.** Taking the cards of another catalog: it adds
the remote, fetches, takes **the cards we do not have** — never the ones we
do, their corrections to our artists belonging in a PR where they get
discussed — commits the lot in one go, then regenerates the vectors.

It is a **subcommand, not a listening gesture**: vectorizing needs a
container and several minutes. If docker is missing, the exact command is
shown instead of failing silently — with no up-to-date vectors, the cards
taken in would only exist for the graph.

## The first install, an open question (2026-09-06)

Joel: "what happens when a new user installs forkstify for the first time?"
and above all "how do we reconcile a common base catalog with the user's
changes?".

The second is **already settled**, but scattered across 0002, 0004, 0008 and
0014: we do not reconcile, we **stack in the same repository** and git does
the work — the base comes from upstream, mine is my commits on top, and the
learned layer lives in `learned/` and is never contributed back. Gathered in
[`first-run.md`](design/first-run.md).

What is missing is the **bootstrap**: nothing clones the catalog, nothing
scans the user's library, nothing generates a card on the fly. And a hard
point that was written nowhere: **the current base is not neutral, it is
Joel's universe** — 214 cards born of his ranking. A new user with distant
taste could barely start anything, since a seed with no card does not start.

## The whole collection, to the right of home (2026-09-06)

A request from Joel, after the column added to `Accueil.dc.html`: on the
left what forkstify **proposes**, on the right what it **holds**. "The
column proposes nothing: it lists."

The split is **proportional, 60/40** (Joel, 2026-09-06): the left carries
reasons and tracks, the right a list. One constant to change to go
half-and-half (`LEFT_SHARE`). Below 60 columns the list disappears — better
one readable column than two unreadable ones.

`gg` and `G` jump to the two ends, as in vim — in home's collection, and in
the axis while listening, since it is the same gesture on the same kind of
list. `g` alone is nothing: it waits for its second, and `keys.rs`'s
exhaustive test verifies the grammar stays prefix-free.

It brings the catalog **and** the ranking together — 780 names, 214 of them
with a card — each with a familiarity gauge, their name, and how long since
they last played (`today`, `yesterday`, `-3w`, `-7m`, `never`, in orange
past six months). `s` cycles the order: familiarity, a-z, last played.

**Two departures from the mockup, both deliberate.**

The mockup enters the column with `c` — but `c` has been the comfort setting
since the day before. Rather than moving either one, **there is no key to
enter**: the ↑↓ arrows move a cursor there, and `enter` starts the artist
under it. That is exactly the session's gesture (select then enter), and
with no cursor `enter` keeps its usual meaning — "choose for me". One less
key to learn.

The mockup says that "an artist with no card starts anyway: the first branch
comes from the vectors". **That is not true here**: the engine starts from
the card (links, tags, vector), and an artist in the ranking alone has none.
The column lists them — it is indeed the whole collection — but choosing
them answers that the catalog grows with use, rather than failing without
saying so.

## The edits finally write into the cards (2026-09-06)

`src/edit.rs` closes the last third of
[0013](decisions/0013-keyboard-tuning-measure-or-edit.md): four of the five
edits change a card **and produce a readable commit** (`tt`, `tT`, `td`,
`aL`). The commit message and what shows on screen are **the same
sentence** — what the user reads is what git will keep.

**The cards are patched textually, never rewritten.** A round trip through
serde would lose everything the code does not model — `format`, `generated`,
`mbid`, `spotify`, `begin`, `origin`, `description`, the order of the keys,
the quotes chosen by hand. A card is a **public interface**
([0002](decisions/0002-shared-forkable-catalog.md)) that a human reads and
fixes: we insert a line into it, we do not regenerate the whole. Six tests
cover what would silently corrupt, including two that verify that after
every insertion **the card still reads back as a card** — a quoted title
included.

Choices made for want of an input method: `td` takes as its direction the
tags of the **next artist** in the queue (0011: a door points at tags, where
you are going), and `aL` links to the artist **you came from**. Both read
back and get fixed in the card.

**`ae` remains the fifth**, for an architectural reason: opening `$EDITOR`
means giving the input back to the terminal, and the key reader holds
`stdin` permanently and would steal its keystrokes. It shows the card's path
while awaiting a prompted input rather than a blocked thread.

**A limit stated on screen**: the in-memory catalog does not move, so an
edit only counts for the engine at the next launch.

## Home brought closer to its mockup (2026-09-06)

Graphic touch-ups asked for by Joel, all taken from `Accueil.dc.html`:

- **The wordmark and the state on a single line** — `forkstify` on the left,
  `✓ librespot · ✓ api web` on the right. For want of cell justification,
  the gap is computed from the area's width.
- **The rules run to the end of the measure** (66 columns at most). They are
  what separates the blocks, since the system forbids cards.
- **The title in front, the artist behind**, everywhere: under an entry
  (`♪ Crystal Frontier — Calexico`), on a seed that is a track, and on the
  "resume" line — which still had them the other way round.
- **The colors are roles**: the number and the keys in magenta (branch), the
  artist in blue (the catalog, written by a human), the `♪` in green, the
  reasons in grey, the punctuation dimmed.
## The queue chains up: the journey becomes a playlist (2026-09-06)

Joel, after living with the TUI: "I'd like choosing a new branch to be added
to what was decided before. Right now it replaces it. That way you can build
a playlist quickly with a few branch choices."

It is a change of model, and a more accurate one: **choosing a branch
appends it to the queue** instead of replacing it, and the next branches are
proposed from the **end** of the queue, not from what is playing. It is the
"chain" of the queue mockups, obtained with no separate mode.

Consequences:

- **There is no "pending" branch any more.** Everything decided is in the
  queue — `pending_branch` goes away, and `next()` reduces to "move on,
  otherwise draw". `fn<n>` and `f!<n>` keep their meaning: insert after the
  current track, or with the rest dropped.
- **Every branch opens with its name in the queue**: the first of its tracks
  carries the label (`Stop::head`), the following ones a magenta rule. So
  you see several branches stacked, each one delimited.
- **The whole past stays on screen** — it is the playlist being made, not a
  history to forget. The axis scrolls to follow what is playing.
- **`tx` removes from the queue** the selected track. It stays proposable:
  it is not a ban, it is a "not this evening". If it was a branch's head,
  the next one takes over its name.
- **No more line wrapping on the axis**: a list gets cut, it does not wrap.
  That was the reported bug — the column having narrowed with the branch
  panel, long labels were wrapping.

**Still open**: saving the playlist. Everything needed is there — the past,
the queue, the branch names — but where to write it and in what format is
not settled (a Spotify playlist? a catalog file?).

## The chosen branch unfolds into "up next" (2026-09-06)

Joel: "when I choose a branch, the journey shows below the upcoming songs
but on one line with no detail". It did indeed fit on a `→ label`, whereas
its tracks are **already drawn** at the moment of choosing — there was no
reason to hide them.

They now line up after the queue, separated from it by a **magenta rule**
(`│`) that replaces the indentation: you see at a glance where the branch
starts and how far it goes. They are dimmed, because they have not played
yet, and the head line says **when** the branch will take over — at the end
of the branch, at the end of the track, or with the rest dropped.

**An accepted limit**: the selection (↑↓) stops at the end of the queue. The
branch's tracks show but cannot be chosen yet — they are not in the queue
until the branch has taken over, and pretending otherwise would make a
highlight that lies.

## The branches are always on screen (2026-09-06)

A request from Joel: "I'd like the panel of upcoming branches to be shown
all the time". That is variant **1a** of the mockups — the permanent panel —
with 1b's placement, at the bottom right.

One nuance was added to the request: **the panel now has its own reserved
place** instead of being laid over the axis. A panel floating permanently
would hide the bottom of the queue forever; a reserved column hides nothing.
The axis takes what is left on the left, the panel 54 columns on the right —
and below 48 columns wide, it disappears rather than crush the axis.

Consequences: `fp` (*peek*) loses its purpose and says so instead of doing
nothing; a dead end shows in the panel instead of leaving it empty.

## Nothing prints under the TUI any more (2026-09-06)

Joel, at the next test: "when I press 2, the bottom still moves", with texts
overlapping ("▶ ♪ Vilaine — Odezenne forkstify (media keys active…)").

The cause was broader than startup. **Three families of prints were writing
into the alternate screen behind ratatui's back**, and it only redraws what
it believes has changed — hence the leftovers:

1. a session's four startup messages (learned layer, connection, MPRIS);
2. `spotify.rs`'s two authorization messages;
3. and above all **the key reader itself**: the echo of half-typed
   sequences, the line edited after `/` or `:`, the erasures.

The reader no longer says anything on screen: it **reports its state** —
`Cmd::Pending` for a sequence in progress, `Cmd::Typing` for a line,
`Cmd::Unknown` for a sequence with no purpose — and it is the TUI that shows
it, on the prompt line. So the bottom of the screen only moves to show **the
command in progress**, which was the exact request.

Starting a session now has its waiting screen, with its steps ticked as they
go (`Tui::splash`), and `Tui::clear()` starts from an empty screen on every
view change.

## First usage feedback on the TUI (2026-09-06)

Five pieces of feedback from Joel after the first real hands-on, all
applied.

- **The comfort scale is flipped**: **5 = cocoon, 0 = exploration**.
  "Comfort is what you know well." The repository was the odd one out:
  [0012](decisions/0012-track-rotation.md) §4 already wrote "high comfort: a
  tight draw on the tops", which now reads literally. Only
  `zone-de-confort.md` said the opposite, and a design note yields to use.
  Default default: 3.
- **The gauge is set from the keyboard**: `c` opens the setting, ↑↓ move,
  enter confirms, escape gives back the previous value. Nothing is applied
  before confirmation.
- **The bottom of the screen no longer moves.** The log grew downwards and
  became messy; it now fits on **one fixed line** (the last thing said), and
  what is long — the leader menu, `?` — is **laid over the screen** as a
  block instead of going down.
- **Navigation becomes vertical and deferred.** The axis shows vertically,
  so ↑↓ move a **selection** highlighted in yellow there; **enter** plays
  what is selected, escape cancels. With no selection, enter keeps its usual
  meaning — draw a branch. ←→ and `h`/`l` stay the gesture of immediate
  transport, like ⏮ ⏭.

**And a bug found by reading the screen**: a single real play *replaced* the
ranking, so playing your favorite artist once made them drop from 100 % to
13 % familiarity. The ranking and listening are now combined by the maximum
— listening can only add.

## The TUI, first version (2026-09-06)

`ratatui` enters the project (decision [0006](decisions/0006-rust.md), which
already named it). `src/tui.rs` draws the session; **input stays `keys.rs`'s**
— raw termios, a prefix-free grammar — because it is proven and ratatui does
not need to own the input.

**Variant 1b of the mockups**: a full-width column for the playback axis,
and a panel that lays over it at a fork point then goes away (`Clear` +
`Block::bordered`). Moving to 1a — the permanent panel — will only change a
`Layout`; that was left open on purpose.

The screen fits in four areas: the header (the journey, the seed, the
segment, the comfort), **the axis** (what has played, what is playing
inverted, what follows), the **log** of what forkstify has just said, and
the prompt on the last line with the comfort gauge — the place
[`home-screen.md`](design/home-screen.md) gave it.

A consequence in the code: the session's **69 prints** became log lines
(`say!`), cleared on every command so that a block — the leader menu, `?` —
shows alone and in full. The log is a `RefCell`: saying something does not
require an exclusive borrow, which avoided making thirty methods mutable
that are not.

**The seam was closed the same day** (Joel saw it on the first launch: "when
I launch it, I get a plain terminal"). Home goes through the TUI too: **one
alternate screen for the whole application**, opened by `accueil()` and lent
to the session. Home decides *what* to say — a list of `Row` — and the TUI
*how*: the same separation as between the engine and the sound. The final
journey goes back up to home instead of printing onto a screen that
disappears.

**Not verified**: none of this has run in a real session. The TUI is
verified at compile time; home, though, does run.

## Usage feedback (2026-09-05)

The first long `ecouter` sessions produced **11 pieces of feedback** from
Joel, recorded and worked through in
[`docs/design/usage-feedback.md`](design/usage-feedback.md) — along with the
**real inventory of the shortcuts** (what works vs the projected table,
largely unimplemented) and **5 points to settle** before adding anything.
They are handled as they come.

## Next steps, in order

Read back on the evening of 2026-09-05, against the code. Steps 2 and 4 of
the previous list are largely done; what follows is what is left.

1. **Try `ecouter` for real.** Started on 2026-09-09: a long session from
   Joel, ten pieces of feedback handled the same day (the section above),
   and the first strengths in `docs/atouts.md`. Left to try: the
   measurements that write into the cards, the pool, `:warm`.
2. ~~**The five edits**~~ — `tt`/`tT` (tops), `td` (door), `aL` (link, and
   unlink since 2026-09-20), `ae` ($EDITOR, wired on 2026-09-20: the key
   reader parks itself). They all write and commit (`src/edit.rs`). That was
   the last third of
   [0013](decisions/0013-keyboard-tuning-measure-or-edit.md) and Joel's
   feedback no. 8.
3. ~~**The dated cooldown**~~ — done on 2026-09-08 (a tenth on the same day,
   a one-week half-life).
4. **`u` — undo the last gesture**
   ([0013](decisions/0013-keyboard-tuning-measure-or-edit.md)). Without it,
   a mistaken `tb` can only be taken back by hand in the TOML. It becomes
   necessary as soon as the edits arrive (reverting a commit).
5. **Queue mode** (`Q`, feedback no. 11). The biggest piece: `rounds` is a
   **flat list**, whereas "remove all of a branch's depth" assumes a tree
   you can manipulate.
6. ~~**Git synchronization**~~ — done on 2026-09-07 (0017).
7. ~~**Settle how a generated card is vectorized**~~ — settled on
   2026-09-09 ([0019](decisions/0019-the-application-vectorizes.md)): the
   application vectorizes itself, done the same day.
8. ~~**`fw` — leaving the universe**~~ (feedback no. 6) — settled and done
   on 2026-09-11: leave the cluster, with `fw <artist>` to aim at a
   universe.
13. ~~**The smooth setup**~~ (Joel, 2026-09-09) — done on 2026-09-20 after
    the `Installation.dc.html` mockup (the section above); the Python
    scripts step down after the first real `:library`.
14. **The Omarchy bar** (Joel, 2026-09-10): the `▂▄▆` animation in the bar,
    and on click a popover with title / artist / progress / next track. Two
    floors proposed in [omarchy-bar.md](design/omarchy-bar.md): forkstify
    first publishes real MPRIS metadata (portable), then a small Omarchy
    plugin shows them. **Done on 2026-09-10**
    ([0021](decisions/0021-the-repository-is-the-omarchy-plugin.md)): the
    repository is the plugin, the state lives under
    `~/.local/state/forkstify`, and the widget installs and launches the
    binary. Tried: the card's progress, frozen at 0:00, has been refreshing
    since 2026-09-11.
9. **The GNOME keyring** for the tokens, instead of the `target/` caches — a
   `cargo clean` today erases the authentication.
10. **The real TUI**: the screen does not redraw, everything scrolls.
   Key-by-key input is done, the display is still a terminal that scrolls.
11. ~~**Translate the `tools/` scripts into English**~~ — removed on
    2026-09-20: forkstify harvests, ranks, generates and vectorizes by
    itself.
15. **The three release workstreams** (Joel, 2026-09-19) — the workbook is
    in [design/before-release.md](design/before-release.md). ~~All three~~
    done on 2026-09-20. The same day, `tools/` removed from both catalog
    repositories and Joel's learned data removed from the reference (Joel,
    2026-09-20). Left to try for real: `:library`, `Cp`, `Cu` — the fork's
    first `Cu` will settle the `learned/` conflicts by itself (his are
    kept). The GitHub action and the `CONTRIBUTING.md` are in place the same
    day, and the application has been **public** since (README, LICENSE).
12. ~~**Explore an artist's discography**~~ — done on 2026-09-07 (`ad`,
    modal 1a). The target of `t`/`a`/`e` has been unified since 2026-09-09
    ([0020](decisions/0020-the-target-of-a-gesture.md)).

## Pending fixes (small)

- **Les Thugs**' MBID not found (a likely homonym) and an entry with an
  empty name in `learned/mbid.json`; 110 MBIDs resolved "by name" to review.
- **The edit commits speak French** ("Cat Power — tops : +2 −0", "Jacques
  Brel — fiche générée") whereas `AGENTS.md` wants English for the messages
  the application produces — `learned:` and `import:` are.
  `edit::Edit.summary` serves both as the sentence on screen and as the
  commit subject: separate them, or settle the rule.
- `resoudre-mbid.py` only reads the Spotify files — to be adapted to the
  Deezer harvests (`learned/amis/*-deezer.json`).
- **The MusicBrainz name is not always Spotify's** (La Ruda / La Ruda
  Salska) and resolving a track searches by name: an alias, checking the
  results' Spotify identifier, or the Spotify name at generation time — to
  be settled.

## Session rules

- **Commits and pushes as we go** on `forkstify` and `forkstify-catalog`
  (asked for by Joel on 2026-08-31). Chorizo: always ask before pushing.
- The scripts that read the GNOME keyring are run **by Joel** with the `!`
  prefix.

## A card born under the wrong Boo (2026-09-23)

Joel: the `boo` card is Boo! from South Africa, and he wanted the Czech
group, Spotify `75aF8TBGAxDZlcFPDEhIIK`. "How do we allow regenerating a
card that was generated wrong?"

Diagnosed, not coded. The generator identifies by **name alone** even when
the search or the collection had the Spotify id in hand, and "Boo!"
slugifies to `boo`. The right one is on MusicBrainz
(`a15ba7c3-e02e-440b-bc7e-cc60c328e34a`) with no Spotify or Deezer link,
Deezer does not have the band, and Spotify's top-tracks endpoint is marked
deprecated today: a regeneration by MBID would be thin, and needs the
Spotify id from Joel. The proposal — `:generate <name> <mbid> [spotify-id]`
regenerates an existing card, and the name search rejects a MusicBrainz
candidate whose Spotify link contradicts the id we hold — is in
`docs/design/on-the-fly-generation.md`.

**Joel took all three points the same evening, and they are wired.**
`generate::draft` takes the Spotify id: MusicBrainz is asked who it links
first, then the name search passes over a candidate whose link contradicts
it, accepting an unlinked one with a caveat. The search modal's hits carry
the artist's id, the collection reads it from the library by slug, the
setup's coverage step passes it too. `edit::regenerate_card` rewrites an
existing card and names who it was in the commit; the session takes that
path when `:generate` comes with an MBID over a card that exists, and says
"card regenerated (was Boo!)". A bare name over an existing card now spells
the form instead of stopping mute. Two ignored network tests pin Boo (passed
over) and The Cure (settled by link). What stays as it was: Deezer's tops
are still found by name, so a band Deezer lacks gets a namesake's tops
until edited.

**And the learned goes with the old artist** (Joel, the same evening: "drop
the learned in the same commit"). When the regeneration changes the MBID,
`Learned::forget` drops the slug's counters in memory and deletes its file,
and the edit's commit stages the removal with `git rm --cached
--ignore-unmatch`, which is silent when git never tracked the file. Under
the same MBID nothing is dropped. The toast and the commit body both say
it. Pinned by a test on whether the identity moved.

## The resolution holds to the card's Spotify id (2026-09-23)

Joel, the card redone: "Stones" plays the right song, "Listen" and "The
Answer" do not — "is it the cache to clean?"

Not the cache: it remembered what the resolution found, and it had found
**"Listen" by Snakes in the Boot and "Find the Answer Within" by The Boo
Radleys**. `resolve` searched `track:<title> artist:<name>` and took the
first studio hit without looking at whose it was; with a three-letter name
and generic titles, two out of three went to namesakes. The card's id was
never read at that point — the point left "to settle" since La Ruda on
2026-09-09.

`resolve` and `cached` now take the artist's Spotify id, read from the
stop's card. The hits are held to it when any carries it; otherwise the
name alone decides, so a stale id does not empty the answer. The id is in
the cache key: the addresses found by name alone are dead for an identified
card, nothing to clean by hand. The prefetch goes through the same door.
The choice is a pure function, `pick`, with three tests: the right artist
over the first hit, studio over live within that artist, and the fallback.

**Not enough for "The Answer"** (Joel, right after: "Listen" is right now,
"The Answer" still is not). Spotify's eight hits for `track:The Answer
artist:Boo` hold nothing by BOO at all, so the fallback on the name played
The Boo Radleys again. Holding the search to the id can only choose among
what the search returns.

**The artist's own discography is the authority now.** It is harvested by
the card's Spotify id, so a hit in it cannot be a namesake's. A top is
resolved from the tail first (`discography::find`: same title once the
version noise is off, the plain copy ahead of a live or a remaster, the
earliest release first — tested), then from the resolve cache. When an
identified card has no tail yet, `load_stop` **harvests it before
searching**: the track shows, the discography lands (two calls, cached for
good), and `Job::Harvested` resolves the waiting track from it — the title
search only if the tail does not name it. The prefetch fetches the tail
ahead by the same rule. A card without a Spotify id keeps the old path.
The cache needs no cleaning: the tail comes before it.

## `fw` proposes, it no longer applies (2026-09-28)

`fw` was the one gesture of the `f` namespace that decided for you: it drew
a head far from the journey, built the branch and appended it to the queue
in one go. Nothing to look at, nothing to refuse. Joel asked for the wander
to **propose** instead, and for `fr` to be the way back.

- **`engine::wander` returns a `Vec<Branch>`** and takes a `count`. With no
  target it draws up to `count` heads from the same far pool (the reservoir
  draw removes what it picks, so the heads differ); with a target there is
  one head, as before. Each head walks like any branch, and an empty walk is
  dropped. New test: three heads asked, three different heads back.
- **The session holds the wander**: `wandering: Option<Option<String>>` —
  `None` nothing, `Some(None)` a bare wander, `Some(Some(slug))` one aimed
  at an artist. `recompute` reads it: while it stands, the column is
  wander branches instead of `propose`'s, and **the gaps are hidden** — a
  wander leaves the universe, the links of the artist being left say
  nothing about where it goes. The "more often / less often" weighting of
  0014 rides on both kinds.
- **It holds track after track.** That is why the flag exists rather than a
  one-shot fill: `recompute` runs on every advance, and a column wiped by
  the next track would make `fw` unusable.
- **It is put down** by `fr` (which then says "branches from the playlist
  again"), by taking any branch — the choice is made, the next directions
  read the playlist — and by a fresh seed (`start_*`, the `fu` restore).
- **The column says which it is showing**: the header reads `wander`
  instead of `branches`, with a grey "far from the journey — fr comes
  back" under it. Same numbers, so `f<n>` and `enter` work unchanged.

Docs: the `fw`, `fr` and `:wander` rows of `docs/keybindings.md`, and
feedback no. 6 in `docs/design/usage-feedback.md`.

## `ac` lays the closeness scale out (2026-09-28)

The question `ac` asks after choosing a target said its two ends — "1
farthest, a distant echo … 5 closest, almost the same universe" — and left
2, 3 and 4 to guess. Joel asked for all five, with their meanings, in the
toast that waits for the answer.

- **The words are a table in the code**, `CLOSENESS`: a distant echo, an
  influence far back, a family or a scene, they go together, almost the
  same universe.
- **The kinds are the catalog's**, not the code's: each row shows the link
  kinds whose default proximity sits at that level, read from
  `catalog.proximities` — the grid of `catalog.toml` (0010), which a fork
  may change. So the reference catalog shows `(influence)` at 2,
  `(family, scene)` at 3, `(collab, similar)` at 4, `(member)` at 5, and a
  fork that moved `similar` to 3 is read as it is on disk. Level 1 has no
  kind and stands on its words.
- **`▸` marks the one on offer**, which `h`/`l` and the digits move; the
  toast is recomputed at each draw, so the marker follows.
- `LinkPending::question()` stays as it was, one line, for the **log**: a
  record does not need the scale. The toast calls the new `scale()`.
- **`wrap_words` now keeps a written line as a line**, indentation
  included, and folds only what is too long for the width. A table that
  reflows is no longer a table. The rows are held to 44 characters, the
  toast's inside width, by a test.

Two tests: the five rows with their kinds and the marker, and the wrap
keeping what it was given.

## The album keys are about listening (2026-09-28)

"`A` — the album" in the discography's footer, and `A` promoted the
album's four most played tracks into the card's tops. Joel: "je n'ai pas
bien compris ce que ça faisait". Nothing on screen said it was an edit,
and `A` sat next to `e` (queue a track) where a reader expects the album
to play.

- **`a` — the album at the end of the queue.** The sibling of `e`: same
  `Stop`s, same `↻` glyph, same source rule (top / liked / tail, now one
  `source_of` shared by the two), the modal staying open.
- **`A` — the album as the playlist.** `start_album`, which already
  existed for ⏎ on an album row: everything still to come is dropped, the
  album opens a fresh journey, the branches fork from the artist
  afterwards. The capital is the heavy one, as `f!` is to `f`.
- **Both work from anywhere inside the album** — its header row or one of
  its tracks. `album_here()` only answered on the header, which is right
  for ⏎ (a track row means something else there) and wrong for `a`/`A`:
  new `album_playlist()`, keyed on `cursor.album`, returns the playable
  tracks **in the record's own order** (`number`), banned ones out. `s`
  sorts what you read, it does not re-cut the album. ⏎ on an album row now
  goes through the same helper, so the two cannot disagree.
- **Promoting the album's tops moved to `T`**, which reads as tops beside
  the `t` of the track. `Cmd::AlbumTop` kept its name.
- **The footer says what the keys do**, in two lines instead of one: the
  playback keys first (`e` track to the queue, `a` album to the queue,
  `A` album as the playlist), the edits and the view below.

One test: the album comes out in its own order from a track row with the
plays sort on, and a banned track is left out.

## One folded search, everywhere (2026-09-29)

`fw rosalia` found nothing: the card is spelled **ROSALÍA**, and every
search in the application compared `to_lowercase()` strings, so the accent
made the two words different. The slug on disk is `rosalia.toml` — the
name Joel typed — and it was not looked at.

- **`generate::fold_text`**: accents down to ASCII (the `fold` the slugs
  already used), lower case, and nothing but letters and digits. Both
  sides of every comparison go through it, so they always agree.
- **`Catalog::search_names` searches the slug too** — the name of the TOML
  file — and puts an **exact** match first, then the shorter names. `boo`
  gives Boo! before The Boo Radleys; `fw` takes the first hit, so it has
  to be the obvious one.
- **The same fold in every search**: the collection's `/` (`home`), the
  discography's `/` (`explore::contains`), `:search`'s artists and titles,
  the drawn connections `ac` filters, and the seed on the command line.
  One rule, or `rosalia` would work in one place and not the next.
- Punctuation and spaces going means `catpower` finds Cat Power and
  `the-cure` finds The Cure, typed as the file is named.

**Not done: a modal for `fw`.** `ac` needs one because it picks a target
among many; `fw <artist>` names one on purpose, and since `fw` proposes
rather than applies (2026-09-28) the column shows what it found before
anything plays, `fr` putting it down. What the `:wander ` line still does
not do is **show the matching artists as you type** — the helper lists
commands, not cards. That is the useful half of a modal, and it is left
open.

One test each: the fold (accents, case, punctuation, the slug) and the
exact match coming first.

## The seed's glyph said "top" whatever it was (2026-09-29)

Joel started a journey on the home's track seed — "Danzón" by Control
Machete — and the line wore ♪, the top's glyph. The track is **liked**,
and it is not a top of the card at all.

`start_journey` composed the opening stop by hand with
`source: Source::Top`, hardcoded. The home's track seed is
`learned.liked_anywhere()` first, so the case it got wrong was the common
one — every track seed the home proposes is liked.

The rule already existed and is 0018's: **the like outranks the top**, a
top is the card's knowledge and a like is the listener's. `current_source`
applied it to a stop already in the list (that is what `remark` uses after
a `tl`), but five places composed a `Source` by hand and asked only "is it
a top?":

- `start_journey` — the seed chosen at the home, hardcoded to `Top`;
- `start_album` — `A` and ⏎ on an album row;
- the discography's `e` and `a` (`source_of`, now `mark_of`, which reads
  the modal's own `card_top` — it knows the exact string even when the
  discography spells the title otherwise);
- `stop_of` — a track row of `:search`;
- `attach_stops` and `play_fresh` — a track whose card has just been born.

New `engine::source_of(catalog, tail, learned, slug, title)`: the glyph a
track gets when it enters the list **from its title alone**. The like
first, then the card and the tail. `current_source` is now the same rule
for a stop already there, with the door's arrow kept. The three places
that distinguish `Outside` (a search brought it in) keep that, with the
like tried first.

The test on the glyph gained four lines: liked and not a top, liked *and*
a top, a plain top, an unknown title.

## A lost session opens itself again (2026-09-29)

"⏹ librespot — session lost, q then relaunch" was the honest state of
things: the walk held, the track stayed at the head of the queue, and the
evening ended there. The credentials on disk survive a lost session —
what goes is the connection, not the pairing with the phone — so there
was nothing to ask anyone again.

- **`sound::open()`**: a session on the cached credentials and a player on
  that session. `Sound::connect` wraps the pair; a reconnection builds a
  whole fresh `Sound` and puts it in the old one's place. The player
  belongs to its session, the two go together.
- **`watch_sound()`, on the one-second tick.** It **does not wait**:
  opening a session takes seconds and a dead access point takes the whole
  timeout, so the work goes to a job (`Job::Reconnected`) like a resolve
  or a harvest, and the keyboard keeps answering. The rhythm is
  `next_attempt`, a pure function: at once on the first loss, **one
  attempt at a time** (a zero wait marks one as out), the wait doubling
  from 5 s to a minute, each attempt capped at 20 s — without that cap a
  connection that never answers would leave the retry marked "out" for
  good.
- **`reconnected()` is answered by the loop, not `on_job`**: it hands back
  the new player's **event channel**, and only the loop can swap it. The
  one it holds belongs to the player being dropped, and the next `recv`
  would read its closing as the end of the session and quit.
- **The walk picks up by itself.** The track that could not load is at the
  head of the queue already (`Advance::Blocked` puts it back); one that
  was *shown* as playing when the session went is put back there too — the
  fresh player holds nothing, and skipping it would lose a track for a
  fault that is not its own. Then `advance()`.
- **Paused stays paused**: that is still what the listener asked for, and
  the toast says `p` starts again. `toggle_pause` now returns whether the
  queue has to be started rather than resumed — a fresh player has nothing
  to resume, so `p` and the media key used to do nothing after a
  reconnection.
- Only `alive()` triggers it. A run of tracks ending in silence
  (`dry_tracks`) is a different ailment, more often a region lock, and
  reopening the session on it would cut the sound for nothing.
- The header reads `⟳ librespot — session lost, opening it again`, and
  `blocked()` no longer orders a relaunch when the session is the cause.

One test: the backoff's rhythm, which is where the state machine could
lie. The reconnection itself needs a session to be worth testing.

## Issue-first: the repository stops taking patches (2026-09-29)

Joel's call, after Fabien Potencier's move on Symfony: **contributions
arrive as issues, not as pull requests**. A maintainer triages them, the
change is implemented — by an agent, most of the time — and reviewed by a
human before it lands. Contributors are encouraged to prepare their issue
with their own agent: precision is the whole contribution.

- **`CONTRIBUTING.md`**: the model, why (an unsolicited patch costs more
  to read than it saves; what was scarce is the understanding, and that
  is still scarce), and what a usable issue holds — the smallest
  reproduction, the files you believe are involved, **what you verified
  yourself** as opposed to what an agent told you, what should happen
  instead, and the approach you would take. A patch is welcome *inside*
  an issue, as evidence of what is meant.
- **`.github/ISSUE_TEMPLATE/`**: two forms, `bug.yml` and `change.yml`,
  both asking for that; `config.yml` points at the catalog, at
  `CONTRIBUTING.md` and at `docs/decisions/`. The change form asks which
  decision a proposal goes against — a decision is superseded, never
  rewritten.
- **`.github/workflows/issue-first.yml`**: GitHub has no setting that
  turns pull requests off, so a workflow closes them. It fires on
  `pull_request_target` — the token can comment and close on a fork's
  pull request — and **never checks out the branch**: it only talks. The
  exemption is `author_association` in OWNER / MEMBER / COLLABORATOR,
  which is everyone with write access, so no username is hardcoded and
  nothing to update when a maintainer is added.
- **`.github/PULL_REQUEST_TEMPLATE.md`** says it before the button is
  pressed, and the README carries the short version.

**The catalog is the exception**, and says so everywhere: cards, links,
tags and tops live in `forkstify-catalog`, which takes pull requests — a
card is data you can read in full, and there the review *is* the pull
request (0025).

## Two faults in a row, one evening (2026-09-30)

### `Play` and `Pause` were wired to the toggle

`src/mediakeys.rs` connected MPRIS's `Play`, `Pause` **and** `PlayPause`
to the same `Control::PlayPause`, which flips. MPRIS means the first two
to say what they want and to be idempotent: `Play` on a player already
playing does nothing. So **anything on the desktop that said "play"
paused forkstify** — a bar reacting to the new metadata of a track
change, a `playerctl play`, a compositor mapping a media key to Play
rather than PlayPause. Joel's list stopped dead the moment it reached the
tracks he had added, on ⏸, the new track never having played a second.

`Control::Play` and `Control::Pause` now exist and go to `set_paused(bool)`,
which does nothing when it is already in that state. `play_pause()` is
the only toggle left.

### The end of a track was lost if it ended while paused

A paused player has no business moving on (2026-09-23), so the loop
dropped the end-of-track event while `paused`. It **dropped** it: pressing
`p` afterwards asked librespot to resume a track that was over, which
answers nothing and emits nothing, and the list was stuck for good with
no way out but `j`. The end is now kept in `over_while_paused` and acted
on when the listening starts again; a fresh track clears it.

### A branch taken with nothing on air replaced the queue

`f1` after starting on Drake ate the last Drake track (Joel). With no
current track, `take_branch` handed over to `start_branch` →
`start_segment`, which did `self.queue = stops.into()` for anything but
`fn<n>`: everything still to come was thrown away. The case is common —
between two tracks, and after any block, which leaves `current` at `None`
and the queue full.

`take_branch` now does the whole job itself, `when` deciding where the
branch lands as it does anywhere else, and only *starts* it when nothing
was on air. `start_branch` is gone; the auto draw goes through the same
door. A branch taken that way also gains the `head` it used to lose — its
name and reason in the list. `start_segment` is left to what opens a
journey (a seed, an album, the artist `fu` backs up to), and its two dead
parameters with it.

## "Your regulars" stops opening on the same pair (2026-09-30)

Joel: "ce sont toujours les 2 premiers qui sont proposés… j'ai toujours
Odezenne et Calexico". `entries()` did `.take(2)` on the familiarity
order, and the track door took the first of `liked_anywhere()`. Three
lines that never moved.

- **`draw_regulars`**: the two artists are drawn among the
  `tuning().regulars_pool` most familiar (12 by default), **weighted by
  familiarity** — the closest still come up most often, so "regulars" is
  still true, and twelve is wide enough that the pair changes. The track
  door is drawn among the liked ones the same way.
- **Drawn once, then held.** `Home` keeps it in a `OnceCell`: the home
  redraws at every tick while a session plays underneath, and `entries()`
  is called both to draw the page *and* to resolve the digit that picks
  from it. A page that reshuffled between the two would make `1` and `2`
  lie. A `OnceCell` rather than a field filled at construction, because
  the home is built before the catalog and `draw` only has `&self`.
- **`regulars_pool` is in `[tuning]`** (0023), documented in
  `docs/tuning.md`: the width of the surprise is exactly the thing Joel
  was unsure about, so it is a knob rather than a constant. `2` gives the
  old behaviour back.

One test: over two hundred draws the three played artists all come up,
never twice in the same pair, and one with no plays never does.

## Suggested connections: the agent proposes `ac` (2026-10-06)

Joel: "j'aurais aimé que cela puisse me proposer de connecter Arthur Satan
à The Beatles ou The Kinks sans que j'aie à y penser". Discussed, nothing
coded; the direction is in [`agent.md`](design/agent.md).

The catalog explains the complaint: Arthur Satàn is an **orphan** (four
off-target Deezer similars, one tag, no card leading to it), and the
Beatles sit in a **closed loop** (two links, the Kinks leading back). The
direction: the engine finds orphans and loops with no AI; the agent
proposes anchors among the listener's liked artists only, each with a
closeness and a one-sentence reason; the listener accepts in one key
(`x` refuses, remembered), and **chooses, proposal by proposal, where it
goes**: a typed link in the card (knowledge — it leaves with `Cp` and
sharpens the vectors; the orphan's card alone is enough, the engine walks
links both ways) or an `ac` in `learned/` (taste). It runs on demand from
Claude Code first — floor 1 of the agent. Five questions left in the note
(thin cards like the Beatles', where proposals and refusals live, the
thresholds, the trace once accepted, the destination keys).

## The graph draws from all its links (2026-10-06)

Found while answering how an `ac` reaches the branches: Joel's
`the-beatles → arthur-satan` at 3 never came up, and the Beatles kept
leading to the same handful. The Beatles have fifteen graph neighbors
(three members at 5, eleven similars at 4, the connection at 3);
`propose` kept the best **six** before drawing, and `walk` the best
**three** for each hop, sorted by proximity **then by name**. So the
pool was always Harrison, Lennon, McCartney, Dylan, Bowie, Young — the
alphabet chose — and anything at 3 was out. The same fault as the
regulars of 09-30: a `.take(n)` on a fixed order, against 0012.

- **Both draws now take every graph neighbor**, weighted as before:
  proximity² × comfort's lean × artist freshness for the heads,
  proximity² for a hop (it was linear over three). A 3 weighs 9 against
  16 for a 4: Arthur Satàn comes up seldom, but he comes up.
- The vector side keeps its cut (`6` heads, `3` hops): its scores are
  continuous, there are no ties for the alphabet to break.

One test, `every_link_of_a_hub_can_come_up`, on the Beatles' shape: over
three hundred rounds the connection and the end of the alphabet both
lead and both are hops. Against the old cuts it fails, printing the six
fixed names.

## `audience`: a decision drafted (2026-10-06)

Joel, on a session started from Expérience: the band leads to "the bands
of the same scene of the time" — Mano Negra, Zebda, Loïc Lantoine, Les
Ogres de Barback, all four Deezer `/artist/related` written as `similar`
at 4, on a card with no genre tag so that the vector leans the same way.
Arthur Satàn's four (Porridge Radio, King Hannah…) are the same fault.
1,218 `similar` on 354 cards, 16 with a note.

[0026](decisions/0026-audience-what-the-services-report.md) is drafted,
**status proposed**, waiting on Joel: a seventh type `audience` ("a
service reports them together") at 2, `similar` back to a judgment, the
reason "same listeners", `audience` left out of the vectors, the existing
cards retyped once and proposed through `Cp`, format still 1 since the
grid declares the type. Nothing coded.

Revised the same day on Joel's objection ("many `similar` links were
coherent on other cards"): **the selective rule** — a service's neighbour
stays `similar` when the two cards share a genre tag, otherwise it is
`audience`; the generator applies it at birth and again when a neighbour's
card is born. Measured: of the 963 unannotated `similar` with a card on
both sides, 616 stay, 347 go to `audience` (Expérience's and Arthur
Satàn's among them); the 239 without a card become `audience` until it is
born. The vectors stay out: they echo the links (Expérience → Les Ogres de
Barback at 0.87, above Nina Simone → Nat King Cole at 0.70).

**Accepted by Joel the same day, and coded.** `catalog::neighbour_kind`
is the rule; the generator types Deezer's neighbours with it (`Known`
now carries the tags), and `edit::confirm_audience` re-applies it at a
card's birth — from the listening and from the setup's batch — patching
the waiting `audience` lines into `similar` in the birth commit. The
built-in grid and the validator know `audience` (2), the engine says
"same listeners", `Cp`'s summary counts it, `embed` gives it no phrase.

The catalog retyped once (Joel's fork, `32257c2`, pushed; `Cp` is his
to send): kept 616 by a shared genre, 16 with a note, 3 last touched by
"edited by hand" (`git blame`); 344 with no genre in common and 239
pointing at no card became `audience`. Vectors regenerated. Expérience
moves away from Zebda (0.74 → 0.52) but only a little from Les Ogres de
Barback (0.87 → 0.78): its vector is now thin — `fr`, `90s`, Toulouse,
Michel Cloup —, close to anything French and Toulousain. As 0026 says,
the rule demotes; a genre tag on the card, or the agent's review, is
what will place it.

## `:suggest`: the mockup, and the direction it settles (2026-10-07)

Joel brought a Claude Design board, `Propositions.dc.html`, from a brief
that only described the feature, and left the corrections to the agent.
Recorded in [`agent.md`](design/agent.md): `:suggest` is the screen;
`:suggest run` calls `claude -p` in the background with **no tool at
all**, a JSON schema for the answer, and keeps only proposals naming
artists it sent — floor 2 straight away, simpler than floor 1 for this.
Corrected from the board: the agent proposes the type too, among
`scene`, `influence`, `similar` only (the board defaulted to `family` — a
fact a model must never write); a card link is one line in `cards/`; a
connection keeps 0014's shape, so no trace; refusals in the orphan's
`learned/` file, pending proposals in local state; orphans only (zero
incoming links), ten per run; the loops leave the screen. Three questions
left (thin cards, where the waiting list shows, the prompt). Nothing
coded.

## The `:suggest` prompt, tried (2026-10-07)

The prompt and its JSON schema written and run through `claude -p
--safe-mode --tools ""` on ten of Joel's orphans — text and results in
[`agent.md`](design/agent.md). About 28 s and US$0.15 a run on Opus 5.5;
every anchor in the list sent; 21 proposals, most of them right
(Calexico → Tindersticks, Cheveu → Arthur Satàn, Fishbach → Étienne
Daho). Two things learned: an orphan is better defined as "no link,
`audience` aside, to an artist you like" (52 of them; "no link at all"
gave 16 and missed Calexico), and the candidates must exclude the
orphans, or two orphans get tied into an island. Still nothing in the
binary.

## `:suggest <artist>`, tried (2026-10-07)

Joel found the orphans' run gave few proposals, by the choice of artists,
and asked for a suggest on one artist, on demand. Recorded in
[`agent.md`](design/agent.md): `:suggest <artist>`, and `aS` proposed as
its key on 0020's target; the prompt takes one TARGET, up to five
anchors, among the liked artists not yet tied to it. Tried on Expérience
(Astéréotypie, Miossec, Dominique A, Noir Désir, La Dispute) and the
Beatles (Elliott Smith, Tame Impala, Blur, Eric Clapton), 10–14 s and
about US$0.11 each. Still nothing in the binary.

## `:suggest`: its cost and its cache (2026-10-07)

The calls are in Joel's subscription (Claude Code logged in through
claude.ai; `total_cost_usd` is an estimate at API prices). The waiting
list doubles as the cache: `aS` shows what is waiting without a call;
the agent is called again only when nothing is left, when a fingerprint
of the prompt changed, or on an explicit `again` / `r`; what was declined
or accepted leaves the candidates of the next call. In
[`agent.md`](design/agent.md).

## `aS` and `:suggest <artist>`, wired (2026-10-07)

`src/suggest.rs` holds the logic: the prompt (the targeted one tried the
same day), the call — `claude -p --safe-mode --tools "" --output-format
json --json-schema … --no-session-persistence`, the prompt on stdin —,
the filter (the target's own, an anchor sent, `similar`/`scene`/
`influence`, 1–5, once each), the waiting list that is also the cache
(`suggestions.json` in local state; fresh = something waits and the
fingerprint of the target's line and the liked artists is the same), and
the screen's steps. `listen.rs` wires `aS` (both screens, 0020's
target), `:suggest`, `:suggest <artist> [again]`, a job in the
background, and the screen in the overlay block with a key table of its
own (`keys::parse_choice`: `j`/`k`, `h`/`l`, digits, ⏎, `x`, and the
letters `c`, `a`, `y`, `r`). A card link is one line in `cards/`
(`edit::add_link`), its commit body "Suggested by the agent (Claude
Code), <date>."; a connection goes through `set_connection`, as `ac`;
a refusal into `learned/` (`declined`, merged as a union, earliest day
kept). The prompt built by the code on the real catalog matched the
hand-tried one, and its answer read back (9 s for Expérience). Seven new
tests; 125 green. Not tried by Joel in the TUI yet; `:suggest run` not
wired.

## `:suggest` alone: the general run (2026-10-07)

Joel, finding `:suggest` answered "nothing waiting": "I want to be able to
launch a general `:suggest`, with no argument or with `all`". Both now ask
about the orphans (`suggest::ask_orphans`): the most familiar first, ten
per call, any orphan already answered from the same fingerprint skipped
(`Store::answered`, an empty answer included), one call, then the whole
list; with no orphan left, the list alone. `:suggest waiting` is the list
without a call. `Ask` now carries several targets, each with its
fingerprint and its exclusions (tied, declined), and `keep` checks each
proposal against its own. On the real catalog: 10 orphans, 21 proposals
in 25 s. 126 tests green.

## The first card link from `:suggest` brought the player down (2026-10-07)

Joel accepted Bad Bunny → Rosalía as a card link from the home, with no
session playing. The link was written and committed (`f64ea6c` in the
fork), then `recompute` ran — as `ac`'s `set_connection` does — and
`engine::propose` took `context.last().unwrap()` on an empty context:
panic. The home only recomputes when a session is live; the new code did
not ask. Fixed where it belongs: `propose` with no context proposes
nothing (test `nothing_playing_proposes_nothing`). And the screen now
drops, on opening, a proposal already settled another way — Bad Bunny's
was still waiting, the crash having come before the list was updated.

## `:suggest` shows the cache first; a crash log (2026-10-07)

Joel: "when I do `:suggest` again it uses Claude Code again — was it not
meant to use the cache?". It did not ask twice about the same orphans,
but each `:suggest` went ten orphans further (20 in the list after two).
Now `:suggest` / `:suggest all` show what waits with no call and ask only
when nothing waits; `:suggest more` asks about the next ten anyway;
`:suggest waiting` went.

A second crash, accepting Calexico → Mazzy Star as a connection at
12:56: written to `learned/`, the list not updated — the same
`recompute` on an empty context, and most likely a session launched
before the fix was built (12:53). Not provable: the panic message dies
with the screen. So `main` now installs a panic hook that appends the
message, the place and a backtrace to `$XDG_STATE_HOME/forkstify/
crash.log` before the default one runs.

## The crash, read this time (2026-10-07)

Joel relaunched everything and crashed again on a connection from
`:suggest`. `crash.log` gave it at once: `state_of` (`main.rs`) unwrapped
the last round with an artist, and there is none at the home before
anything plays — `recompute` → `state` → `state_of`, *before*
`engine::propose`, so the earlier fix sat one step too late. Now
`recompute` does nothing with no session (the home's own rule), and
`state_of` returns an empty state instead of panicking (test
`no_round_yet_is_an_empty_state`). `ac` at the home had the same fault,
unseen until now.

## A suggestion that confirms an `audience` link promotes it (2026-10-07)

Spook and the Guay → Massilia Sound System, accepted as a card link,
answered "the card already links to massilia-sound-system": the card had
it as `audience`, and `audience` is deliberately left among the
candidates — it is a service's word nothing confirmed. The agent
confirming it is the promotion 0026 foresaw. `edit::add_link` now
replaces an `audience` line to the same artist instead of refusing (any
other link there is still refused), the session replaces it in memory,
the commit body adds "It replaces the audience link (0026)", and the
screen says it beforehand: "audience today" in the list, the `-` line
above the `+` one in the diff.

## The toast stays while the agent thinks (2026-10-07)

Joel: "leave the toast up while Claude's suggest request runs". The
"asking Claude Code…" line was a plain four-second toast; the call takes
ten seconds to a minute. `suggesting` now keeps what each call is about
and since when, `toast()` shows the oldest as a sticky loading toast
counting its seconds ("… asking Claude Code about Expérience — 12 s, the
music goes on"), and `toast_active` keeps the screen repainting while a
call runs, music or not.

## 0.2.0 released (2026-10-07)

`bin/release 0.2.0`: version in `Cargo.toml`, `manifest.json` and
`Cargo.lock`, the tidied `Unreleased` promoted, tag `v0.2.0` pushed; the
workflow published `forkstify-0.2.0-x86_64-linux.tar.gz` and `SHA256SUMS`
in 4 min 41 s (https://github.com/aropixel/forkstify/releases/tag/v0.2.0).
Joel's `Cp` carrying the `audience` retyping was merged into the
reference beforehand.

The Arch package is at `0.2.0-1` in `packaging/aur/forkstify-bin`, its
digest checked and the package built once — `makepkg -si` from a clone
gets 0.2.0. **Not on the AUR**: the push failed on SSH (the host key of
`aur.archlinux.org` unknown, no terminal to confirm it), and the package
does not exist there (the RPC knows no `forkstify-bin`): it needs Joel's
AUR account with his SSH key, registration having been closed on 09-21.
`bin/release-aur` no longer bumps `pkgrel` when it is run again on an
archive it already prepared — publishing after a dry run would have made
it `0.2.0-2`.

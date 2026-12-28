# forkstify

A music player for Linux, wired to Spotify, that works **by branches**: you
start from a track, the application plays a few, then proposes several
directions; you pick one — or let it pick — and so on. The pitch, the
principles and the vocabulary are in [`docs/vision.md`](docs/vision.md).

**Provisional name.** A personal project of Joel Gomez Caballe, in the
**design phase**: nothing is coded yet. Its philosophy fits in one line —
**take back the algorithm** — and its rule in one sentence: any automatic
decision must be explainable in one sentence and changeable in one commit.

This file is the agent's contract on this repository. It is authoritative
here; `~/Work/chorizo/AGENTS.md` is authoritative on the machine.

## Where things are

| Path               | Contents                                                                |
|--------------------|-------------------------------------------------------------------------|
| `README.md`, `LICENSE` | The public front door and the MIT licence.                          |
| `AGENTS.md`        | This file — the agent's contract.                                        |
| `docs/vision.md`   | What the product is: pitch, principles, vocabulary.                      |
| `docs/decisions/`  | One decision per file, numbered and dated. **A decision is never changed**: to go back on one, you write a new one that supersedes it. |
| `docs/design/`     | Working notes by subject, living, rewritten as the exchanges go. Each one distinguishes **decided**, **direction** (proposed, uncontradicted) and **to settle**. |
| `docs/progress.md` | The current state: done, waiting, next steps. A session's entry point.   |
| `CHANGELOG.md`     | What each version brings, for whoever **uses** forkstify — never the working log above. `bin/release` promotes its `## Unreleased` section to the version being cut, so it cannot fall behind. |
| `docs/strengths.md` | Joel's impressions from use, dated: what works and what sets the project apart, so the list is there when the time comes. |
| `docs/keybindings.md` | The key table: wired, decided, proposed, and the collisions. The single reference. |
| `docs/tuning.md`   | The engine's settings (`[tuning]`): what each one does, its default value, the effect of raising or lowering it. |
| `docs/tour.md`, `docs/screenshots/` | The screens in pictures, one paragraph each, and the captures themselves. The README shows two of them. |
| `manifest.json`, `omarchy/` | The repository is also an Omarchy plugin ([0021](docs/decisions/0021-the-repository-is-the-omarchy-plugin.md)): the bar widget, and the script that builds and installs the binary. |
| `bin/dev-install`, `bin/release`, `bin/release-aur` | The maintainer's three: make this clone the forkstify that runs; cut a release (version, tag, push — the workflow does the rest); refresh the Arch package from a published archive and optionally push it to the AUR. |
| `core/`           | The core library (`forkstify-core`): catalog, engine, learned layer, sound, services — everything but an interface ([0032](docs/decisions/0032-the-core-is-a-library-behind-commands.md)). `src/` keeps the terminal interface. |
| `app/`            | The desktop app ([0035](docs/decisions/0035-the-desktop-app-svelte-on-the-frontier.md)): Tauri in `app/src`, the Svelte page in `app/ui`, the frontier's TypeScript types generated into `app/ui/src/lib/bindings`. `app/build` builds it in its own container (`app/Dockerfile`); the binary is `target/app/release/forkstify-app`. `app/dev` runs it with the page live — a save in `app/ui` shows at once, no rebuild (`app/dev build` once, and after a change in Rust). |
| `hub/`         | The hub ([0038](docs/decisions/0038-the-service-symfony-in-the-repository.md)): Symfony on JoliCode's docker-starter, driven by `castor` from `hub/` (Symfony 8.2, PHP 8.4, MariaDB 10.11), served locally on `hub.forkstify.local`. Its deployment lives elsewhere, privately. |
| `spikes/desktop/`  | The desktop spike: Tauri and librespot on Linux, macOS and Windows. Its own project. |
| `bin/build`, `bin/test` | Build and test in the `forkstify-build` container (mise puts `bin/` on the `PATH`: `build`, `test`). The binary lands in `target/release/forkstify` and runs on the host. The image has had `make` and `perl` since 2026-12-05 (git2 builds libgit2, OpenSSL and libssh2, 0046): `docker build -t forkstify-build .` if it is older. |

The rest comes with the decisions.

## What is decided

The detail is in `docs/decisions/`. In summary:

- **Target**: Linux, personal use first, but the catalog is meant to be
  shared by the Linux ecosystem.
- **Music source**: Spotify. No local files and no other service.
- **The catalog is the heart of the product**, and the branch engine brings
  it to life. We supply a base (cards + vectors), you make it your own, you
  improve it, and it **learns from use** — the base / mine / learned model
  in [`docs/design/catalog.md`](docs/design/catalog.md).
- **Comfort zone** = familiarity, from 0 to 5, set at launch; it chooses on
  its own when the user does not
  ([0001](docs/decisions/0001-comfort-is-familiarity.md)).
- **Catalog** = version-controlled text files, one per artist, shared and
  forkable ([0002](docs/decisions/0002-shared-forkable-catalog.md)).
- **Tracks**: tops by default
  ([0003](docs/decisions/0003-tracks-tops-and-doors.md)); doors withdrawn,
  typed links in English with a proximity, English fields, settings in
  `catalog.toml`
  ([0010](docs/decisions/0010-revised-format-links-without-doors.md)).
- **Two repositories**, the application and the catalog; importing =
  cloning, one active catalog, switch whenever you like
  ([0004](docs/decisions/0004-two-repositories-targetable-catalog.md)).
- **Cards carry their format's version**
  ([0005](docs/decisions/0005-version-in-the-cards.md)).
- **An artist's identity is their MBID**; Spotify is one implementation
  among others ([0009](docs/decisions/0009-mbid-identity.md)).
- **Concept and PoC before the interface**: no mockup for now.
- **Rust** ([0006](docs/decisions/0006-rust.md)).
- **Cards in TOML**, `format = 1` at the head
  ([0007](docs/decisions/0007-cards-in-toml.md)).
- **No separate overlay: the fork is the overlay.** The active catalog is a
  git clone, and you commit your changes into it
  ([0008](docs/decisions/0008-the-fork-is-the-overlay.md)).
- **Repetition must never be imposed**: a weighted draw, a cooldown, no
  replacement, comfort = depth
  ([0012](docs/decisions/0012-track-rotation.md)).
- **Keyboard tuning: every key is a measurement or an edit**, `u` undoes,
  everything is a `:` command
  ([0013](docs/decisions/0013-keyboard-tuning-measure-or-edit.md)).
- **A broad base *and* on-the-fly generation** — the reference catalog aims
  for breadth, and the application generates a card when you arrive at an
  artist that has none; a user has a **fork** of the repository, not a
  repository of differences
  ([0016](docs/decisions/0016-broad-base-and-on-the-fly-generation.md)).
- **The review is the pull request**: no `generated` flag in the cards; a
  card in the reference is accepted, a card in a fork is its owner's, and
  who wrote it is a question for git
  ([0025](docs/decisions/0025-the-review-is-the-pull-request.md)).
- **`audience`: what a service reports is not a similarity** — a seventh
  link type at 2; a Deezer neighbour stays `similar` only when the two
  cards share a genre tag, otherwise it is `audience`, at birth and once
  over the existing cards; `audience` stays out of the vectors
  ([0026](docs/decisions/0026-audience-what-the-services-report.md)).
- **Keyboard grammar: four namespaces** — `f` the branch, `e` encore, `t`
  the track, `a` the artist; the target is a prefix, the count follows the
  namespace, and the table is authoritative in `docs/keybindings.md`
  ([0015](docs/decisions/0015-keyboard-grammar-namespaces.md)).
- **One gesture for taste**: `tl` "more often", `ts` "less often"; liked
  tracks outrank the tops (×10 at the cocoon, ×2 wide open), the tops are
  only the entry doors of a fresh fork, no more `tt` while listening
  ([0018](docs/decisions/0018-one-gesture-for-taste.md)).
- **The discography is catalog material**: `discography/<slug>.toml`
  beside the cards, MusicBrainz data only (album, EP, single, their
  tracks); the match with Spotify is made and cached on each machine, since
  Spotify's terms forbid a shared database of its content; new releases are
  found through MusicBrainz and appended
  ([0027](docs/decisions/0027-the-discography-is-catalog-material.md));
  harvested by `forkstify discography` in batches of 25, trailers
  `discography` and `release`, no file when nothing is kept, the match by
  normalized title (the date only breaks ties, the original edition first,
  then the whole Spotify edition plays), kept 30 days
  ([0028](docs/decisions/0028-the-discography-file-and-its-match.md));
  soundtracks are kept, a file may gather several MBIDs (an artist's
  projects, proposed by the harvest), and `ad` harvests a card that has
  no file yet
  ([0029](docs/decisions/0029-soundtracks-and-several-artists-in-a-discography.md));
  a release the match misses takes its Spotify album pasted by hand,
  written in its `spotify` and committed — not only MusicBrainz's link
  any more —, and a harvest never takes a `spotify` away from the file
  ([0059](docs/decisions/0059-a-release-spotify-album-pasted-by-hand.md));
  the artist's Spotify compilations are matched too, beside its albums
  and singles, by title only
  ([0060](docs/decisions/0060-the-compilations-are-matched-too.md));
  a remix album or EP is kept, a remix single is not, and a card named
  to `forkstify discography --artist` is harvested again over its file
  ([0064](docs/decisions/0064-remix-records-are-kept.md)); an album
  found by its title plays a release only when it shares a track with it
  ([0065](docs/decisions/0065-an-album-found-by-title-shares-a-track.md)),
  and an EP or a single titled like an album of the artist does not play
  ([0066](docs/decisions/0066-one-title-one-record.md)); a record the
  filter leaves out — a compilation, a live — is added by hand from its
  MusicBrainz page, marked `by_hand`, never taken away by a harvest, the
  one gesture that asks MusicBrainz's API
  ([0101](docs/decisions/0101-a-record-added-by-hand.md)).
- **The Spotify library stays on the machine**: its harvest is a local
  cache in the state directory, never in the catalog — it is Spotify
  Content and a fork is public; the counters of `learned/artists/` stay in
  the fork ([0030](docs/decisions/0030-the-spotify-library-stays-on-the-machine.md)).
- **The catalog is CC0**: the reference catalog is dedicated to the public
  domain, like MusicBrainz's core data, and contributions with it; the
  application stays MIT ([0031](docs/decisions/0031-the-catalog-is-cc0.md)).
- **The core is a library behind commands and events**: embedded in each
  interface, its only public surface serializable commands, state and
  events; a daemon (`forkstify serve`) comes later as a transport in front
  of that frontier ([0032](docs/decisions/0032-the-core-is-a-library-behind-commands.md)).
- **The frontier's shape**: commands are intentions with an explicit
  target (0020's rule written once, in the core); the core answers with its
  whole state, events and replies; reasons and notices are structured codes
  each interface words; MPRIS is a client; migration by slices
  ([0033](docs/decisions/0033-the-shape-of-the-core-frontier.md)).
- **Profiles**: one clone per profile (its fork, or the local mode), one
  folder per profile in each XDG directory, the discographies, the model
  and the resolution cache shared; a choice screen when there are several,
  `--profile`, `:profile`; the Spotify device named after the profile
  ([0034](docs/decisions/0034-profiles.md)).
- **The desktop app**: Svelte 5 and TypeScript in Tauri, the frontier's
  types generated from the core's Rust, one thread owning the session and
  emitting `state`, `notice` and `answer`; in `app/`, a member of the
  workspace; listening (Mix 5) first
  ([0035](docs/decisions/0035-the-desktop-app-svelte-on-the-frontier.md)).
- **Two catalog stores, git or the hub**, chosen per profile: git —
  a clone, any remote or none, neither `git` installed nor GitHub
  required — or the hub's layers; TOML the common language, export
  and import both ways; 0008, 0016 and 0017 superseded for the hub
  only ([0037](docs/decisions/0037-two-catalog-stores-git-or-the-service.md)).
- **The hub**: in this repository under `hub/`, PHP and Symfony
  with MySQL, on hosting Joel already has (its address a setting of the app); v1 =
  accounts, my cards, the learned layer synced, the discographies shared;
  sign-in through the browser (PKCE), emails through Mailjet; the
  reference fetched from GitHub; no secret nor infrastructure detail in
  the public repository
  ([0038](docs/decisions/0038-the-service-symfony-in-the-repository.md));
  Symfony 8.2 rather than the LTS
  ([0039](docs/decisions/0039-the-service-on-symfony-8-2.md)); its API
  syncs files with a revision, two calls, the merge in the app with
  `merge-learned`, an account per profile, OAuth 2 with PKCE
  ([0040](docs/decisions/0040-the-service-api-syncs-files.md)); the
  reference catalog is the top of the pyramid — the hub follows it
  and gives back discographies by a pull request every 50 files, the
  reference wins
  ([0041](docs/decisions/0041-the-reference-is-the-top-of-the-pyramid.md));
  its tables, a file's history kept from v1, OAuth through
  `league/oauth2-server-bundle`
  ([0042](docs/decisions/0042-the-service-tables.md)); its privacy: the
  contract as legal basis, no tracking, logs 12 months, an account unsynced
  for a year deleted, the operator named in the configuration
  ([0043](docs/decisions/0043-the-service-privacy.md)); a shared
  discography accepted at once when new or a pure addition, otherwise
  held as `pending` for the reference's review, the reference's changes
  in force ([0044](docs/decisions/0044-how-the-service-accepts-a-discography.md));
  the core's client: `[catalog] store = "hub"` per profile, the
  catalog's tree on disk with no `.git`, the reference as GitHub's
  archive kept pristine, each file's ancestor in the state directory,
  the learned merged and a card changed on both sides kept aside, the
  vectors made on each machine, the tokens in a 0600 file, `forkstify
  hub join` to move a git profile
  ([0045](docs/decisions/0045-the-service-store-in-the-core.md)).
- **Whether the phone reaches this computer, watched**: a device that
  asks mDNS for Spotify devices and never connects to port 57500 within
  six seconds was turned away; `Seen`, `Blocked`, `Reached` told to both
  interfaces, the firewall found (ufw, firewalld) choosing the command
  shown to copy, never a change made by forkstify; Linux only
  ([0083](docs/decisions/0083-the-phone-reach-watched.md)).
- **Repeat loops the track that plays**: a toggle, lapsing when another
  track plays, every pass a listen in the learned layer;
  `Command::Repeat { on }` and `State.repeat`, MPRIS's `LoopStatus`,
  `R` and `:repeat` in the terminal
  ([0036](docs/decisions/0036-repeat-loops-the-track.md)).
- **Exclude an artist from my forkstify**: `ax` (was `ab` "ban") — never
  played nor proposed, off the map, the catalog list, the collection and
  the search, wherever it came from; the card stays, the field on disk
  stays `blacklisted`
  ([0052](docs/decisions/0052-exclude-an-artist-from-my-forkstify.md)).
- **Added, to discover, excluded**: an artist's three states, decided by
  its listener; the reference's cards — its new ones after an update —
  are *to discover*, proposed at every comfort with a tunable multiplier
  (×1 at comfort 0, ×0.5 at 5,
  [0054](docs/decisions/0054-to-discover-weighed-not-filtered.md)); added
  by `aa`, a like, the library import or a card made here; provenance is
  not a state, liked is taste; `added = true` in `learned/`
  ([0053](docs/decisions/0053-added-to-discover-excluded.md));
  *to discover* only within **the horizon** — two links of an added
  artist, my links laid over, never through an excluded one, ×0.5 at two
  links; beyond it a card is never proposed but still found, played and
  added, so the reference can widen by fame without filling anyone's
  space to discover
  ([0087](docs/decisions/0087-the-horizon.md)); an added artist is
  taken out by unticking *added* on its card — `withdrawn = true` in
  `learned/`, winning over the library, cleared by any gesture that
  adds, a like included
  ([0089](docs/decisions/0089-an-added-artist-taken-out.md)).
- **Links are mine**: one kind of link — a strength 1–5, then optionally
  how they are linked (a type) and why (free tokens); the reference's
  links are the defaults, what I change is a private layer in `learned/`,
  never proposed; a new card keeps its sources' links; the word
  *connection* goes, a one-time migration moves my card links and
  connections into the layer
  ([0055](docs/decisions/0055-links-are-mine.md)).
- **Top tracks are mine**: the reference's tops are the defaults, my
  changes a layer in `learned/` (`top = true|false` on the track), laid
  over in memory, never proposed; a new card keeps its own tops; a
  one-time migration
  ([0057](docs/decisions/0057-top-tracks-are-mine.md)).
- **The desktop app speaks French too**: English the original and the
  default, French a translation of the app only (terminal and widget stay
  English); the core keeps sending codes, the app words them through
  `t()` keyed by the English sentence; the catalog's content and the
  commits stay English; `[interface] language` per profile, on a new
  profile page — first of the settings —, the sync a red dot on the gear
  when it failed ([0058](docs/decisions/0058-the-app-speaks-french-too.md)).
- **Listening by album**: a journey by album — a whole album, then a
  fork of three albums shown from its start, one drawn at its end when
  none is chosen —, kept to its end; an album's own like and listens in
  `learned/`, apart from its tracks'; the candidates the artist's other
  albums and its tied artists', weighed by comfort with a cooldown; no
  per-artist setting; the home unchanged, a header entry "albums" to
  come on the liked albums
  ([0063](docs/decisions/0063-listening-by-album.md)).
- **A like is given on an album**: `albums` on the liked track in
  `learned/` (release titles, MusicBrainz data); an album card's heart
  is that album's, the recording on a liked album plays first; a like
  with no album — every one before — is every version's; the engine's
  weight stays the song's
  ([0062](docs/decisions/0062-a-like-is-given-on-an-album.md)).
- **The app's home: five doors, then the map**: a resume bar when a
  journey is saved, five numbered doors with their reasons (`1`…`5`,
  enter draws, the comfort dial orders them), the map below, weighed
  not filtered, without the artists to discover; the search in the
  header; new doors *far from your habits*, *new in my catalog* (an
  added date in `learned/`) and *to discover*; "liked, never a starting
  point" waits for a count of journey starts
  ([0061](docs/decisions/0061-the-app-home-five-doors-then-the-map.md)).
- **Patches**: one TOML file of cards and links, laid over by the
  listener's own gesture; the official list in the reference under
  `patches/`, by pull request, followed by the hub; any other from
  its address; reference → patches in the order applied → mine, which
  always wins; a patch's new artists *to discover*; followed or pinned,
  a copy in `learned/`, frozen when the file disappears
  ([0067](docs/decisions/0067-patches.md)); a patch made here is a
  local TOML file, the hub hosts none, the official patches a list
  (default) or a grid, making one from "my catalog" to frame
  ([0068](docs/decisions/0068-a-patch-made-here-is-a-local-file.md));
  in the reference `patches/<slug>.toml`: `format`, `name`, `kind`
  (closed list), `by`, an integer `version`, `[artists]` slug = MBID,
  `[[links]]` from/to/strength/how/why or `removed`, no `audience`; an
  official patch carries no cards, its new artists enter `cards/`
  ([0069](docs/decisions/0069-the-patch-format.md)); an applied patch
  is one file, `learned/patches/<slug>.toml` — the copy, then
  `[applied]` order, follow, source —, the higher version winning
  between computers, a patch from an address applied only when all its
  artists have cards, both stores
  ([0070](docs/decisions/0070-applied-patches-in-learned.md)); made
  from "my catalog" in a *make a patch* mode — artists ticked, the links
  between them as I have them, a card only here flagged, the file in
  the catalog's `patches/` (my fork), proposed from the app with the
  cards it needs
  ([0071](docs/decisions/0071-making-a-patch-from-my-catalog.md)), in the
  catalog tree's `patches/` with the hub store too, uncommitted and
  unsynced
  ([0072](docs/decisions/0072-a-patch-made-here-in-the-catalog-tree-for-both-stores.md));
  "listen to it" starts a journey framed by the patch — its artists
  along its links, an applied one or not (laid over in memory) —, with
  artists from outside mixed into every branch, one step away, never
  two in a row, by a chance the comfort slides (`patch_outside_cocoon`
  0.10, `patch_outside_open` 0.35, capped at 0.5); a chip leaves the
  frame; the app first
  ([0073](docs/decisions/0073-listening-to-a-patch.md)).
  The hub hosts the accounts' patches, each at its address under
  the profile, opened by the app as any patch from its address; picking
  from a catalog on the website needs an account, the patch carries the
  cards the reference lacks and is a copy
  ([0075](docs/decisions/0075-the-service-hosts-the-accounts-patches.md),
  superseding 0068's "the hub hosts none").
- **The website's public profile** (`/@name`): off until turned on, a
  switch per part — tastes, map and catalog, my links, liked albums,
  familiarity, recent plays —, the last two and my links off by default;
  my links can be published, and publishing is not proposing
  ([0074](docs/decisions/0074-a-public-profile-each-part-switched-on.md));
  a git user has a profile through a light account holding their public
  fork's address, read again by the hub; the CC0 consent a line under
  "create my account"; the site's address a setting
  ([0076](docs/decisions/0076-the-website-accounts-and-git-profiles.md)).
- **The showcase and the hub, apart**: the showcase (home,
  descriptive pages, download) a private static site on the main domain,
  its source with the private deployment; the hub, open source, on
  its subdomain with every account page, profiles, patches, privacy and
  terms; links both ways, the showcase's address a setting, `/@name`
  redirected from the main domain, one Signal stylesheet
  ([0077](docs/decisions/0077-the-showcase-and-the-service-apart.md)).
- **The service is called the hub**, on `hub.forkstify.app`, renamed
  everywhere — folder, module, `store = "hub"`, `forkstify hub …`, the
  words on screen; the decisions before keep their words
  ([0078](docs/decisions/0078-the-service-is-called-the-hub.md)).
- **Building the hub's pages and the showcase**: the hub computes the
  profile in PHP (the reference's cards with the account's layer, the
  familiarity tested against the core's), its map a Svelte component
  built by Vite; the showcase in Astro, in a new private repository; a
  handle (changeable, the old address redirected) and a name; `/fr/` on
  the showcase, a cookie on the hub; the Signal stylesheet copied from
  the app's tokens, checked, served by the hub
  ([0079](docs/decisions/0079-building-the-hub-pages-and-the-showcase.md)).
- **The hub runs on MariaDB 10.11**, in production and in development;
  MySQL not refused for whoever hosts their own, untested; our
  deployment a copy — built in the containers, `rsync` over SSH, the
  server's cron —, no Ansible, the tasks private
  ([0081](docs/decisions/0081-the-hub-runs-on-mariadb.md)).
- **The hub schedules its own commands**: `#[AsPeriodicTask]` on each,
  one worker (`messenger:consume scheduler_default`) started every
  minute by one cron entry, stateful and locked
  ([0082](docs/decisions/0082-the-hub-schedules-its-own-commands.md)).
- **Genre tags are the catalog's own words**: MusicBrainz's genre
  associations are CC BY-NC-SA, so they go; the reference's tags are
  its own, an agent proposing the missing ones by pull request; my
  changes a layer in `learned/`; an artist the reference lacks is born
  without a genre, its service neighbours `audience` (0026 without
  exception) until a tag is chosen from MusicBrainz's CC0 vocabulary,
  then retyped ([0080](docs/decisions/0080-genre-tags-are-the-catalogs-own-words.md)).
- **The reference's process: MusicBrainz in, an agent to qualify,
  Deezer out** — Deezer's terms forbid a database of its metadata, so it
  is no longer read; every new datum comes from MusicBrainz's CC0 data,
  a card born raw (relations as links, no genre, Spotify's tops read on
  the machine) and sent up as it is — a standing pull request from the
  listener's GitHub fork behind a setting on by default, or the hub's —, pure
  additions merged automatically; an agent qualifies the reference
  (genres, links, tops) by reviewed pull requests, the current cards
  first; the reference widened by Joel's picks; a name → MBID index (and
  albums if light) carried by the app as a release asset; what a
  listener adds stays in `learned/`; `audience` goes
  ([0085](docs/decisions/0085-the-reference-process.md)).
  A raw card goes up only complete — its MBID and its discography file —,
  on both paths; an artist with no release kept stays in the listener's
  catalog ([0092](docs/decisions/0092-a-raw-card-goes-up-complete.md)).
  A card whose Spotify id MusicBrainz does not confirm goes up with its
  evidence (its releases matched on that Spotify artist) and waits for
  Joel's review, never merged automatically; merged, the card's
  `spotify` is the link, read by the hub's build beside MusicBrainz's
  and winning over it; giving it back to MusicBrainz is Joel's gesture
  ([0095](docs/decisions/0095-a-spotify-link-contributed-and-reviewed.md)).
  Its agent is `forkstify qualify`: `claude -p` with no tools, Opus in
  batches of 5, MusicBrainz facts and the genre vocabulary in, nothing
  from Deezer nor any list of the catalog's artists; genres, tops from
  the discography's titles, links named freely, all checked by code; a
  link to an artist without a card written at once; one pull request a
  pass and a widening list beside it
  ([0086](docs/decisions/0086-forkstify-qualify.md)).
  Its names index: the 50,000 most known artists and every card, their
  Latin-script aliases, disambiguation, country, year, Spotify id, and
  their albums without MBIDs, one gzipped file built by `forkstify index`
  from the dump, the release `names` of the reference, fetched weekly
  when it changed; the search lists its artists under the cards and the
  free search asks it before MusicBrainz
  ([0088](docs/decisions/0088-the-names-index.md)).
  When they do not know an artist, the app reads **MusicBrainz from the
  hub** before the API: static files by key under `/mb/` — `artist/`,
  `spotify/`, `name/` (the homonyms of a normalized name), then
  `discography/` —, built from the dump's CC0 core by a scheduled GitHub
  Actions workflow, fetched by the hub's scheduler, a list of what changed
  per build that is also the new-release watch; no database, no account
  ([0091](docs/decisions/0091-musicbrainz-read-from-the-hub.md)); one
  file per bucket of keys (4 hex characters), each build under its own
  path with `latest.json`, gzipped files the app inflates, their address
  a setting — any web server, object store or CDN will do
  ([0093](docs/decisions/0093-the-hub-files-in-buckets-by-build.md)).
  **The application no longer calls MusicBrainz's API** (but for a record
  added by hand, 0101) — too often "busy" to be of use: the files hold every artist's discography, the
  free search reads the names index then the files' `name/`, the backlog
  asks the files again at each new build
  ([0096](docs/decisions/0096-the-application-no-longer-calls-musicbrainzs-api.md)).
  The files hold every artist credited on any release group or linked to
  a Spotify artist, the discographies still only for the records kept
  ([0098](docs/decisions/0098-the-files-hold-every-credited-or-spotify-linked-artist.md)).
- **A Latin name for a name in another script**: an optional `latin`
  in the card (*Mulatu Astatke* for ሙላቱ አስታጥቄ), chosen once and
  reviewed by pull request, filled at birth from MusicBrainz's primary
  English, else French, alias; shown in place of `name` everywhere while
  every interface language is written in Latin script, the original under
  it on the app's card and found by the search; the file named after it
  ([0090](docs/decisions/0090-a-latin-name-for-a-name-in-another-script.md)).
- **Every artist of the library gets a card**: the setup's coverage
  without threshold nor ceiling, a card born from the hub's files only;
  a discography or an artist they lack queued in the state directory and
  fetched in the background at MusicBrainz's pace, tried again when it
  is busy; one still unknown listed to identify by hand
  ([0094](docs/decisions/0094-every-library-artist-gets-a-card.md));
  that list is shown — under the setup page's coverage in the app, with
  `:generate` in the terminal —, an artist identified by pasting its
  MusicBrainz page (kept and asked again at the files' next build when
  they lack it) or set aside, no card wanted, no longer counted missing;
  the names index also holds each name without its leading article
  ([0097](docs/decisions/0097-the-artists-to-identify-by-hand.md));
  an artist identified by its name alone must share titles with the
  Spotify artist, otherwise it is to identify by hand, and an artist
  whose Spotify id or MBID has a card gets no second one
  ([0099](docs/decisions/0099-a-name-alone-proves-nothing.md)).
- **The day an album was liked and a link tied**: `liked_on` and
  `added_on` in `learned/`, never guessed, kept when a link changes; the
  public profile shows the last first
  ([0100](docs/decisions/0100-the-day-of-a-like-and-of-a-link.md)).
- **A liked track does not like its artist**: it still adds it (0053),
  its heart stays empty until it is liked itself; the suggestions keep
  reading the liked tracks; the Spotify library counts as before
  ([0102](docs/decisions/0102-a-liked-track-does-not-like-its-artist.md)).
- **Proposing a selection, from "my catalog"**: *changed by me* is the way
  in, across every state; a box per artist, the change in plain words,
  one pull request with the chosen paths only; git store only for now
  ([0056](docs/decisions/0056-proposing-a-selection-from-my-catalog.md)).
- **The engine's numbers are tunable in the configuration**: a `[tuning]`
  section in `config.toml`, one name per number, defaults = the previous
  code, read at launch
  ([0023](docs/decisions/0023-engine-numbers-are-tunable.md)); the app's
  engine page (settings icon of the header, beside setup) writes them
  ([0050](docs/decisions/0050-the-engine-page-writes-the-tuning.md)),
  and its "apply" button puts them in force at once, without a relaunch
  ([0051](docs/decisions/0051-the-engine-page-applies-at-once.md)).
- **The learned layer lives in `learned/`** (one file per artist, decayed
  counters, six-month half-life)
  ([0014](docs/decisions/0014-shape-of-the-learned.md)), **and syncs
  itself**: pull on start, a commit every ten minutes and on exit, a push in
  the background, merging **by counter**; the application's commits are in
  English and carry the trailer `Forkstify: <kind> <version>`
  ([0017](docs/decisions/0017-syncing-the-learned.md)).
- **Git is embedded in the core**: `git2` with libgit2, OpenSSL and
  libssh2 built in, nothing needed on the machine; one module,
  `core/src/git.rs`; the learned syncs by a merge (no more rebase nor
  merge driver); an update from the reference keeps my card and puts
  theirs aside; SSH by the agent or a key, HTTPS by the credential helper,
  a typed token or `gh`'s; the proposal built in memory
  ([0046](docs/decisions/0046-git-embedded-in-the-core.md)).
- **Spotify read through the librespot session, with no search**: the
  sound's sign-in reads the metadata, the library and the playlists — no
  client id, no Web API (0047 superseded); a title resolves in its
  artist's catalogue, the artist's Spotify id comes from MusicBrainz, the
  free search looks in the harvested discographies; the assistant's step 4
  removed; a Web API with one's own client id stays a possible way out,
  unwritten
  ([0048](docs/decisions/0048-spotify-read-through-the-session.md));
  the free search asks MusicBrainz — artists, else albums — then reads
  their tracks on Spotify through the session
  ([0049](docs/decisions/0049-the-free-search-through-musicbrainz.md)).
- **The application does its own vectorizing**: a generated card is born
  with its vector, in the same commit; `forkstify vectors` regenerates the
  index and replaces the Python script; same model, 128 tokens, normalized
  vectors ([0019](docs/decisions/0019-the-application-vectorizes.md)).
- **The target of a gesture is the highlighted row, otherwise what is
  playing** — for `t`, `a` and `e`; one rule on the axis
  ([0020](docs/decisions/0020-the-target-of-a-gesture.md)).
- **The repository is also the Omarchy plugin**: `manifest.json` at the
  root, `omarchy/` for the widget, the plugin installs and launches the
  binary; and the player publishes real MPRIS metadata, `forkstify:next`
  included
  ([0021](docs/decisions/0021-the-repository-is-the-omarchy-plugin.md));
  the binary it installs is the desktop app, released beside the
  terminal, which stays `install.sh --tui`
  ([0084](docs/decisions/0084-the-omarchy-plugin-installs-the-app.md)).
- **Language: everything in this repository is in English**, prose
  included — the documentation, the decisions, the design notes, this file,
  the code (identifiers, comments), the vocabulary on disk (paths,
  subfolders, format fields), the messages of the commits the application
  produces, and the interface itself (screens, messages, command line,
  widget). Aimed at open source; the interface went first on 2026-09-10
  ([0022](docs/decisions/0022-english-interface.md)), the prose followed on
  2026-09-21 ([0024](docs/decisions/0024-everything-in-english.md)).
  Subcommands `journey` and `listen`.

## What is left to settle

No large decision is pending any more: the concept, the language, the format
and the catalog model are all fixed. The fine questions are listed at the
end of each note in `docs/design/` and get settled along the PoC.

**The current state and the next steps are in
[`docs/progress.md`](docs/progress.md)** — that is a new session's entry
point, to be kept up to date with every advance.

## Spotify constraints

Verified on 2026-08-30 in the official documentation and in librespot's and
spotify-player's READMEs, unless stated otherwise. Detail and sources in
[`docs/design/spotify.md`](docs/design/spotify.md).

- **Spotify Premium** required, for librespot.
- **Web API**: every application needs a *client id* registered on the
  developer dashboard. An application in **development mode** is limited to
  **5 users** declared by hand. **Extended mode** has only been granted
  since May 2025 to established **organizations** with at least **250,000
  monthly active users**. A free project therefore cannot obtain a shareable
  client id. forkstify no longer reads the Web API: ncspot's id, used until
  2026-12-06, is its owner's, who asks that it is not used, and librespot's
  is throttled on it (0047). It reads through the librespot session
  instead ([0048](docs/decisions/0048-spotify-read-through-the-session.md)).
- **The web player's search** (`api-partner.spotify.com`) answers 403
  "Client/request not allowed" to any other client (verified 2026-12-06):
  forkstify does not pass itself off as a browser, and has no search.
- **Recommendations, related artists, audio features**: closed to new
  applications since late 2024. The project does not depend on them by
  design ([0002](docs/decisions/0002-shared-forkable-catalog.md)).
- **librespot** (Rust) makes the application a Spotify Connect device,
  discovered from the phone's app with no password to type. It does not use
  the developer dashboard. It is not officially supported by Spotify.

## How the agent works here

The rules in `~/Work/chorizo/AGENTS.md` apply (French with Joel, everything
dockerized, no `sudo`, ask before any `push`, any deletion, any root
action). On this repository, in addition:

- **Everything generated is generated in English.** Documents, decisions,
  design notes, code and comments, vocabulary on disk, the interface, and
  the commit messages the agent writes — the whole repository is in English,
  prose included
  ([0024](docs/decisions/0024-everything-in-english.md)). The only French
  left is the conversation between Joel and the agent in the terminal.
- **Design before coding.** As long as a decision a piece of code depends on
  has not been made, the agent does not write it. It proposes, compares,
  recommends, and waits for Joel's call.
- **Record in the right place.** A decision made → a file in
  `docs/decisions/` and a line here. A direction or a question → the note in
  `docs/design/` concerned. A new word → `docs/vision.md`. This file stays
  short.
- **The catalog first.** Faced with a choice, favor what makes the catalog
  more accurate and the branches more readable.
- **Verify before asserting**, especially anything to do with the Spotify
  API: read the official documentation of the moment, and say what could not
  be verified.
- **No secret in the repository.** Spotify credentials, tokens and
  third-party API keys go in a file ignored by git.
- **Sobriety.** No "just in case" file, no dependency without an established
  need, no abstraction before the second use.
- **Commits and pushes as we go** on both forkstify repositories (asked for
  by Joel, 2026-08-31), messages in English
  ([0024](docs/decisions/0024-everything-in-english.md)). The chorizo
  repository keeps its own rule: ask before pushing.
- **Keep `docs/progress.md` up to date** with every notable advance — that
  is what makes it possible to pick the work back up in a new session.

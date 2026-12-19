# A desktop app and a website: opening forkstify up

Working note, from conversations between Joel and the agent on 2026-11-27
and 2026-11-28. **Decided** = Joel's call in those conversations, not yet
recorded in `docs/decisions/`; **direction** = proposed, uncontradicted;
**to settle** = open question; **dropped** = considered and set aside.

## Why

Forkstify is niche: Linux, a terminal, keyboard chords. Developers who saw
it liked the idea, but the geek side put them off — and what put them off
was **the terminal**, not Linux nor the keys. A professional of the
independent music scene confirmed that a player whose every algorithmic
setting is in your hands would interest independent professionals a lot,
even wired to Spotify only, provided it is accessible.

## Who it is for

- **Decided**: the listener **and** the independent professional (label,
  programmer, artist) — and one is the other: a pro is a listener who
  publishes. **One kind of account**; publishing is a matter of
  visibility. A label is an account whose catalog and patches are public
  and put forward.
- **Decided**: the product is not bent for labels. Labels adapt to the
  model if they want to use it; a label's own catalog is a large patch.

## The shape: a desktop app plays, a website shows

- **Decided**: **no hosted player.** A hosted service would need its own
  Spotify client id, and a client id in development mode serves 5 users
  declared by hand; extended mode is for organizations with 250,000
  monthly active users ([spotify.md](spotify.md)).
- **Dropped**: Spotify's **iFrame API** (the embeds) as the player. Read on
  2026-11-27: no client id appears to be needed, but the documentation does
  not say whether embeds play full tracks or 30-second previews; forum
  reports say full playback needs a logged-in desktop browser, and that
  `play()` called from code starts a preview where the embed's own button
  plays the full track; there is no "track ended" event to chain on;
  autoplay "might not be supported", Safari blocks it. And the Developer
  Policy, III.11: "*Do not build products or services that mimic, or
  replicate or attempt to replace a core user experience of Spotify*".
- **Decided**: **a local desktop app** plays the music — librespot, as the
  terminal version does — runs the engine and does the computing (card
  generation, vectors, MusicBrainz and Deezer calls, from each user's own
  machine and IP). It signs in to a forkstify account.
- **Decided**: **a hosted service** holds the accounts, the catalogs, the
  profile pages and the patches. **It never calls Spotify's API.** The only
  sound on the website is Spotify's own embedded players, to listen to an
  artist from a page.
- **Direction**: one principle sums it up — **the server stores and shows,
  the client computes.** It keeps the server cheap and stays clear of
  MusicBrainz's limit of about one request per second per IP.

## The desktop app

- **Direction**: **Tauri**, for Linux, Windows and macOS (iOS and Android
  since Tauri 2 — to reconfirm). What carries over as is: librespot with
  `rodio`, `libmdns` discovery (to test behind the Windows firewall),
  `fastembed` / ONNX Runtime, the engine, TOML.
- What assumes Linux today:
  - ~~`git` on the command line~~: embedded since
    [0046](../decisions/0046-git-embedded-in-the-core.md) (`git2`,
    `core/src/git.rs`, 2026-12-05). `gh` stays, optional: forking on
    GitHub and opening the pull request.
  - Minor: `xdg-open`, `xdg-terminal-exec`, `nvim` for editing a card,
    `claude` in `suggest.rs` (to rethink for a non-developer audience), the
    `~/.config` paths.
  - MPRIS and the Omarchy widget: Linux only, behind a build option.
- Distribution, built by a CI: GitHub Actions' macOS and Windows runners
  are free for a public repository, no Mac to buy; three webviews to test
  (WebView2, WebKit, WebKitGTK). No store: everything is downloaded from
  the website.
- **Signing** (read 2026-11-29). Unsigned, Windows' SmartScreen shows a
  warning ("More info", "Run anyway") and macOS' Gatekeeper blocks the
  first launch — since Sequoia the right-click "Open" no longer works; what
  remains is "Open Anyway" in Privacy & Security (reported missing for some
  unsigned apps) or `xattr -dr com.apple.quarantine` in a terminal.
  **Measured with the desktop spike** (2026-11-29, macOS 26.6.2, Intel): no
  "Open Anyway" button for the unsigned bundle — only the terminal command
  opened it. The macOS bundle must be **universal**: an arm64-only one is
  "not supported on this Mac" on an Intel machine. Homebrew
  casks that fail Gatekeeper are disabled since 2026-09-01. An app built on
  the Mac itself is not quarantined.
  - **Decided**: **Windows is signed through
    [SignPath Foundation](https://signpath.org/)**, free for open source:
    an OSI licence (MIT fits), binaries built automatically from the public
    repository, two-factor authentication for every member, a mention of
    SignPath in the releases; the publisher shown is SignPath Foundation.
    Until it is granted, unsigned with instructions on the download page.
  - **Decided**: **macOS gets an Apple Developer ID ($99 a year) only once
    people use it.** Until then, unsigned, with instructions. An individual
    enrolment needs an Apple account with two-factor authentication, an
    identity check and the payment (a D-U-N-S number is for organizations
    only).
  - **Direction** — how to know people use it: the service already records
    each synced computer and its system (the dashboard shows them), so
    *macOS computers synced in the last 30 days* is the signal, counted in
    aggregate and stated in the privacy policy; set beside the macOS
    downloads of each release (GitHub counts them), it also shows how many
    give up at Gatekeeper. The threshold is Joel's to set.
- **Direction**: the app's interface is web technology, so the core can
  also serve it to a browser — **`forkstify serve`**, a second mode for a
  home server, a phone as remote control, or the geeks. It avoids no
  signing (a binary still has to run) and adds work of its own: a process
  without a window, a local API to protect (an access token, the origin of
  requests checked). Cheap if the core exposes its commands and state as an
  API from the start.

## The terminal version stays

- **Decided**: the terminal version is kept, and both are maintained
  together.
- **Decided**: the terminal version may sign in to a service account too.
- **Direction**: **one core, two faces.**

  ```
  forkstify-core   engine, catalog, learned, sync, sound, Spotify, patches
     ├── forkstify       the terminal interface (ratatui)
     └── forkstify-app   the Tauri interface
  ```

  The rule: **a function that exists in only one interface was coded in
  the wrong place.** The frontier already exists — "everything is a `:`
  command" ([0013](../decisions/0013-keyboard-tuning-measure-or-edit.md)):
  the core exposes commands and a state; the terminal maps keys to
  commands, the desktop app maps clicks to the same ones. The terminal
  stays where things get invented.
- The work: untangling `listen.rs` (5,000+ lines), one command at a time,
  the terminal version working at every step; its tests become the core's.

## Several people on one computer

Asked by Joel on 2026-11-29: two people of the same household, each with
their own catalog and connections, on the same computer.

- Separate system sessions already give separate accounts; a shared family
  session needs **profiles in the app**, chosen at start and switchable.
- **Direction** — per profile: the forkstify account (its token); my edits,
  my patches, my learned layer; the comfort, the language, the interrupted
  journey; **the Spotify account** (Premium Family gives each member their
  own) — switching profile reopens that profile's librespot session, its
  credentials kept apart in the system keyring.
- Shared on the machine: the reference catalog, the discography, the
  vectors (universal — the layers make it natural); the Spotify match,
  which depends mostly on the account's country — to check, the market has
  bitten before.
- **One profile plays at a time** (one sound output): switching pauses and
  keeps each one's journey. No lock between profiles, a trusted computer; a
  PIN later if the need shows. The bar widget and MPRIS show the active
  profile.
- Every path of the core depends on the profile (configuration, caches,
  learned): cheap while the core is extracted, painful afterwards.

## Languages

Asked by Joel on 2026-11-29.

- **Decided**: **the terminal version stays in English only.**
- **Decided**: the desktop app and the website are **translatable**,
  **English by default**, French to switch to; adding languages if it costs
  little — Spanish and Czech are wished for. This completes
  [0022](../decisions/0022-english-interface.md) ("*one single language on
  screen*"): English stays the source language, the decision to write.
- **Direction**:
  - The app reads the system language, falling back to English; the choice
    is then kept **in the profile** and synced with the account, so each
    person has theirs. The website follows the browser, with a selector.
    Carrying a choice from the download page into the installer is not
    worth it.
  - The engine returns **structured reasons** (a type and its parameters)
    instead of English sentences; each interface puts them into words —
    the terminal in English, the app in the profile's language. The right
    frontier between core and interface anyway.
  - The translation lives in the app's front end (a library that handles
    plurals the CLDR way: Czech has three forms); the website keeps
    Symfony's translation component, its texts being different.
  - A **glossary per language** fixes the product's words (*branch*,
    *fork*, *card*, *comfort zone*).
  - A check for missing keys and machine translation in the workflow keep
    upkeep low; a human reads each language over.
  - Staying in English: the format on disk, the configuration keys, the
    command line, the application's commits. **Catalog content stays in its
    author's language**: the reference's link notes and descriptions are in
    English, so a French interface quotes English notes.
- Once the tooling runs, a language is a generated file and a review.
  Start with English and French, then Spanish and Czech.

## Storage: layers, not forks

- **Decided**: Joel accepts being a **service operator** — hosting,
  accounts, personal data (the learned layer is listening history).
- **Decided**: cards, links and published patches **public by default**;
  **what you listen to private by default** (the learned layer, the tops of
  the moment), with a switch to share the tops.
- **Dropped**: git as the service's storage, with a git host (Forgejo) and
  one full fork per account. Measured on a real fork: 429 cards, 15 MB in
  `.git`, most of it `discography/`; a broad reference would weigh 50–150
  MB per fork, duplicated in every account.
- **Direction**: **no git for the service's accounts.** What is universal
  or recomputable exists once; what is personal is a layer:

  | Data | Nature | Where |
  |---|---|---|
  | `discography/` | universal (MusicBrainz) | once, shared by every account |
  | `vectors/` | recomputed from the cards | nowhere: the app recomputes them |
  | `cards/` | an opinion, mostly the reference's | the reference + each account's differences |
  | patches | someone else's opinion | once, at their author's |
  | `learned/` | personal, private | per account |

  ```
  reference catalog (git, public)  +  discography (shared)
          ↓
  patches applied, in order
          ↓
  my edits (a layer per card)
          ↓
  my learned layer (counters, private)
  ```

  What git did becomes: history and undo → an edit log; "my edits" → the
  layer itself; pulling the reference → automatic, nothing to merge — when
  the reference changes a field I edited, mine wins and the interface says
  so; the pull request → the service opens it on the reference repository;
  syncing several machines → counters sent to the server, which adds them
  up; leaving with your data → an export in TOML, or a git repository on
  request.
- **Decided** (2026-12-04,
  [0037](../decisions/0037-two-catalog-stores-git-or-the-service.md)):
  **two catalog stores, chosen per profile** — git (a clone, any remote or
  none, as Joel has now; the terminal and the app alike) or the service's
  layers. **TOML is the common language**, export and import both ways.
  The git store needs neither `git` installed (an embedded library) nor
  GitHub. Was: git kept for the reference and the autonomous terminal
  mode only.
- **Direction**: **nothing you have is locked in.** Your catalog can always
  be downloaded; if the service closes, nobody loses theirs.
- Superseded by [0037](../decisions/0037-two-catalog-stores-git-or-the-service.md)
  for the service's accounts only — the git store keeps them:
  [0008](../decisions/0008-the-fork-is-the-overlay.md) (no separate
  overlay — the patches already contradict it),
  [0016](../decisions/0016-broad-base-and-on-the-fly-generation.md) ("*one
  fork per user, not a repository of differences*" — its reasons, pulling
  from upstream and proposing back, are met by the layers),
  [0017](../decisions/0017-syncing-the-learned.md) (the learned layer
  synced through git).
  [0025](../decisions/0025-the-review-is-the-pull-request.md) is not
  superseded: the review stays the pull request, on the reference's side,
  whichever store proposes.

## Patches

A friend's, a label's or forkstify's own set of links and cards, applied
and removed at will.

- **Decided** (2026-12-18, [0067](../decisions/0067-patches.md)): one
  TOML file, cards and links in 0055's shape; the official list in the
  reference under `patches/`, by pull request, followed by the service
  (0041); any other patch from its address; the layers reference →
  patches in the order applied → mine, which always wins; a patch's new
  artists *to discover*; followed or pinned; a copy of the applied
  version in `learned/`, frozen when the file disappears; "via the
  patch…" in the reasons. Mockups: page *App* "Patches in the desktop
  app", page *Website* "My patches" and "Patch page — missing states".
- **Decided** (2026-12-18, [0068](../decisions/0068-a-patch-made-here-is-a-local-file.md)):
  creating a patch writes a local TOML file — shared at an address, or
  proposed to the reference by pull request; the service hosts none, the
  website's patch screens wait; the official patches as a list or a grid,
  the list by default.

### Making a patch from my catalog

**Decided** ([0071](../decisions/0071-making-a-patch-from-my-catalog.md),
2026-12-18): the four open points below settled as recommended — the
links as I have them, a card only here flagged, the file in the
catalog's `patches/`, proposed from the app. The framing, kept for its
reasons:

Wanted in the app (0068). Framed on
2026-12-18, from the mockups "Create a patch" and "My patches ·
published by me" (made for the website, read here for the app), 0056's
selection in "my catalog", and what 0067–0070 already fix: a patch is
0069's file — `[artists]` slug = MBID, `[[links]]` from/to/strength/
how/why or `removed`, no `audience`, an integer version —; an official
patch carries no cards (0069, 7); a patch from an address brings none
yet and is refused while one of its artists has no card where it is
applied (0070, 3).

**What it is for**: sharing a slice of my catalog — a scene I know, a
label I follow, the links I wrote — with someone else, or proposing it
to the reference as an official patch. Not for my own listening: what
it carries is already in my catalog.

1. **What one picks — direction**: a second mode of "my catalog",
   beside *changed by me*: **make a patch**. One box per artist, as
   0056's selection, none ticked at the start; the filters, the search
   and the state selector work as usual, and "tick all shown" makes a
   tag or a search a starting point. The ticked artists are the patch's
   `[artists]`, with their cards' MBIDs. A start from the map
   (a selection drawn there) can come later, on the same core.
2. **Which links — to settle.** A link goes in only when both its ends
   are ticked (the mockup's rule). Then, which ones:
   - **(a) the links as I have them** — the reference's, the applied
     patches', mine laid over, as the engine walks them — each untickable
     in a review step; my removals of a reference link between two
     ticked artists go in as `removed = true`. The patch is my view of
     that slice, whole. *Recommended*: a label or a scene is mostly
     links the reference already has; without them the patch says
     little to a catalog that lacks them (a fork behind, another
     catalog).
   - **(b) mine only** (0055's layer): small and personal, but empty
     for a slice I agree with the reference on.
   `audience` never goes in (0069, 4). The strength is the proximity as
   the engine reads it; `how` the type, `why` the note's tokens.
3. **Which cards — to settle.** A ticked artist whose card the
   reference lacks (made here) would make the patch unapplicable
   elsewhere (0070, 3):
   - **(a) flag it**: the row says "its card is only here", the patch
     can still be written; proposed to the reference, the card goes in
     the same pull request (an official patch's new artists enter
     `cards/`, 0069, 7). *Recommended*: no new format, and the reference
     path is the one that matters.
   - **(b) embed the cards** in the patch (0067, 3): a patch made here
     works anywhere at once, but it reopens 0070, 3 and the format.
   - **(c) refuse** the artist until its card is in the reference.
4. **Where the file goes — to settle.**
   - **(a) the catalog's `patches/`**, committed, beside the
     reference's: with the git store it is in my fork, so its address is
     the fork's file on GitHub (shareable as is), and proposing it is a
     pull request like a card's. It lists with the official ones, marked
     *made by me* — as a card is mine when it differs from the
     reference's. *Recommended* for the git store.
   - **(b) a folder of the profile** (`<data dir>/patches/`), a "show in
     the folder" button; sharing is by hand. The only way with the
     service store, which has no fork (0045).
   - **(c) a save dialog** each time.
   The form: a name, a kind (0069's closed list), one or two sentences,
   `by` (the profile's name by default); the slug from the name.
5. **Its life after — direction.** The file is its own memory: its
   `[artists]` is the selection. "My patches" (a section of the patches
   page) shows, for each, what my catalog would carry now against the
   file — the same reading as a patch looked inside —, and "write v2"
   raises the version (0069, 5), the review step showing the links
   again. Unticked links are not remembered: the review shows them
   again, unticked by nobody — a rare gesture, not worth a second list.
6. **Proposing it — to settle.**
   - **(a) from the app**, as 0056 proposes cards: one pull request to
     the reference with `patches/<slug>.toml` and the cards it needs
     (3a), `by` the author's word; proposing again updates the same pull
     request, the CI checking the version raised (0069, `--since`). Git
     store only, as 0056. *Recommended*.
   - **(b) by hand**: the file is there, the author opens the pull
     request.

### Starter patches

Proposed on 2026-12-18; Joel kept the first six, written in 0069's
format ([0069](../decisions/0069-the-patch-format.md)); rosters checked
on MusicBrainz (release labels) that day:

1. **Vicious Circle** — the Bordeaux label (MusicBrainz
   `3014f66e-77b0-4cbc-8798-5537f64ba857`, since 1993).
2. **Born Bad Records** — the Paris label (MusicBrainz
   `c82f5a52-138e-46b0-b359-acab96b71ce6`, since 2006).
3. **Prague and Brno, around 2000** — the Czech scene.
4. **French touch family tree** — as in the mockup.
5. **After Bristol** — trip-hop, its roots and its heirs.
6. **Post-punk, the long way round** — from 1978 to the 2020s.
7. ~~French alternative rock, the festive years~~ — not kept.


## A guardrail

**Direction**: **nothing enters a listener's branches without a gesture of
theirs.** A patch is applied because it was chosen, never because it was
paid for: no sponsored patch, no paid placement, no "recommended for you".
Every list on the website says how it is sorted. That is the road by which
platforms become ad networks, and forkstify does not take it.

## Spotify identifiers in the service

Today ([0027](../decisions/0027-the-discography-is-catalog-material.md),
[0028](../decisions/0028-the-discography-file-and-its-match.md)): one
Spotify artist id per card; album ids in the discography only when
MusicBrainz has the link; the track-level match made on each machine and
kept 30 days. The learned layer keys tracks by title, not by Spotify URI.

**Direction**: **the server keeps nothing that comes from Spotify's API,
except the card's artist id.**

| Data | Source | Where | How long |
|---|---|---|---|
| Spotify artist id | the card | reference layer, shared | as long as the card |
| Album id | MusicBrainz, or pasted by hand ([0059](../decisions/0059-a-release-spotify-album-pasted-by-hand.md)) | shared discography | no limit: a person's word, not Spotify Content |
| Track list and URIs | Spotify API | **on the machine only**, never uploaded | 30 days, then checked again |
| Spotify library (liked, playlists, followed) | Spotify API | **on the machine only** | to set — 30 days, like the match |
| Learned layer | listening | server, private | the account's lifetime |

- The learned layer sent to the server is keyed by artist MBID and track
  title — ideally by MusicBrainz recording MBID — never by Spotify URI.
- The website's embeds use only what the server may hold: the artist
  embed (the card's id), the album embed (when MusicBrainz has the link).
  The tops of the moment show as titles.
- To reduce calls without sharing anything from Spotify: more MusicBrainz
  links; the **ISRC** MusicBrainz carries, to resolve a track in one exact
  call (coverage to measure); MusicBrainz-side decisions shared (which
  edition is the original, title normalization exceptions).
- **Dropped** (2026-11-28): a shared cache of Spotify ids on the service,
  resolved on demand, kept 30 days, sent to the apps in batches. Against
  it, the Developer Terms (v10, 15 May 2025), IV.3: "*you may not store,
  aggregate or create compilations or databases of Spotify Content*", and
  the caching exception says "*locally*"; IV.2: "*do not transfer Spotify
  Content to third parties*". Playback would also depend on the service.
  The gain — a few calls per played artist per month — does not weigh
  enough.

## Hosting and money

- **Decided**: **free, funded by donations.**
- **Decided** (2026-12-05,
  [0038](../decisions/0038-the-service-symfony-in-the-repository.md)):
  **Symfony and MySQL on hosting Joel already has** — the detail
  in [service.md](service.md). Was the direction: Clever Cloud Prices read on 2026-11-28 in Clever Cloud's public API
  (`api.clever-cloud.com/v4/billing/price-system`, zone Paris, EUR per hour
  × 730 hours; very likely excluding VAT, to confirm):

  | Brick | Plan | Resources | €/month |
  |---|---|---|---|
  | Symfony (PHP) | nano / XS / S | 1 vCPU 582 MB / 1 vCPU 1.1 GB / 2 vCPU 2 GB | 6.08 / 16.22 / 32.44 |
  | MySQL | xxs_sml / xxs_big / xs_tny | 512 MB RAM, 512 MB db / 512 MB, 2 GB / 1 GB, 2 GB | 5.07 / 6.89 / 15.21 |
  | FS Bucket | | first 100 MB free | 1.65 per GB |
  | Cellar (S3) | | storage | ≈ 0.02 per GB |
  | MailPace | | 1,000 / 10,000 emails a month | 4 / 10 |

  Billing by the second, free credits on sign-up, MySQL backed up nightly
  and kept 7 days. With the layered storage the server holds metadata and
  small layers: **about €15–20 a month at launch, €35–45 around 1,000
  users**, plus a domain. Signing costs nothing at first: Windows through
  SignPath Foundation, macOS unsigned until people use it, then $99 a
  year.
- The real cost is time: a privacy policy, account deletion on request,
  moderation of public catalogs and patches, abuse (a "label" patch that is
  only spam).

## The interfaces: mockups

Made by Joel in Claude's artifact design from the terminal's design
system (tokyo-night); they set the **graphic direction**, the details are
adjusted at integration.

**The desktop app — decided: direction B** (home, artist card, listening).
A top bar on every screen (listening, home, my catalog, patches, the
comfort dial with its word, from "only what I know" to "wide open").
Listening shows the track playing with its cover, its reason and the link
behind it, and its gestures as buttons; the **route** — seed, played, now,
next, fork point — each stop with its reason and its source (a written
link, a patch, or "guessed, not written yet: make it a link"); the three
branches as chains of artists with their reason and tracks. The artist
card marks every piece with its origin: `[reference]`, `[me]`, `[patch]`,
`[learned]`. Shortcuts behind space, as in the terminal.

- **Decided**: at a fork point the interface says "*forkstify chooses one
  if you don't*" and names none — `⏎` keeps drawing at random among the
  branches shown, the engine is unchanged.
- At integration, against [keybindings.md](../keybindings.md): `?` is `ta`;
  `tt` is gone while listening
  ([0018](../decisions/0018-one-gesture-for-taste.md)); `ae` is wired; `e`
  takes a count.

**Second round, 2026-12-01 — decided (Joel): listening "Mix 5", artist
card "C"**, and an album card.

- **Listening — Mix 5, the classic playlist.** The journey as a numbered
  list, as in any player: each row its reason, its album, its plays, a ✕
  to take it out (`RemoveQueued`); a header with the track count, where
  one is, what is still to play, the forks so far and the artists
  traversed; the **horizon** — "nothing drawn beyond: choose a branch to go
  on" — and the branches **added at the end of the journey**, never
  cutting a track (`Fork`, `EndOfBranch`); the gaps with "write its card"
  (`GenerateGap`). It says "*choose one, or forkstify will when the fork
  comes*", naming no branch.
- **Artist card — C, side by side with a wall of covers.** Tags,
  description, "start a journey from here", the top tracks with their
  album; the discography as a wall of covers, newest first, each saying
  what the engine draws from it. Its links in **three groups**:
  - **"guessed for you"** — kept as a link (in the card) or as a
    connection (only yours), or dismissed. This is **`aS`** today, the
    agent's suggestions, which already offer exactly those two ways out;
  - **"links"** — the card's, shared with everyone; one's own changes are
    **marked as personal, hence proposable** — and nothing is proposed
    from here;
  - **"my connections"** — only yours, in the learned layer (`ac`).
- **Album card.** What the engine draws from it (tops, liked, the long
  tail as comfort opens), the tracks in album order with their state and
  plays, "more from" the artist, "start a journey from this album"
  (`StartAlbum`).
- **Decided**: proposing to the reference stays **one gesture for
  everything**, from a dedicated screen — the app's counterpart of `Cd`
  then `Cp`, the website's "my catalog" — **to design**. The card only
  shows what is personal.
- **Decided** (Joel, 2026-12-04): **"my catalog" is a list** — mockup
  "My catalog A · list", of three directions (list, wall, by
  familiarity; the connections map a bonus). Every card in a row: its
  cover, name and tags, familiarity, the artists it is tied to as ringed
  covers (blue for a link of the card, green for a connection of one's
  own), when it last played, "added by you" / "edited by you", and the
  heart. Search by artist or tag; show all, liked, never played, changed
  by me; sorted a–z, by familiarity, by last played. **Done** the same
  day. The catalog's gestures (diff, propose, update) are **still to
  design** on that screen.
- **Decided** (Joel, 2026-12-04): **an artist without a card opens as a
  preview** — its card drafted as it would be written, nothing written;
  its tracks to listen to, who points at it; then "keep this card" (that
  very draft), "keep it and start a journey", or "not interested" (the
  ban: never offered, gaps included, never played; taken back from the
  preview). **Done** the same day, then (Joel, the same day) opened from the
  home's collection and search and from the branches' gaps too, instead
  of making the card at once. The terminal's `fg<n>` and the app's `f<n>`
  on a gap still make it at once: a key means "take it".
- **Decided** (Joel, 2026-12-04): **"my connections", the map** — mockup
  "My catalog · connections map": every card a disc (bigger the more
  familiar, ringed when liked), the card's links in blue, one's own
  connections dashed in green, show all / links / my connections, and a
  side panel for the artist picked. Beyond the mockup, Joel asked that
  the artists **can be moved**, the map **zooms**, **links are written on
  the map**, and **a line clicked tells the tie** (its type, closeness,
  sentence, the card it is written in). **Done** the same day. Choices
  made at integration, to confirm: where the artists stand is kept on
  the machine, per profile (the page's storage), never in the catalog;
  the first layout is a force layout, saved at once so the map stays put;
  `audience` lines are left out, as the vectors leave them out (0026);
  a link is drawn with shift held, from one artist to the other, or with
  "connect to another artist".
- **Direction** (2026-12-11): **no "show: mine" filter on the map**.
  Joel's doubt: a link of the shared catalog weighs on the branches as
  much as one I drew, and one I did not draw is not one I disagree with;
  yet seeing the links I set may be worth something. Removed for now —
  reversible —, mine still counted in the header ("N of them yours") and
  marked "yours" in the panel. **To settle**: whether "the links I set"
  deserves a view of its own (in "my catalog"'s *changed by me*, rather
  than a filter that hides what plays).
- **Decided** (Joel, 2026-12-01): "guessed for you" has **two sources**.
  For everyone, the vector neighbours not yet linked, which the engine
  already computes; **for those who have an AI, it can be plugged in**, as
  `aS` calls Claude Code today. **Decided** (Joel, 2026-12-02): in the app
  too, as `aS` does, **when an AI account is linked** — Claude Code on the
  machine first. **Decided** (Joel, 2026-12-02): **on demand only**, as
  `aS` — a button on the card, never a call when a card is shown, so as
  not to spend the listener's tokens. **Done** the same day for Claude
  Code: found on the `PATH`, no setting while it is the only agent.
- **Decided** (Joel, 2026-12-02): on the card, "guessed for you" comes
  **after** the links and the connections.
- At integration: a `Link` command (a link written in a card, as `aS`'s
  "card link" does), and a query for the guesses. **Done in 3.3b**
  (2026-12-02): `Link`, `Unlink`, `Decline`; the guesses come with the
  artist card's reply (five at most).
- **Direction** (3.3b, uncontradicted): **undo on the card is the inverse
  command** of the last change — written and committed like any edit, the
  history keeping both — rather than a reverted commit; one level, the
  last change only. A dismissal is not undone (a guess dismissed is a
  choice, and `learned` has no "undecline" yet); an `audience` line
  confirmed is not either (the app never writes `audience`).

**Listening retyped, 2026-12-17 — decided (Joel):** the mockup
"Listening · chosen type: mono for song titles, the right column and
small titles; Work Sans for the rest". A sans replaces Inter as the
prose font, everywhere, "a bit more sober than mono everywhere" — Roboto
rather than the mockup's Work Sans, tried and not liked; the
layout is "bottom A" — the branches under the horizon, written like the
journey's rows, each group's name and reason in a right column. Done
in the app the same day (`docs/progress.md`).

**An artist's links as a small map, 2026-12-17 — decided (Joel):** the
mockup "Artist card · links as a small map, detail on demand" replaces
the list of links on the card, the list a click away (map / list).
Covers stand in for the portraits forkstify does not have. **To
settle**: whether a card with many links (thirty and more) needs the
ring cut — only the strongest, the rest in the list —, once seen on a
real catalog.

### A new look: Signal (2026-12-19)

Joel redrew the app (canvas pages "New look" and "App · Signal").
"New look" tried three directions on the listening screen — A
*Sleeve*, B *Signal*, C *Poster*, only the logo kept — then pushed
**Signal** into a component library in four boards (foundations and
controls; music pieces; surfaces and messages; the connections map).
"App · Signal" redraws every screen as the app is used today: home,
listening, catalog, albums, album, artist card, map (and an artist
selected), patches, a patch looked inside, settings (profile, setup,
engine), the top bar with search and history open.

- **Decided** (Joel, 2026-12-19): **the app takes Signal.** It leaves
  the terminal's palette: the app no longer borrows tokyo-night, it has
  colours of its own. The rule "a role, never a hex in a component"
  stays — the roles change.
- **The tokens**, the same in every board:
  - ground `#080A12`, panel `#0F1220`, two soft halos behind (violet
    `#1B1550` top right, green `#06302A` left); surfaces are white
    veils over the ground (3.5 %, 7 %, 11 %), never a new grey; lines
    white 9 % and 18 %;
  - ink `#EEF1FF`, quiet `#8C93B8`, faint `#5C6388` (disabled only);
  - roles, one colour one meaning, each with a 14 % tint for chips and
    selected rows: **playing** mint `#3DF2B0`, **branch** violet
    `#A78BFF`, **catalog** blue `#5AA9FF`, **yours** yellow `#FFC857`,
    **comfort** cyan `#5CE1E6`, **danger** `#FF5C7A`;
  - two gradients: mint → violet is **the journey** (progress, the
    play button, the active tab); violet → blue `#6C8CFF` the **main
    action** that is not music;
  - radii 8 (covers, small pieces), 16 (cards), 28 (big panels,
    dialogs), pill for everything pressed; coloured light is a state,
    never decoration;
  - type: **Sora** for titles, artists and tracks (700 · 44 display,
    700 · 24 title, 600 · 16 name), **Inter** for text (400 · 15, meta
    13, label 12 caps), tabular figures; **JetBrains Mono** only for
    the logo and keys.
- **Rules carried by the boards** (to keep at integration): one main
  action per screen, mint for what starts the music; the play button
  hollow with a mint halo at rest, filled with the journey's gradient
  and breathing while it plays (56 player, 40 bands, 32 rows); a role
  chip is tinted, an outline is for neutral tags and filters; what
  comes from a patch is dashed blue everywhere; the comfort zone is
  six round stops; the journey line is mint behind, violet ahead,
  dashed where nothing is chosen; a link's stroke says who says so
  (shared solid blue, yours solid yellow, to confirm grey dashes,
  suggestion violet dots, patch long blue dashes), its thickness the
  closeness; artists round, albums square; dialogs on a dark veil,
  main action left, removal alone on the right and outlined; short
  messages bottom centre, one at a time, with a way back; notices
  blue informs, yellow asks, red is broken; the player a floating
  glass bar.
- **It replaces**: the type of 2026-12-17 (Roboto for prose, mono for
  song titles and the right column) — mono is now the logo's and the
  keys' alone; the tokyo-night palette of the app. The boards draw
  the app only: the terminal and the bar widget are not touched.
- **Decided** (Joel, 2026-12-19): **Sora, Inter and JetBrains Mono
  ship with the app** (SIL OFL, offline), Roboto goes; **no light
  version**; the tokens first, then the shared pieces, then screen by
  screen, listening first.
- **Done** (2026-12-19): the tokens (`app/ui/src/styles/tokens.css`):
  Signal's names (`--bg`, `--veil-*`, `--ink-*`, `--role-*` and their
  `-tint`, `--grad-journey`, `--grad-action`, `--radius-*`,
  `--font-display` / `--font-text` / `--font-mono`, `--size-*`), and the
  names the screens still use pointed at Signal's values
  (`--text-bright` the ink, `--role-edit` the yellow of *yours*,
  `--role-vector` the comfort's cyan…), to go as each screen is
  redrawn.
- **Done** (2026-12-19): the shared pieces, `app/ui/src/styles/pieces.css`
  — global classes prefixed `sg-` so they never meet a component's own:
  buttons (`sg-btn`, `-main` violet to blue, `-go` mint for what starts
  the music, `-quiet`, `-danger` outlined, `-s`; `aria-busy` spins;
  `.btn` the old name), round icon buttons (`sg-ico`, `-s`), the play
  button (`sg-play`, `-m`, `-s`, `.on` filled and breathing), chips
  (`sg-chip` and one per role, `-patch` dashed), `sg-count`, `sg-key`,
  fields (`sg-field`, `-pill`), segments, a toggle, tabs, progress, the
  words (`sg-kick`, `sg-name`, `sg-title`, `sg-display`), pop-overs, a
  tip, a scrim and a dialog. Worn by the top bar (pill tabs underlined
  by the journey's gradient, the search a pill field, round tools, the
  comfort zone's six stops), the search's and the history's pop-overs,
  the one-line player (a floating glass bar, the small play button),
  the notices, the shortcuts' dialog, the settings' tabs, the gauge and
  the covers. **One departure**: the notices move from the bottom-right
  corner to the bottom centre, as Signal's short messages, still
  several at a time.
- **Done** (2026-12-19): **listening** in Signal, as the board
  "Listening" — the hero (the 200 cover, the kick in mint, the title
  48 in Sora lit by the journey's gradient, the artist 20, the
  progress in the gradient, the big play button breathing, the
  gestures as small round buttons), then the journey in one glass
  panel: rounded rows, the one playing tinted mint with three moving
  bars, the album and the plays quiet; one rail on the right for every
  note and every branch (mint up to what plays, violet after), the
  branches' rail dashed with their round number, "take this branch" a
  small button, the actions under a line. Kept from today's screen,
  absent from the board: repeat and `+1` among the gestures, the
  queue's × and arrows, the artists without a card as dashed chips,
  "tracks per branch". The board's "this branch is next" has no
  counterpart: taking a branch queues it at once.
- **Done** (2026-12-19): **the home** in Signal, as the board "Home" —
  the journey to resume as a quiet band (its cover 64, a branch chip
  for the fork, `r`, the middle play button, the journey's gradient as
  its progress), "where do we start?" 48 in Sora, the five doors as
  big covers (20 px corners, a violet ring under the pointer) under a
  round number and their kind in violet, the first door's "start here"
  the screen's main action; then "or find your own way in" beside the
  map in a rounded frame on a dotted ground. A cover not known shows
  the name's initials on one of six gradients, always the same for a
  name (`lib/placeholder.ts`, `Cover`'s `name`; `round` for an artist).
  The board's "*start*" in the gradient is left out: the sentence is
  translated whole.
- **Done** (2026-12-19): **the map** in Signal, as the boards "Map" and
  "Map, an artist selected", and the home's map with it — the title 48
  in Sora, "find an artist" a pill field; the filters in one glass bar
  that doubles as the legend (states as chips with their count, "around"
  and "known at least" as round stops, "few links" as chips); the map on
  a dotted ground in a rounded frame; artists round, ringed in blue,
  their initials when no cover, mint when liked, dashed cyan to
  discover, dashed grey and struck excluded, a white ring when picked,
  growing under the pointer, the wheel's pass in the journey's light;
  the labels in Sora on the ground, no box; the links blue, yours
  yellow, their thickness the closeness (1 to 5), glowing when lit;
  zoom and buttons on glass. The panel beside it a glass card: the
  artist round, the familiarity in mint, "start a journey" the mint
  action, "exclude" outlined red; the links as rows, *yours* a yellow
  chip, the others their gauge; the gestures with their keys. The
  board's "familiarity at least" bar stays six stops (the filter takes
  0 to 5); the suggestion, to-confirm and patch strokes wait for the
  map to draw those links.
- **Done** (2026-12-19): **my catalog** and **my albums** in Signal, as
  the boards "Catalog" and "Albums" — the title 48 in Sora, the search a
  pill field, the filters as chips, the three states a segmented control
  with their counts; the list in a glass panel, rows rounded with a
  hairline between them, the column titles small and spaced (still
  sorting on a click); artists round with their initials when no cover,
  albums square; familiarity and "listened whole" in mint; the artists
  an artist is tied to stacked round, yours ringed yellow; each row ends
  on a small play button — on the catalog it starts a journey from the
  artist (new there, as on the board), on the albums the album whole.
  The list, its rows and the tick box became shared pieces (`sg-list`,
  `sg-lr`, `sg-box`), with the page title (`sg-h1`). Kept from before,
  where the boards say less: the three states one at a time rather
  than among the "only" chips, the albums' artist in its own sortable
  column, the catalog's heart a mark (an artist has no like to give), the
  making-a-patch and proposing bars, now a glass bar held at the
  bottom.
- **Done** (2026-12-19): **the album card** and **the artist card** in
  Signal, as the boards "Album" and "Artist" — the album's cover at 220,
  its kind and year as a kicker, the title 48, the artist in blue, "listen
  to the album, then more albums" the mint action; what the engine draws
  from it on a glass card with mint and faint dots; the tracks and the
  artist's other records side by side on glass, the tracks as rows, the
  gestures as small round icons (the journey's arrow violet). The
  artist's name lit by the journey's gradient, its tags as chips, its
  MusicBrainz and Spotify links blue, "start a journey from here" the
  violet action, the top tracks on glass beside; the links' small map on
  the big map's rules (dotted ground, rings and strokes by who says so,
  the thickness the strength, the artist at the centre in the playing
  halo, the others faded when one is picked), the link picked on a soft
  card edged in its colour; the list view's rows edged the same way.
  Release tiles fill their column. Done with them: the artist not kept
  yet (its preview, "not in your catalog yet" a dashed yellow pill), and
  the three dialogs they open — a link, who the artist is, a release's
  Spotify album — as Signal dialogs (the strength as five round stops,
  the reasons as yellow chips). Kept, where the boards say less: the ♪
  to make a track a top, "never again" on each track, the guessed and
  proposed links in the list view.
- **Done** (2026-12-19): **the patches** in Signal, as the boards
  "Patches" and "Patch" — the page's words on the left, "add a patch
  from its address" and "my patches" on glass on the right; the applied
  ones in order on a glass band, the order a violet numbered ring;
  forkstify's patches as rows in a glass list (name in Sora 20, its kind
  a blue chip) or as cards in the grid. A patch inside: its words on the
  left, the comparison on glass on the right as coloured chips (links
  added mint, proximities changed yellow, removed red, yours staying
  yellow in dashes), "apply this patch" the violet action; the artists
  beside the links, the map on the map's rules — new artists ringed
  twice, as the board's "double ring = new for you"; the proximities as
  gauges. Making a patch: its words left, the form on glass right, the
  links to tick as rows. Departures: no row of covers in the list (a
  patch row carries no covers: its initials on a tint stand in); a link
  of yours that stays is yellow dotted, not the board's red, red being
  what the patch removes.
- **Done** (2026-12-19): **the settings** in Signal, as the boards
  "Settings · Profile", "Setup" and "Engine" — the three tabs under a
  kicker; the profile and setup pages as one column of glass panels
  (a state a lit dot, a step done a mint ring with its check, the step
  still to do a violet action); the engine's sections as glass panels,
  its bars small rounded segments, violet when set, yellow when changed
  from the default, a dot under the default, − and + round buttons, the
  drawings in the roles' colours, "apply" in a glass bar held at the
  bottom. The assistant a step reopens (`Setup.svelte`) restyled too:
  the glass rail of steps, the current one violet. Kept beyond the
  boards: the profiles and the folders panels on the profile page.
- **Decided** (Joel, 2026-12-19): on the artist card's small map, an
  artist clicked opens its link's dialog at once — no block under the
  map any more. The dialog says what the link is (its type, towards
  whom — a click opens that card —, its note) and carries the block's
  other actions beside "save it": the shared catalog's link again,
  remove, or dismiss for a suggestion. The list view's edit opens the
  same dialog.
- **Done** (2026-12-19): **listening to a patch** (0073) — "listen to it"
  under the patch's description inside a patch (Joel, 2026-12-19), a play button on each row of
  the patches page (the applied ones and forkstify's); the listening
  screen's head carries the frame as a dashed patch chip ("in *name*",
  its cross leaving the frame) and "apply this patch" while it is heard
  before; a track by an artist outside the patch is marked "outside the
  patch" in the journey and in the branches, its tooltip naming the
  artist it is tied to (the one before it). The three numbers on the
  engine page, a section "listening to a patch".
- **Done** (2026-12-19): **the map, closer to the board "Signal 4"** —
  the artist on air in the journey's gradient, breathing; a link laid
  by an applied patch in long blue dashes (`Edge.patch`); a line's kind
  on it, in a pill, under the pointer or clicked; "showing *n* artists
  of *m* · show everything" at the end of the filter bar; the legend
  and the gestures folded behind a "?" on the map; the search on the
  map top left, a tip bottom left, on glass; "centre here" on the
  artist picked; five sizes (28, 38, 48, 64, 88 by familiarity), the
  cover from 48, the initials below. Left for later, to decide one by
  one: the rings carrying the origin (liked would move to a heart), the
  counted bubbles far away, the navigator, a switch per link origin,
  the journey drawn on the map, the list view. `audience` stays off the
  map (0026), so its grey dashes are not drawn.
- **Decided** (Joel, 2026-12-19): **the journey on the map, then the
  counted bubbles**, together. The map's centre is the artist on air,
  else the one picked; the "around" stops become how far from it the
  artists stay unfolded (no more fading); beyond, they fold into
  bubbles grouped by the artist they are reached through, drawn amid
  their members with a thin line to it, opened on a click. The
  journey's artists are never folded.
- **Done** (2026-12-19): **the journey on the map** — a bent gradient
  line through the last ten artists played (the older, the fainter),
  the queue in mint dashes, the branches on offer in violet dots from
  the queue's end, each numbered on its first step (a click takes it, as
  on the listening screen); "the journey" a switch in the filter bar,
  on by default, kept; its artists stay on the map whatever the
  filters; the map opens on what plays. Not drawn for a journey by
  album.
- **Done** (2026-12-19): **the counted bubbles** — with a centre (the
  artist picked, else the one on air; none on the home), what lies
  further than "around" steps from it and from the journey's artists
  folds into a bubble "+n", one per artist it is reached through at
  "around" steps ("12 more artists beyond Portishead"), drawn amid its
  members with a thin dotted line to that artist; those tied to nothing
  unfolded fold by group of their own. A click opens a bubble and fits
  the view on it, the centre kept in sight; moving the centre closes
  them again. The picked artist, the one on air and the journey's are
  never folded. With a centre, a click no longer fades the rest (the
  bubbles do that work), hovering still lights; the count reads
  "showing *n* artists (+*m* in bubbles) of *k*"; "back to what plays"
  in the panel of an artist picked while something plays.
- **Done** (2026-12-19, Joel: lighter from the start): **folded from the
  start** — with no centre, the map folds from the artists known best
  (familiarity 4 and 5 on the map, else the ten most familiar) and the
  journey's; the home's map stays unfolded (0061: weighed, not
  filtered). Lighter to draw too: a pan re-renders no node (they read
  the zoom alone), the wheel zooms once a frame, a folded artist and its
  lines are not drawn at all; the first framing takes the bubbles in.
- **Trying** (Joel, 2026-12-19): **the links hidden by default** — only
  those of the artist under the pointer or picked are drawn (and the
  tie clicked); "every link" in the filter bar draws them all, kept.
  The artists always above the bubbles. Folded a little more: with no
  centre, from the familiarity 5 only, else the eight most familiar.
- **Done** (2026-12-19): **"while it loads"** (Signal 3) — a shared
  `Skeleton` (`sg-sk` in the pieces): rows that keep their shape, a slow
  shimmer (none under reduced motion), what is read said below and to a
  screen reader, a count and a bar when one is known; on my catalog,
  my albums and the patches.
- **Done** (2026-12-19): **"a dialog"** (Signal 3) — a shared `Dialog`:
  the dark veil, the largest radius, a head (a cover when there is one,
  the title and what it is to, a chip saying where the thing comes
  from, a quiet close), the fields under small labels (`sg-fld`,
  `sg-label`, `sg-in`, a select with its chevron), the foot with the
  main action on the left, "cancel" quiet beside it and a removal alone
  on the right, a hint under it; Escape and the veil close it. The link
  dialog takes it whole: the other artist's cover and name, "linked to
  …", the chip (yours, shared catalog, suggestion, guessed, to confirm,
  from a patch), the kind as a select, "how close" as five steps with
  "3 / 5", "keep this link", dismiss and remove in red on the right;
  the note and "open its card" under the head. The ids and the Spotify
  album dialogs take it too.
- **Done** (2026-12-19, the board updated by Joel): **the link dialog
  as Signal 3 now draws it** — no more "how it will read at a fork";
  "tied to …" under the name; where the link comes from in one sentence
  edged by a dashed line, the note and "open its card" with it; the
  kinds always shown as chips, "just tied" first (none chosen); "how
  close" a bar with "2 / 5 a little" beside it; the buttons by origin —
  "keep this link" and "dismiss" for a guess, a suggestion or a link to
  confirm, "save my version" and "remove for me" for a shared link —,
  and what keeping it does under them ("Your version is not sent to the
  shared catalog."). The chips: "to confirm" dashed, "shared link" in
  the catalog's blue.
- **Done** (2026-12-19, board "Listening, nothing playing"): **the
  listening screen with nothing on air** — a play button at rest,
  "nothing is playing *yet*", what a journey is in one sentence, three
  ways in (a door on the home, "let forkstify choose" — one artist
  drawn by the home map's weights —, "or type a name /" which focuses
  the search); the journey to pick up as on the home; "start again
  from", the last three artists a journey started from, with when and
  how many tracks it played through; "what will appear here", a seed,
  a branch and a fork drawn as ghosts. The starts are a local list,
  `starts.json` in the profile's state directory (ten kept, one per
  artist, an excluded artist or one without a card left out), given
  with the home's reply (`Home.recent`): what a computer did is not
  catalog material. A command the binary cannot take (a dev binary
  older than its page) now says so as a failure instead of nothing.
- **Done** (2026-12-19): **the discographies fetched behind no longer
  stack notices.** A branch shown asked MusicBrainz for every artist
  without a discography at once; each harvest paused on its own, so
  they all called together, MusicBrainz turned them away, and each
  result — committed or failed — left a notice, the failures staying
  until closed. Now every MusicBrainz call of the app goes through one
  gate, a pause apart, whatever thread asks; a harvest asked behind the
  listener's back starts only when no other is under way (the next need
  asks again) and ends in silence, success or failure; one asked by the
  listener still says how it went. In the corner, a message of the same
  kind replaces the one shown instead of stacking (the history keeps
  them all).
- **Done** (2026-12-19, board "Home, lighter: the map first"): **the
  home, the map first** — the resume band slimmer; "where do we
  *start*?" with "type a name /" and "let forkstify choose" beside it;
  then the map, 540 px high: the eight most familiar artists drawn and
  named (the likeliest at this comfort breaking ties, the one picked or
  drawn added), every other one a dot — bigger from familiarity 3,
  green when liked, its name on hover —, the search top left, the hint
  bottom left, the zoom bottom right, the artist picked or drawn as a
  card over the map's top right; then "or take a door", the five doors
  as compact cards (a round cover, the reason numbered, the name, why),
  a click starting the journey. The side column beside the map is gone. The
  map opens on the artists it names, centred on them, three zoom steps
  closer than the whole map (Joel, the same
  day); "whole map" shows it all.
- **Decided** (Joel, 2026-12-19): **a new journey brings the listening
  screen to the front**, from wherever it began — a door, the map, the
  search, a card, an album, a patch, "resume", a preview kept to be
  played. Done in one place, where the page sends its commands
  (`frontier.ts`), so a new way in cannot forget it.
- **Direction** (proposed 2026-12-19 by the design agent, Joel's call
  to come): background work as a state, not as events — the history
  icon turning while something is fetched, one aggregated line in its
  panel ("discographies: 7 of 11 · 4 waiting for MusicBrainz"), the red
  badge only for what needs a gesture; "waiting" rather than "failed"
  while the app retries by itself; a discreet mark on a track whose
  artist is drawn from its tops only for now; at most two notices
  shown, never a lasting one without an action; the history worded in
  sentences.
- **Dropped** (Joel, 2026-12-19, after use): **the counted bubbles** —
  they brought nothing; the map draws every artist its filters keep, as
  before. **The links on a click only**: none is drawn until an artist
  is clicked (its ties then, lit), hovering no longer draws nor lights
  anything; "every link" still draws them all.
- **Done** (2026-12-19, the board redone by Joel): **the map's filter
  bar, lighter** — one line of quiet chips: the three states with the
  mark each has on the map (a mint dot, a dashed blue ring, a struck
  circle), on a soft tint when on; "links" and "few links" folded into
  one chip showing their value, unrolled sideways on a click, folded by
  the arrow, violet when set; "links" now hidden / all / shared / yours
  / patches, each with its stroke (to confirm and suggestions stay off
  the map); "around" 1–2–3; "familiarity" a five-step bar, "all" or
  "3 and more"; "the journey"; "*n* of *m* artists shown" at the end.
  Then (Joel, the same day): a folded group unrolls on a line of its
  own under the bar, not sideways — the chip stays in place, violet
  while open, a second click or the cross folds it.

### Getting started (2026-12-05)

Mockups "Getting started" (page `setup` of the canvas, 2026-12-04/05),
from a brief on the whole path — download, profile, sound, library
access, catalog store ([0037](../decisions/0037-two-catalog-stores-git-or-the-service.md)),
library, playlists, comfort, coverage, ready — with its failure states
(phone not seeing forkstify, not Premium, Spotify silent, access declined,
session lost, coverage stopped) and a 900 px window. Two directions: A, a
step-by-step assistant; B, one page of blocks done in any order.

- **Decided** (Joel, 2026-12-05): **A for the first launch, B to come
  back to it later** — from the settings, every step redone on its own.
- **Built**: the frame, the welcome, the sound (3: the phone, or the
  browser through librespot's client), reading the library (4), the
  catalog (5), ready (2026-12-05); the import (6), the playlists (7), the
  comfort zone (8), the coverage (9) (2026-12-06).
- **Built** (2026-12-06): page B, a **setup** screen in the header —
  each step's action opens that step alone (the assistant's screen),
  rather than the mockup's inline block; the comfort zone and new cards
  reach the open session, the sound, the import and the playlists at
  the next launch.
- **To settle**: changing where the catalog lives from the app (page B
  shows it only). And whether the setup screen stays in the header's
  nav or goes under a settings screen when there is one.
- **At integration**, three departures from the mockups: a stopped
  import keeps nothing (the harvest writes at the end — "picks up where
  it stopped" would need it to write as it goes); the comfort zone's
  words are the app's (`exploration … cocoon`); "you can do it later
  from settings" says "from setup, in the header".
- **To settle**: a Free account. librespot exits the process when the
  session learns the account is not Premium, so the sound step cannot
  show the mockup's "This account is on Spotify Free"; the library step
  shows it (`/me`'s `product`). A way out: open the sound's session in a
  child process, or check `/me` first with the sound's token.

### The player while scrolling, and on the other screens

Joel, 2026-12-02: the header sticks (**done**); the player should stay in
sight too — reduced when listening scrolls — and be there on the other
screens, with a way back to listening; top or bottom, his question.

**Recommendation: on top, glued under the header**, one sticky block.
On listening the full player sits there already: scrolling, it shrinks
in place into a one-line bar (small cover, title · artist, needle as a
thin line, previous / pause / next, like); on home, the cards and the
album, that same bar is there from the start, the title a link back to
listening. One object in one place: it never jumps from top to bottom
between screens. And the bottom is taken by the notices' footer — two
bars would stack there. Against it: the convention of streaming players
(Spotify, Apple Music) is a bar at the bottom, and a top block eats more
height on a small window — the bar is one line, about 56 px.

**Decided** (Joel, 2026-12-02: "ok allons-y"): on top. **Done** the same
day: `MiniPlayer` in the sticky block with the header; on listening it
lies over the page once less than a third of the full player shows under
the header (an `IntersectionObserver`), its title scrolling back up; on
the other screens it is in the flow, with "↩ listening".

### AI suggestions: the ways in

Checked on 2026-12-02 in the vendors' documentation. Three ways, the same
contract for each — the prompt in, a JSON schema, the answer out, no tool:

1. **An agent on the command line, signed in with the subscription.**
   Claude Code (`claude -p --json-schema`, what `aS` calls); OpenAI's
   Codex CLI, which signs in with a ChatGPT account and then draws on the
   plan's included credits, `codex exec --output-schema`; Gemini CLI,
   free with a personal Google account (its plain JSON output is only
   documented in forks — to check against `gemini --help`). The app looks
   for them on the `PATH`; the user picks one; the app holds no credential.
2. **Copy and paste, for any chat** (ChatGPT, Le Chat, Claude on the
   web…): the app shows the prompt to copy, the user pastes the answer
   back, the app reads the JSON. No install, no key, any subscription —
   one more gesture.
3. **An API key brought by the user**: billed per call, apart from the
   subscription — a ChatGPT plan gives no API access. Later, if asked.

Recommendation: 1 then 2 — 1 is `aS` with a choice of command, 2 covers
everyone else at the cost of a copy and a paste.
**Decided** (Joel, 2026-12-02): way 1 first, Claude Code to begin with
(done). **To settle**: whether 2 follows, and Codex or Gemini besides
Claude — a setting saying which agent is linked comes with the second.

**The website — direction**: landing, profile (person and label, desktop
and phone), artist page, patch page, explore, download, dashboard, my
catalog. Notable:

- **Connections are walked, not drawn**: on a profile, you start from an
  artist and follow the links one step at a time, each with its type,
  proximity, note and origin — like taking branches. Readable, and it fits
  a phone. A graph remains only on the patch page, to show what a patch
  would change.
- The patch page compares the patch with **my** catalog before applying:
  cards and links added, links removed, proximities changed — and a link I
  wrote myself that the patch removes stays.
- The dashboard shows the sync of each computer, what changed in my
  catalog in plain words — including "*the shared catalog moved this from 3
  to 4; yours stays at 3*" — and the patches' updates, followed or pinned.
- My catalog lists my added and edited cards, edits a card in the browser,
  and follows my proposals to the shared catalog (pending, in discussion,
  accepted).
- The guardrail and the Spotify constraints are on screen: "*nothing is for
  sale*", "*this site never plays a journey*", Spotify Premium said
  upfront, cover art and "content from Spotify" on every embed.

At integration:

- "*Your own copy of the shared catalog*" predates the layers: rather
  "*your own catalog, built on the shared one*".
- "*Clone it somewhere else*" is git vocabulary, which the website never
  uses: "*download your catalog, or keep a copy elsewhere*".
- The profile embeds are artist (or album) embeds, not track embeds.
- "*Most played artists*" as the entry to a profile's connections needs a
  fallback when the owner does not share what they play.
- Still to mock up: my patches, privacy, account, join, about.

## Before building: blind spots and a sequence

A review on 2026-11-29 of what nothing above covers yet. Each item is **to
settle**; the sequence at the end is a **direction**.

**Blocking before anything goes public:**

1. **The name.** The Developer Policy says an app's name "*should not begin
   with "Spot" or be confusing in sound or spelling to Spotify*"
   ([policy](https://developer.spotify.com/policy/)). *Forkstify* — already
   provisional — sounds like a derivative of it. To settle before a domain
   and a public website; the [Design & Branding
   Guidelines](https://developer.spotify.com/documentation/design), which
   are authoritative, were not read.
2. ~~**The catalog's licence.**~~ Settled on 2026-11-29: **CC0**
   ([0031](../decisions/0031-the-catalog-is-cc0.md)). Was: the reference catalog had no `LICENSE`. The
   service will receive everyone's cards, link notes and patches: under
   which licence? Without one, "a free base you can take with you" has no
   legal footing. To choose (CC0 like MusicBrainz, or CC BY-SA) and to
   accept at sign-up.
3. **A host's obligations.** Hosting what users publish, in France, means
   legal notices (LCEN), a privacy policy and a record of processing
   (GDPR), a way to report content (the EU's DSA, lighter for small
   platforms but not nil), a data processing agreement with Clever Cloud.
4. **Receiving donations**: which platform (Liberapay, Open Collective,
   GitHub Sponsors), and in what frame.

**Gaps in the design:**

5. **The order of the work.** The desktop app can run **without the
   service**, in the autonomous git mode, as the terminal does — usable at
   home long before the service exists.
6. **Authentication between the app and the service**: how the app signs
   in, tokens and their renewal, email verification, a forgotten password.
7. **Synchronization** — the largest technical unknown: working offline,
   the same field edited on two computers, versions of the API.
8. **Migrating existing forks** into layers: an import that computes the
   difference with the reference.
9. **Updating the app.** Without automatic updates, old versions break
   against the service's API. Tauri's updater has its own signature, free,
   with our own key.
10. ~~**Deleting an account whose patches others apply**~~ — settled by
    [0067](../decisions/0067-patches.md): it stays frozen for them.
11. **Reviewing proposals to the reference**: who reads them, and from what
    volume more reviewers are needed.

**Risks to face:**

12. **The borrowed client ids.** Sound goes through librespot, which
    presents the official Spotify client's id; the Web API goes through
    ncspot's. If Spotify changes its protocol (librespot has broken
    before) or revokes that id, the whole product stops, for everyone. No
    fallback is planned, even a minimal one: a clear message, the catalog
    still readable.
13. **The phone.** Most people listen on their phone; the product plays on
    a computer only. `forkstify serve` makes a remote at home, not a
    player on the move. A limit of the audience, to assume explicitly.
14. **librespot was never tried on Windows or macOS.** A proof of concept
    — Tauri, librespot, Spotify Connect discovery, on the three systems —
    comes before extracting the core. The first technical risk.
15. **The workload.** A core, two interfaces, a service, a website, three
    systems, four languages — and a service, once open, is maintained
    continuously (security, backups, moderation).

**Direction — a sequence:**

0. ~~Fix the learned layer of today's product and choose the catalog's
   licence~~ — done on 2026-11-29
   ([0030](../decisions/0030-the-spotify-library-stays-on-the-machine.md),
   [0031](../decisions/0031-the-catalog-is-cc0.md)).
1. A proof of concept: Tauri and librespot on macOS and Windows, through
   the CI.
2. ~~Extract the core: an API (commands and state), profiles, structured
   reasons~~ — done on 2026-11-30
   ([0032](../decisions/0032-the-core-is-a-library-behind-commands.md),
   [0033](../decisions/0033-the-shape-of-the-core-frontier.md),
   [0034](../decisions/0034-profiles.md)).
3. The desktop app in autonomous mode, with git — for use at home.
4. The name; then the service and the website, with authentication,
   synchronization and the legal frame. **Changed on 2026-12-05**
   ([0038](../decisions/0038-the-service-symfony-in-the-repository.md)):
   the service now, with the getting-started path; the website and the
   name later.

## To settle

- ~~Library or daemon~~ — settled by
  [0032](../decisions/0032-the-core-is-a-library-behind-commands.md): a
  library driven only by serializable commands and events; the daemon later,
  as a transport in front of that frontier.
- **Closing the core, further** (level 1 done on 2026-11-30: no write
  outside the commands, the compiler checking it). Level 2: the
  accessors returning references become serializable views — what a
  daemon needs, to be done with it. Level 3: the discography modal's
  model (`explore.rs`) leaves the core for the interfaces.
- ~~The shape of the core's frontier~~ — settled by
  [0033](../decisions/0033-the-shape-of-the-core-frontier.md).
- Does the terminal version leave Linux? ratatui runs everywhere; nothing
  requires it.
- The sync protocol between the app and the service: edits, counters,
  working offline.
- ~~The patch format~~ — settled by
  [0067](../decisions/0067-patches.md). The decisions completing 0022.
- The Developer Terms' exact definition of "Spotify Content" (the reasoning
  above assumes an id obtained through MusicBrainz is not), and where a
  generated card's artist id comes from (MusicBrainz or a Spotify search).
- ~~**The learned layer of today's product**~~ — settled by
  [0030](../decisions/0030-the-spotify-library-stays-on-the-machine.md). Was: `learned/` also holds the
  harvest of the Spotify library (`library.toml`, playlists and liked
  counts; the `artistes-*.json` files, still named in French against
  [0024](../decisions/0024-everything-in-english.md)) and is pushed with
  the fork — so a public fork publishes it. Against "what you listen to is
  private" and likely against the Terms' IV.2 and IV.3: to fix in the
  current product, independently of the service.
- **Connecting the sound behind a firewall.** The phone's discovery needs
  an incoming TCP connection (port 57500 since 2026-11-29): Windows asks at
  first launch, a Linux with ufw needs a `sudo` command. For a non-geek
  audience: a ufw profile shipped with the package, or connecting the
  sound through the browser (librespot's OAuth, as Omarchy-Spotify does)
  instead of the phone.
- The words on screen for a non-geek audience: are *fork*, *branch*, *card*
  kept as they are — and their translation in each language's glossary.
- Multilingual catalog content (link notes, descriptions): not now.
- The hosting costs, checked against the prices of the moment.
- The number of macOS users that triggers the Developer ID.

## Sources (read 2026-11-27 to 2026-11-29)

- Spotify: [iFrame API reference](https://developer.spotify.com/documentation/embeds/references/iframe-api),
  [Embeds](https://developer.spotify.com/documentation/embeds),
  [Developer Terms](https://developer.spotify.com/terms),
  [Developer Policy](https://developer.spotify.com/policy); forum threads
  on [`play()` starting a preview](https://community.spotify.com/t5/Spotify-for-Developers/Spotify-iframe-API-play-resume-starts-preview-playback-while/td-p/7430703)
  and [autoplay](https://community.spotify.com/t5/Spotify-for-Developers/Embedded-player-won-t-autoplay-track/td-p/5616768).
- Clever Cloud: [pricing](https://www.clever.cloud/pricing/) and the
  public price API (`api.clever-cloud.com/v4/billing/price-system?zone_id=par`,
  `api.clever-cloud.com/v2/products/addonproviders`).
- Signing: [SignPath Foundation](https://signpath.org/),
  [Certum Open Source Code Signing](https://shop.certum.eu/open-source-code-signing-code.html),
  [Homebrew 6.0.0](https://brew.sh/2026/06/11/homebrew-6.0.0/),
  [Sequoia removes the Gatekeeper contextual-menu override](https://mjtsai.com/blog/2024/07/05/sequoia-removes-gatekeeper-contextual-menu-override).

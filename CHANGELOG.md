# What changed

What each version brings, for whoever uses forkstify. The working log —
why a thing was done, what was measured, what was left open — lives in
[`docs/progress.md`](docs/progress.md); this file only says what you would
notice.

Versions follow the release: a tag `v*` publishes the Linux binaries —
the desktop app and the terminal — that `omarchy/install.sh` and the Arch
package fetch, and **the section below
becomes that release's notes**. `bin/release` moves `## Unreleased` down to
the version it cuts, so this file cannot fall behind.

## Unreleased

### Added

- **Add a record forkstify leaves out.** Compilations and lives are not in
  an artist's discography; when one matters to you, "add a record" on the
  artist's page takes its MusicBrainz page, and it plays like any other.
  Asking MusicBrainz again keeps it.

### Changed

- **Liking a track no longer likes its artist.** The artist still joins
  your forkstify, and its own heart is yours to press. The artists that
  were liked only through a track you liked here lose their heart; the
  tracks keep theirs.

- **forkstify keeps the day you like an album and tie a link**, and your
  public profile shows the last ones first. Update every computer you
  use: an older version forgets those days.

- **Creating your library's cards fits on one screen.** How many are
  done and the time left at the top, what is being made in a window that
  scrolls on its own, a search among all the artists, and the buttons
  always in sight. The artists forkstify could not identify stand beside
  the list as they come: find one by hand or skip it without waiting for
  the end, on the first launch too.

- **An album shows the tracks Spotify does not play in your country**,
  greyed in their place, and says how many of its tracks play. They are
  skipped, as before.
- **The list of your albums shows the artist under each title**, besides
  its own column.

### Fixed

- **A journey plays its first track.** Started while something else was
  playing, it often skipped it, with an error, and went to the second.

- **No more card of a namesake.** An artist MusicBrainz does not link to
  Spotify is compared by its titles first; when they do not agree, it is
  listed for you to identify instead of getting somebody else's card.
- **No second card for an artist you already have** under another
  spelling.
- **Alerts no longer pile up.** One of each sort at a time, three at most;
  the rest is in the history. And an artist's page whose discography cannot
  be fetched says so once, in words, instead of asking again without end;
  its *fetch it again* button tries at once.

## 0.4.0 — 2026-12-27

### Changed

- **Every artist of your library gets a card.** The first launch and
  the setup page, when they create the missing cards, no longer stop at the
  thirty artists you play most: an artist you liked one track of has its
  card too, with its discography, and so its place on the map and in the
  branches. What could not be found is looked for again in the
  background.
- **MusicBrainz no longer answers "busy".** forkstify stopped calling its
  servers: it reads MusicBrainz's data from files on forkstify's hub,
  rebuilt every week, so a card and its discography come at once. A
  release or an artist just added to MusicBrainz therefore shows up at a
  later weekly build, *ask MusicBrainz again* included.
- **Artists named in another script show their Latin name.** *Молчат
  Дома* reads *Molchat Doma*, *ሙላቱ አስታጥቄ* reads *Mulatu Astatke* —
  in the app, the terminal and the widget —, the original under the name
  on the artist's card, and the search finds either. A card made from
  MusicBrainz takes its English (else French) name when it has one.
- **The map and "my catalog" open faster on a large catalog.** The map
  no longer works out again where every artist it already placed sits —
  only the newcomers move (2.3 s down to about 0.1 s on 1,764 cards);
  each artist's cover is looked up once for the list, and the rows off
  screen are left undrawn until you scroll to them.
- **A card made here comes from MusicBrainz alone.** forkstify no longer
  asks Deezer: a new artist's card holds its name, dates, origin,
  country and its MusicBrainz relations, without genres, top tracks or
  neighbours — those come later from the reference. Until then it plays
  the artist's top tracks on Spotify, read on your computer and kept
  there, and it can be proposed in the branches like any other.
- **"To discover" stays near what you listen to.** An artist is proposed
  to discover only when it is at most two links from an artist in your
  forkstify, or from the artist your journey started with. The rest of
  the shared catalog is never proposed, but you can still search for it,
  start from it and add it — so the shared catalog can grow without
  flooding your discoveries.

### Added

- **The artists forkstify could not identify, listed.** Under the
  coverage on the setup page, each with the reason: paste the link to its
  MusicBrainz page and its card is made, or set it aside if you want no
  card for it. The terminal lists their names with the `:generate`
  command to type.

- **Take an artist out of your forkstify.** An added artist's card shows
  a ticked *added* button: untick it and the artist goes back to *to
  discover* — even one from your Spotify library — and the card offers
  *add to my forkstify* again. A like puts it back.

- **The search knows 50,000 artists and their albums** at once: the
  best known of them and every artist of the shared catalog, downloaded
  once and refreshed weekly. An artist with no card shows under the
  cards, with what tells them from a namesake, and `+` makes their card
  from the right artist.

- **Add an artist from the search.** A `+` beside an artist in the
  results adds it to your forkstify; for an artist without a card, it
  makes the card, which adds it.

- **Choose the language on the first screen.** The first launch opens on
  English or French, in force at once.

### Fixed

- **"Various Artists" is no longer an artist of your library.** A liked
  compilation brought it in: it got a card of its own and one of the
  longest discographies to fetch.
- **The link dialog on an artist's card acts again.** Opened on a
  proposed, guessed or existing link, its *dismiss*, *remove for me*,
  *shared catalog's* and *open its card* did nothing; they work.

## 0.3.0 — 2026-12-22

### Fixed

- **`omarchy plugin add` works again.** The repository held three symbolic
  links (the hub's quality tools), which Omarchy's plugin validator
  refuses: they are gone.
- On the home, the button that starts a journey from the artist picked
  no longer spills out of its card when the name is long.

### Added

- **The Omarchy plugin installs the desktop app.** "Install" in the bar
  now puts the app in place, with its entry in the app launcher, and
  "Launch" opens it; each release carries the app beside the terminal.
  The terminal interface is `omarchy/install.sh --tui`.
- **The home's map opens as you zoom in.** Its dots turn into their
  artists, cover and name, as soon as there is room for the name around
  them, and go back to dots when you zoom out.
- **Ask MusicBrainz again**, on an artist's card: a release added there
  since comes into the discography and plays, the Spotify albums you
  pasted by hand stay.
- **Listening by album.** An album has its own heart, on its card. *My
  albums*, a new entry of the header, lists the albums you liked —
  how many times each was heard whole, when last — filtered, sorted, or
  one picked by forkstify. Start one and it plays whole, with three more
  albums shown from its start — the artist's other records and those of
  the artists tied to it, each with its reason —; forkstify picks one
  at the end if you don't. A journey by album stays by album; the album
  card still starts a journey by track too. With no album liked yet, the
  list offers the records you already play from start to finish, or
  else the artists you listen to the most and their records.
- **An album Spotify has under another title plays again.** On an
  artist's card, the releases forkstify could not find on Spotify now
  show after the others, greyed out, with *paste its Spotify link*:
  paste the album's link (or its id) and it is written into the
  artist's discography, saved, and the release plays — Miossec's
  *Baiser* is on Spotify only as its 25th anniversary edition. The
  album card's "more from" shows them too.
- **The app in French.** A profile page, first of the settings (the gear),
  chooses the language — English or French — at once, for this profile.
  The catalog's names, tags and words stay as they are written; the
  terminal stays in English.
- **A profile page**: the profile and its folders, your catalog's fork
  and the shared catalog, the sync's last word with *sync now*, what is
  yours, your Spotify device, and the other profiles to switch to
  (forkstify closes and opens again on the one you pick).
- **Propose your changes from "my catalog"**: turn on *changed by me*
  and every artist you changed is there, whatever its state, with what
  changed said in plain words — tags, a new artist, its discography —
  and opened as you would read it. Untick what is only
  your taste, add a word for whoever reviews it, and propose: one pull
  request with just what you chose (opened at once when GitHub's `gh`
  is connected, in your browser otherwise). Your links never go.
- **Top tracks are yours too.** The shared catalog's top tracks are
  where you start; the ones you add or take out stay in your forkstify,
  never proposed, and "back to the shared catalog's" on the artist's
  card forgets your changes. The tops you had changed in cards move
  into your own layer at the first launch of this version.
- **Links are yours.** A link now has a strength, from 1 to 5, and
  optionally how the two are linked and why, in a few words of your own
  (the ones you already used are suggested). Whatever you draw, change or
  remove stays in your forkstify and is never proposed; the shared
  catalog's links are where you start, and "back to the shared
  catalog's" forgets your change. Connections are gone: they are links
  now, and the card links you had changed move into your own layer the
  first time you launch this version (one commit in your catalog).

- **The connections map reads at any size**: pick an artist and choose
  1, 2 or 3 steps around it, the rest fades; hover an artist to light it
  and its ties; far away the artists are dots, the most familiar keep
  their cover; "known at least" keeps only the artists you know so well;
  the artists with no link leave the map, and "few links" filters it
  down to those with none, one or a few, ready to be linked. The
  artist picked shows what is proposed for it — guessed, or asked of
  Claude right there — to keep or dismiss.

- **The desktop app's first launch connects the sound**: pick forkstify
  from your phone's Spotify devices, or approve Spotify's page in the
  browser when the phone does not see it. That one sign-in also reads
  your library: nothing else to authorize.
- **The whole first launch happens in the desktop app**: import your
  library, tick the playlists that count as known, set the comfort zone,
  and create the cards of the artists you play most — each step can be
  skipped and stopped.
- **An engine page in the desktop app** (the settings icon of the header):
  every number forkstify chooses with, told in plain words, set with a
  bar, a small graph where it helps. **apply** writes them to
  `config.toml` and the engine uses them at once, no relaunch.
- **A setup page in the desktop app** (the settings icon › setup): reconnect the
  sound, re-import your library, pick your playlists
  again, change the comfort zone, create the missing cards — each step
  on its own.

### Changed

- **A new look for the app, Signal**: a deep blue-black ground, one
  colour per meaning — mint for what plays, violet for branches, blue
  for the shared catalog, yellow for what is yours — and new type,
  Sora for titles and names, Inter for the text, all shipped with the
  app. The screens are redrawn one by one; the terminal is unchanged.
- A notice about an artist — no Spotify id found for it, say — opens
  its card in one click, from the corner or from the history.
- **An artist's links as a small map.** On an artist's card, the
  artists it is tied to are drawn around it — closer the stronger the
  link —, yours, the shared catalog's, those to confirm and those
  suggested told apart; pick one to see why it is there and to edit,
  confirm, keep or dismiss it. The list is still there, a click away.
- **A new look for listening.** The branches on offer now come under the
  journey, past its horizon, written like the tracks above them: click
  one, or its number, to take it. Each part of the journey — the start,
  each branch taken, an encore — has its name and its reason in a
  column on the right. Song titles stay in a monospace font; the rest of
  the app is now in Roboto, shipped with it.
- **A like is given on an album.** The heart of a track on an album card
  likes that version only: "Hand in My Pocket" liked on *Jagged Little
  Pill* no longer shows liked on the Broadway cast recording, and it is
  the version forkstify plays. Liked while listening, it is the album
  that plays. The likes given before stay every version's.
- **An artist is added, to discover, or excluded**: the shared catalog's
  new artists no longer join your forkstify on their own after an
  update — they are *to discover*: the branches still lead to them, often
  wide open and now and then in the cocoon (how often is tuned on the
  engine page, "how often artists to discover come up"), and
  "my catalog" and the map show your *added* artists by default — the
  list picks one state at a time, with its count, and narrows it down
  (liked, never played, changed by me, combined); the map has a box per
  state, to show them side by side, the ones to discover ringed in
  dashes and the excluded greyed. In the list, an artist to discover has
  "add" and "exclude" on its row, an excluded one "include again", and
  the artists the last update brought are marked *new* and come first.
  You add
  one with `aa` or "add to my forkstify" on its card or the map; liking it
  or making its card adds it too, and your Spotify library is added as it
  is. Adding is not liking.
- **"Ban" an artist is now "exclude"**, and it goes further: an excluded
  artist is out of your forkstify — never played nor proposed, and no
  longer on the connections map, in the catalog list, the home's
  collection or the search, whether it came from your Spotify library or
  the shared catalog. The key is `ax` (no longer `ab`); "include again"
  on the artist's card, its preview, or the map. The connections map
  shows by default only the artists you know (your library, played,
  liked, or connected by you) — "all" shows the whole catalog.
- **No more Spotify authorization in the browser**: forkstify reads your
  library, the albums and the tracks with the sound's sign-in, and no
  longer opens the browser at launch. Importing a library takes seconds
  instead of minutes.
- **The search no longer asks Spotify, but MusicBrainz**: beside the
  catalog, it shows the discographies already harvested on your
  computer, then the artist you name — their top tracks, or the title you
  add after their name — or else the album you name, played from
  Spotify. A title alone is not enough: give the artist or the album. A track plays
  when its artist's Spotify page holds it; an artist without a Spotify
  id gets one through MusicBrainz, or from the link you paste on its card.
- **git is no longer needed on your computer**: forkstify carries its own.
  Your SSH agent or key signs you in as before; for an HTTPS repository,
  git's credential helper, `gh`, or an access token typed in the desktop
  app's assistant.
- **Two computers that learned at once are merged**, no longer rebased:
  the counters add up, and a card edited on both is kept as it is here,
  the other version set aside.
- **An update from the reference no longer stops on a card you changed
  too**: yours is kept, the reference's is set aside; `o` opens both side
  by side.
- **The next fork reads track first**: each branch lists its artists with
  the track they would play, the reason under them, and how strong it is
  on the right; the artists without a card yet are small buttons
  underneath.
- **Every link looks the same on "my connections"**: yours are still told
  apart in the side panel and by *show: mine*.
- **The shortcuts are a "?" button** beside the settings, in the header.
- **No more bar at the bottom of the app.** What forkstify says shows in
  the corner, over the page: a gesture done for a few seconds — with
  *undo* after a like, an exclusion or an inclusion —, something under way
  until it ends, a failure until you close it. The button beside "?"
  opens what happened in the session. The profile and the sync left the
  header: a sync that failed shows as a red dot on the gear.

### Fixed

- **"My catalog"'s added / to discover / excluded buttons** had lost their
  spacing, the labels and counts touching each other (a few spacings of
  the app pointed at nothing).
- **The boxes to tick when proposing** drew a check too big for them.

### Added

- **A forkstify hub account, instead of git** (early, for trying
  against a hub of your own). `forkstify --profile <name> hub
  sign-in <address>` starts a profile whose catalog lives on the
  account: you sign in in the browser, the reference catalog comes down,
  and what you listen to and the cards you change sync between your
  computers. `forkstify hub join <address>` moves a git profile to an
  account. `forkstify hub sync`, `status` and `sign-out` do what
  they say. In a profile's `config.toml`: `store = "hub"` and
  `hub = "<address>"`.
- **Repeat.** `R` in the terminal (or `:repeat`), a button beside
  "next" in the desktop app's player: it loops the track that plays; it lets go by itself when you move to
  another track. Each pass counts as a listen. The desktop sees it too
  (MPRIS's loop status), and `playerctl loop Track` switches it on.
- **Profiles.** Several people can use forkstify on one computer, each
  with their own catalog, Spotify account and listening. The first time
  this version runs, launch it **once from a terminal with
  `forkstify --profile <your name>`**: what you had moves into that
  profile. After that, forkstify opens on it as before. The phone now
  shows the device as "forkstify · <your name>". With several profiles,
  forkstify asks who is listening when it opens; `:profile` switches,
  `:profile new <name>` creates one and walks its setup.

### Changed

- **Enter on a track already played goes back in time.** It plays in
  its place, and what came after it — the track that was playing
  included — comes back up next, as pressing "previous" again and again
  would. It used to be taken out of the past and replayed after the
  current track. Jumping ahead in the queue keeps the history in the
  order things went by.

### Fixed

- **The phone finds forkstify behind a firewall, and on a machine with
  Docker.** The device was announced with every interface's address,
  a Docker bridge's included, and listened on a random port no firewall
  could open. It now announces the address the phone can reach and
  listens on **TCP port 57500**. With ufw (Omarchy's default), allow it
  once: `sudo ufw allow from 192.168.0.0/16 to any port 57500 proto tcp`.

- **Your Spotify library is no longer published with your fork.** The
  harvest of the setup — liked tracks and albums, followed artists, the
  playlists you ticked — lived in `learned/library.toml`, pushed with a
  fork that is public. It now stays on your machine, in
  `~/.local/state/forkstify/library.toml`, and moves there by itself the
  first time. On another computer, `:library` harvests it again. What
  you play (`learned/artists/`) still syncs through your fork, as before.

- **An album Spotify credits with a "feat." plays again.** Spotify
  titles some albums with their guests — *Back To Earth (feat. Patrik
  Boman & Ronnie Gardiner)* — where MusicBrainz has *Back to Earth*;
  the two titles never met, and the album was missing from `ad` and
  from the draw. Credits are now left out of the comparison, and every
  discography is matched again the next time it is needed.
- **What you learn reaches your fork again without a restart.** Once
  the fork had moved — the reference's index regenerated after a merge,
  the other machine's push — every push of the ten-minute save was
  refused until the next start. A refused push now brings the fork's
  commits in and pushes again at once, as `:sync` does.
- **An album no longer plays twice in `ad`.** When MusicBrainz links an
  album to Spotify, a single of the same title took that album too, and
  its tracks showed under both — The Strokes' *Is This It*, Queen's
  *Innuendo*, 31 artists in one catalog. A linked album now plays its own
  release only.

- **A single no longer takes the tracks of the album of the same title**
  (The Velvet Underground's *White Light/White Heat*): the kind of record
  now decides before the year, which Spotify gives as the reissue's.
- **The sync at start no longer leaves the catalog stuck half-way.** After
  an update from the reference not pushed yet, the start rebased it flat,
  replaying the reference's history, and stopped mid-way; the session then
  ran on an old state, and the ten-minute commit could record the files
  the stopped rebase had removed. Such an update is now merged, a pull
  that fails is undone, nothing is committed while a merge or a rebase is
  stopped, and `Cu` pushes as soon as it is done.
- **`Cu` no longer deletes files of your `learned/`.** The reference
  dropped its own `learned/` on 2026-09-20; merging that into a fork
  removed the learned files the fork had not touched since. `learned/`
  now stays exactly yours through an update.
- **`o` on a conflicted card no longer quits forkstify.** It opened the
  card through `xdg-open`, which ran a terminal editor in forkstify's own
  terminal, both reading the keyboard — the `q` of `:wq` quit forkstify.
  It now opens `$EDITOR` the way `ae` does, and adds the card for the
  merge once resolved.

### Added

- **`tA` opens the track's album.** The discography opens on it, the
  cursor on the track; when the discography does not hold it — a track
  outside the catalog, a compilation —, the album as Spotify has it,
  alone, from which `e`, `ti`, `a` and `A` play. `:album` does the same.
- **`ad` from the list opens on the track's album**, unfolded, the cursor
  on the track, instead of the top of the discography.
- **`J` / `K` and page down / page up in `ad`**: straight to the next or
  the previous album.
- **`ti` in `ad`**: the highlighted track right after what plays, the
  discography staying open.
- **The discographies are prepared in the background** while forkstify
  runs — what is about to play first, then the artists you listened to,
  the most familiar first, one every two minutes (`warm_pause_seconds`),
  out of the player's way. `:catalog` says how many are ready.
- **`:sync` brings the catalog back in sync** — pull, then push — and the
  status line says why a sync failed ("⇅ not synced — …") instead of
  "offline" for anything.
- **`forkstify discography [catalog]`** — harvests from MusicBrainz what
  each artist of the catalog released (albums, EPs, singles and
  soundtracks, with their tracks) into `discography/<slug>.toml`, one file
  per artist, committed by batches of 25. Run it again after an
  interruption: it resumes. `--artist <slug>` harvests only the ones
  named.
- **A card generated on the fly is born with its discography**, from
  MusicBrainz, in the same commit; and `ad` on an artist whose
  discography the catalog does not have yet harvests and commits it.

### Changed

- **What you queue from the discography plays that very recording.** A
  track taken from a live album or a reissue used to play the studio
  copy of its title.
- **`ad` shows every record whole**, singles included: a song on several
  records shows on each of them, and "the whole album" plays all of it.
  Until now a song showed once, under its first album — Beatles VI kept
  5 of its 11 songs. The header still counts songs, not copies.
- The commits of generated cards carry `Forkstify: generate` instead of
  `Forkstify: edit`.
- **The long tail comes from the catalog's discographies.** What an
  artist released is read from `discography/`; what plays it is matched
  with Spotify on your machine — every page of the artist's albums now,
  not the first fifty — and kept 30 days (`spotify_match_days` in
  `[tuning]`). Big discographies are no longer cut short, and a call that
  fails no longer ends the harvest. The tails cached before this version
  are not read: each artist is matched again as it is needed, one at a
  time in the background; run `Cu` first so your fork has the
  reference's discographies.
- **`ad` shows only what plays.** A release Spotify does not have is
  never listed, and the screen never takes back what it showed: the first
  time an artist is opened, before any match, it holds the tops and fills
  in when the match lands; a match redone later changes nothing on
  screen.

## 0.2.0 — 2026-10-07

Two weeks of daily listening. The agent can now propose the connections
your catalog is missing, a service's word gets a link type of its own,
the branches stop circling the same few artists, and Spotify losing the
session no longer ends the evening.

### Added

- **`aS` — the agent suggests artists to tie to this one.** On the
  highlighted artist, or what plays, Claude Code (if it is installed and
  logged in) picks up to five artists you like that nothing ties to it
  yet, each with a reason in one sentence. You decide each one: how close,
  then a link in the card (committed, it can go to the reference with
  `Cp`) or a connection of your own; `x` declines it for good. The music
  goes on while it thinks. `:suggest <artist> again` asks anew.

- **`:suggest` — the same, for the artists nothing leads to.** It shows
  what waits; when nothing does, it asks about the artists you like that
  no link ties to the others you like, ten at a time. `:suggest more`
  asks about the next ten anyway.

- **`ac` — a connection of your own.** Some artists go together because of
  one ear and one life, not because anything links them. `ac` draws that
  connection, asks how close — `h`/`l` move it a notch, a digit jumps, 1
  the farthest, 5 the closest, and the question stays until answered — and
  writes it into `learned/`: it follows you between machines, and `Cp` can
  never carry it upstream. The branches follow it immediately, both ways.
  The modal lists what is drawn on either side; ← → on one move its
  closeness right there, enter reopens its question, and `x` there undraws
  it. And
  **`:connections`** lists every connection drawn, by artist, in one
  block.

- **`ac` shows the whole closeness scale while it asks.** The question used
  to name its two ends — "1 farthest … 5 closest" — and leave the middle to
  guess. It now lists the five, one per line, each with what it means and
  **the link kinds your catalog puts there** (`(collab, similar)` at 4,
  `(member)` at 5…), read from your own grid, so a fork that moved one
  shows it moved. `▸` marks the one on offer; `h`/`l` and the digits move
  it as before.

- **The playlist points out the artists you do not know yet**: a grey `◦`
  after the name when the artist is *not* in the home's "liked" list — the
  negative of the home's `v` filter, so the two screens cannot disagree.
  The newcomer is the rare one, so it is the one that speaks up. The
  **branch column** carries the same `◦`, on each track's own line beside
  the artist it speaks of, so a proposal says who in it you do not know.
  Not a heart: the heart is the track's, at the head of the row.

- **A card can be regenerated.** `:generate <name> <mbid>` over an artist
  who already has a card rewrites it from the sources, in one commit that
  says who the card used to be. For a card born under the wrong artist of
  the same name — and what was learned about that wrong artist goes with
  it, in the same commit.

- **A Spotify id in `:generate`.** `:generate <name> <mbid> <spotify-id>`
  puts that id in the card, ahead of the one MusicBrainz carries.

- **`tg`** — the track and its artist in the browser, as `ag` does for an
  artist. At the home too, on what sounds underneath.

- **`:catalog shell`** opens a terminal in the catalog fork, for what the
  gestures do not cover — a `git log`, a card written by hand.

- **No Docker needed.** Each release carries a Linux x86_64 binary;
  `omarchy/install.sh` fetches it and checks it against the published
  digest, falling back to a container build only if it cannot. Docker is
  now only for building from source.

- **An Arch package**, in `packaging/aur/forkstify-bin` — `makepkg -si` from
  a clone installs it today; the AUR itself waits on registration reopening.

### Changed

- **What Deezer reports is no longer called "similar".** A generated
  card's neighbours from Deezer stay `similar` only when the two cards
  share a genre; otherwise they are a new link type, `audience`, at
  closeness 2, shown as "same listeners" in the branches and left out of
  the vectors. A card born later confirms the ones that were waiting for
  it. Raise `audience` in your catalog's `catalog.toml` if you trust the
  service more.

- **`fw` proposes instead of setting off.** The wander used to build its
  branch and queue it on its own — the one key of the branch namespace that
  chose for you. It now fills the branch column with three far directions
  and **keeps them there** while the tracks go by, the column headed
  `wander`; `f<n>` takes one like any branch, `enter` draws among them.
  **`fr` comes back**: it puts the wander down and reads the playlist
  again. `fw <artist>` proposes that artist the same way. While a wander
  stands the grey gaps are hidden — it is leaving the universe, the local
  links have nothing to say about where it goes.

- **`A` in the discography puts the album on, instead of editing the
  card.** It used to promote the album's four most played tracks into the
  card's tops — a useful gesture, but nothing on screen said so. The album
  keys are now about listening: **`a`** queues the whole album at the end
  of what is playing, in the record's own order, without closing the
  modal; **`A`** makes the album *the* playlist — what was still to come is
  dropped and it starts, the branches forking from the artist afterwards.
  Both work from anywhere inside the album, its header row or one of its
  tracks, and leave banned tracks out. Promoting the album's tops moved to
  **`T`**, and the modal's footer now says what each key does.

- **The key helper opens on its own.** Type `t`, `a`, `f`, `e` or `C` and
  the keys of that namespace appear at once — no space needed. Space still
  opens the help of the beginning, with everything you can type. In every
  level, the keys come first, then the `/` and `:` lines.

- **The `:` commands have their own level in the helper.** Typing `:`
  lists them, and the list narrows as you type. The entry help shows one
  `:` row instead of a dozen.

- **Every `:` command works at the home too.** `:size`, `:warm`,
  `:discography`, `:wander`, `:catalog`, `:sync`, `:setup` and `:library`
  used to answer only while listening. At the home, `:warm` and
  `:discography` aim at the highlighted artist.

- **One key helper for both screens.** The entry help is the same table
  at the home and while listening, and each screen shows only the keys
  that mean something on it. `f`, `e`, `J`/`K` stay with the listening
  screen, which shows the branches and the queue; `s`, `v`, `r` stay with
  the home.

- **The track keys and `h`/`l` work at the home.** `tl`, `ts`, `ta`,
  `ti`… act on what plays underneath, as `tg` already did; `h`/`l` and the
  arrows move along the journey playing underneath.

- **`x` removes, wherever you are.** It was `tx`; removing is not a verb of
  the track alone. While listening it takes the highlighted track out of the
  queue — still proposable, it is not a ban. At the home it takes the
  highlighted artist out of the liked, without the weight `as` also moves.

- **`aL` is retired.** Writing a link into a card is rarer, and shared once
  proposed: it goes through `ae`, which opens the card in `$EDITOR`.

- **`u` and `.` leave the grammar.** Undo and repeat are not being built for
  now, and a helper that lists them promises what the code does not do. `fu`
  still steps back one branch, and `u` keeps undoing a pending edit inside
  the discography.

- **Searching no longer trips on accents.** `fw rosalia` found nothing
  because the card is spelled ROSALÍA. Every search now folds both sides —
  accents to ASCII, case and punctuation out — and looks at the **name of
  the card's file** as well as the artist's name: `rosalia` finds ROSALÍA,
  `motorhead` finds Motörhead, `the-cure` and `catpower` find their
  artists. The same rule in the collection's `/`, the discography's,
  `:search`, `ac` and the seed on the command line. An exact name now
  comes first, so `boo` gives Boo! before The Boo Radleys.

- **The search adds instead of taking over.** While listening, enter on a
  row of `:search` queues it at the **end** and leaves the modal open, so
  several can be picked in a row; `esc` closes and what you queued stays.
  It used to clear everything still to come and start playing at once. An
  artist stands for their best unplayed track, and a track by an artist
  with no card is queued straight away with the card generated behind — no
  need to create one first. At the home, enter still starts a journey.

- **The evening drifts, and the branches follow.** "Stay within the
  journey's universe" took the plain average of every artist played, so a
  long evening was still represented by where it began. It now weighs what
  was played lately more heavily — `universe_half_life` in
  [`docs/tuning.md`](docs/tuning.md), in artists.

- **The heart shows up where the like is made.** Liking a track changes its
  glyph in the list, and `ta` opens on that glyph with its word. A door
  keeps its arrow: that says where it leads, not how it was picked.

- The collection's last-played column drops its leading minus: `2w`, `6d`,
  next to `today` and `yday`.

- **"Your regulars" no longer opens on the same two artists.** They were
  the two most familiar, and the track under them the first liked one, so
  the home showed the same three lines at every launch. They are now
  drawn at each launch among your most familiar — weighted by
  familiarity, so the closest still come up most often and they really
  are regulars. How wide the draw reaches is `regulars_pool` in
  `[tuning]`, 12 by default; `2` gives the old behaviour back.

- **No more `generated = true` in the cards.** It was on 382 cards out of
  383 and nothing ever cleared it. The review is the pull request: a card
  in the reference is accepted, a card in your fork is yours, and `git log`
  says who wrote it. The generator no longer writes the line, the screens
  and the `Cp` proposal drop their "generated card / written card" labels,
  and a card that still has the line loads as before.

- Adding the plugin is **not** installing forkstify: the bar card's
  "Install" is what puts the binary in place. The README says so now.

### Fixed

- **A well-linked artist no longer leads to the same few.** The branches
  only drew from an artist's six closest links, and the next hop from its
  three closest, ties settled by name: from the Beatles it was always the
  members, Dylan, Bowie and Young, and a connection drawn with `ac` at 3
  never came up. Every link is now in the draw, the closest still the most
  likely.

- **A lost Spotify session no longer ends the evening.** When librespot's
  session went — the access point dropping, the account taken over
  elsewhere — the screen said "q then relaunch" and that was that. It now
  opens again by itself, in the background, and the walk picks up on the
  very track it was holding: at once on the first loss, then every 5, 10,
  20… seconds up to a minute for as long as it fails, without ever
  blocking the keyboard. If it went while paused, it stays paused and `p`
  starts it again.

- **The desktop saying "play" no longer pauses forkstify.** MPRIS's
  `Play` and `Pause` were both wired to the play/pause **toggle**, so
  anything that asked forkstify to play while it already was — a bar
  reacting to a track change, `playerctl play`, a media key mapped to
  Play — stopped it instead. It would strike just as a new track began,
  which is when a desktop is most likely to ask.

- **A track that ends while paused no longer blocks the list.** Its end
  was dropped rather than kept, so pressing play afterwards asked for a
  finished track to resume, and nothing ever came. The list picks up
  where it was.

- **A branch taken while nothing is playing keeps what was queued.**
  `f<n>` between two tracks, or after an interruption, replaced the rest
  of the list with the branch instead of appending it. It also lost the
  branch's name and reason in the list; both are back.

- **The search plays the version you chose.** Enter on a search row kept
  its title and dropped the recording, so picking the studio "Coffee Cold"
  could queue the live one again. The row's exact track now goes into the
  list, from the listening as from the home. And where forkstify picks a
  recording by title on its own, a live album now comes after the studio
  one, even when its track is titled plainly. `ta` names the album of the
  recording that plays, no longer the first one carrying the title.

- **A track played by a namesake.** A card's tops were looked up on
  Spotify by title and artist name, and the first hit played whoever it was
  by. A top is now taken from the artist's own discography, fetched by the
  card's Spotify id, and the title search is only the last resort — where
  the card's id now decides among the hits.

- **A card generated under a namesake.** Generating from a Spotify result
  or from your collection identified the artist by name alone, so "Boo"
  could land on another Boo. The artist's Spotify id now travels with the
  request: MusicBrainz is asked who it links, and a namesake linked to
  another id is passed over.

- **Tracks that never played, one after another.** Spotify was asked
  without a market, so it answered with tracks that exist somewhere and
  play nowhere here: the search succeeded, librespot could not play, and
  forkstify moved on — to another track picked the same way. Every call now
  asks for your market, and a result Spotify itself marks unplayable is
  dropped. **Clear the caches once**, they were filled without a market:

  ```sh
  rm -f ~/.local/state/forkstify/resolve-cache.json
  rm -rf ~/.cache/forkstify/discography
  ```

- **A track passed over in silence.** When librespot ended a track without
  playing it, forkstify moved on and said nothing: a whole session could
  march past with no explanation. It now says which track and why — Spotify
  refusing to play it here, or nothing having come out at all.

- **A wall of silent tracks stops the music instead of emptying the list.**
  When the connection to Spotify goes — the session to the access point can
  drop without librespot ever admitting it — every track was requested,
  nothing came out, and the whole playlist marched past in silence. Now
  three silent tracks in a row hold the queue and say so, the head kept for
  `j`, and a load attempted with no session says that in one line. The
  branch guard that already existed counted branches, so one branch could
  still let twenty-eight tracks go by.

- **`✓ librespot` meant a file, not a session.** The indicator only checked
  that a credentials file existed on disk, so it stayed green while nothing
  could play. It now asks librespot whether the session still holds, and
  `✓ api web` follows what the API last answered rather than a file.

- **A paused player restarting on its own.** Losing the output — a
  bluetooth speaker walking away — makes librespot stop the stream, which
  read as "the track ended". A paused player no longer moves on.

- **A gesture no longer wanders to another artist.** `e`, `:warm` and `ad`
  fell back on the journey's last artist when the row under the needle had
  no card — so an encore on a track just inserted with `ti` added tracks by
  someone else entirely. They now look the artist up by name, which finds a
  card filed under another one (`Ye` under `kanye-west`), and say plainly
  when there is none rather than aiming elsewhere.

- **A liked track now wears its heart, wherever it enters the list.** A
  journey started on the home's track seed showed ♪, the top's glyph, on a
  track that is liked and is not a top — and the home proposes a liked
  track by construction, so it was wrong every time. The like outranks the
  top everywhere now: the seed from the home, a whole album, `e` and `a`
  in the discography, a track from `:search`, and one whose card has just
  been generated.

- **`Cp` failed with "not a git repository: (null)".** The proposal
  worktree of a catalog that has since moved still pointed at the old
  clone. A worktree that is not this clone's is rebuilt.

- **`Cd` said "nothing beyond the reference" on a fork that had cards to
  show.** On a fresh clone the reference was never fetched, and the diff
  quietly compared the fork to itself. `Cd` now fetches `upstream` first,
  like `Cp` and `Cu`, and a fork never takes its own remote for the
  reference: offline and never fetched, it says so instead.

- **The index no longer churns.** Regenerating the vectors rewrote the whole
  file every time, because the embedding is not reproducible to the last
  digit. Each line now carries the fingerprint of the text it came from, and
  only the cards whose text moved go back through the model.

## 0.1.0 — 2026-09-21

First public release: a music player for Linux that plays **by branches**.
It starts from a seed, plays a few tracks, then offers several directions;
you pick one, or let it pick. What it knows of artists lives in a catalog
of TOML cards you fork, edit and propose back, and what it learns of your
listening lives beside it, yours alone.

In this one: the seven-step setup on first launch, the listening screen and
its branches, the comfort dial, the keyboard grammar of four namespaces,
the discography screen, on-the-fly card generation, the catalog namespace
(`Cd`, `Cp`, `Cu`), synchronisation between machines, and the Omarchy bar
widget with its card.

# Spotify: playback, authentication, API

Working note. **Decided** = recorded in `docs/decisions/`; **direction** =
proposed, uncontradicted, not yet recorded; **to settle** = open question.
**Verified** = read in a source cited on 2026-08-30.

## Two distinct needs

1. **Getting the sound out.** Spotify only lets its music play through a
   Spotify client: the official app, the phone, a speaker, or a compatible
   client such as librespot. A third-party program never reads the audio
   itself any other way.
2. **Knowing things and acting**: reading the user's library (liked artists
   and albums, to choose the seed), searching for a track, resolving a title
   into an identifier, pushing into the queue. That is the **Web API**.

## What is verified

- **Web API quota modes** ([official docs](https://developer.spotify.com/documentation/web-api/concepts/quota-modes)):
  development mode = "*Up to 5 authenticated Spotify users*", declared by
  hand, with a Premium owner. Extended mode, since May 2025: "*Spotify only
  accepts applications from organizations (not individuals)*", an
  established company, a launched service, "*at least 250k MAUs*".
  **Consequence**: forkstify cannot obtain a shareable client id.
- **What the free ecosystem does** ([spotify-player](https://github.com/aome510/spotify-player),
  Rust, ratatui + rspotify + librespot): "*By default, spotify-player uses
  ncspot's client ID*", a historical client id already in extended mode, and
  it advises against creating one: "*clients registered today start in the
  restricted default quota mode and commonly hit 429 / 403 errors*". A grey
  area, tolerated, not guaranteed.
- **librespot** ([README](https://github.com/librespot-org/librespot)):
  "*act as a Spotify Connect receiver*", zeroconf discovery included by
  default; "*librespot only works with Spotify Premium. This will remain the
  case.*" No developer dashboard.
- **Sound with nothing installed**: spotify-player, through librespot,
  registers as a Connect device ("*registering a spotify-player device
  accessible via Spotify Connect*"). Forkstify can do the same.

## Deezer as a source: no audio path (re-verified 2026-10-10)

The question keeps coming back — Joel would rather wire forkstify to Deezer
— so here is the state of the sources, checked again on 2026-10-10. The
answer is **no, not even with a paid account**, and it is not a quota
problem like Spotify's: there is simply **no audio** at the end of the pipe.

Three walls, each enough on its own:

1. **No new application since early 2024.** The developer portal answers
   "*We're not accepting new application creation at this time. Please check
   again later.*" ([multi-scrobbler
   #175](https://github.com/FoxxMD/multi-scrobbler/issues/175), opened
   2024-08-09, the block already six months old). Still closed in June 2026
   — "*There's no information on when they'll reopen registration for that,
   or if they'll reopen it at all*" ([community
   thread](https://en.deezercommunity.com/other-devices-49/create-developer-app-82800))
   — and in September 2026 ([Macamp
   #18](https://github.com/holgerkrupp/Macamp/issues/18): "*Deezer has
   disabled creation of new API access for private individuals*"). Only
   old token holders are grandfathered. `developers.deezer.com/myapps`
   redirects to a login; there is nothing public to read any more.
2. **Even with a token, the API never serves audio.** Deezer staff, on
   their own forum (2023-02-21): "*No, the API can't be used for playback,
   only for metadata retrieval. We don't provide a public way to play
   tracks anymore for individuals.*" The [developer
   FAQ](https://support.deezer.com/hc/en-gb/articles/360011538897-Deezer-FAQs-For-Developers)
   (last updated 2025-05-14) says the same: "*Because of legal reasons, we
   can't provide you with the audio file directly from our API. You will
   have to use our SDKs in this case.*"
3. **And the SDKs are dead.** The FAQ: "*Our Native SDK has been deprecated
   and Deezer no longer supports it*", pointing at the JavaScript SDK —
   which Deezer itself declared gone in 2023: "*the web SDK is not
   supported anymore and is not available anymore*" (2023-02-20), "*the JS
   SDK is deprecated and is no longer maintained nor supported*"
   (2023-09-26). `developers.deezer.com/sdk` is a 404 today.

**Premium changes nothing.** Spotify asks for Premium *and* has librespot,
a reimplemented client of an undocumented but reverse-engineered protocol;
Deezer has no equivalent, no open client protocol, no Connect, nothing to
embed. Paying buys the right to listen in Deezer's own clients.

**What the metadata pipeline uses is untouched.** The public Simple API,
with no key, still answers (tested 2026-10-10: `/search/artist`,
`/artist/{id}/related`, `/artist/{id}/top` → 200). That is the one we use
for the tops and the `similar` / `audience` links
([0026](../decisions/0026-audience-what-the-services-report.md)) — read
only, metadata only, which is exactly what Deezer still allows.

**The three remaining routes, and why none is taken:**

- **Partner access.** The FAQ points at a contact form "*if you'd like to
  partner with Deezer*", for hardware and vehicles. A company door, like
  Spotify's extended mode. Closed to a personal project.
- **Driving an unofficial client.** [aunetx/deezer-linux](https://github.com/aunetx/deezer-linux)
  packages the official Windows app and is alive (MPRIS fixes in August
  2026). Forkstify would become a **remote control for a window**:
  play/pause/next, no queue of ours, no "play this track" we can rely on
  (whether its MPRIS exposes `OpenUri` is unverified), and no sound of our
  own. It contradicts the architecture already validated — forkstify plays
  by itself and *publishes* MPRIS
  ([0021](../decisions/0021-the-repository-is-the-omarchy-plugin.md)).
- **The ARL route** (the internal `gw-light` API and track decryption, as
  the download tools do). Out of bounds: it circumvents the protection and
  breaks the terms of use, and it downloads rather than plays. Not an
  option for a published project.

**Conclusion: Spotify stays the source** ([0002](../decisions/0002-shared-forkable-catalog.md)
and the decisions that follow), Deezer stays a metadata source. The cost of
being wrong stays low: identity is the MBID
([0009](../decisions/0009-mbid-identity.md)), so a service is a module. If
Deezer reopens application creation *and* ships a playback path, the
question is worth asking again — that is the exact pair of conditions to
watch.

## How Omarchy-Spotify does it (read in the code, 2026-08-30)

[stappmus/Omarchy-Spotify](https://github.com/stappmus/Omarchy-Spotify),
MIT, ~23,000 lines of which ~2,000 are Rust. Three pieces:

1. **Interface**: a QML plugin in the Omarchy bar's process (`Panel.qml`
   6,600 lines, `Service.qml` 4,000). Calls the Web API directly.
2. **Sound**: `omarchy-spotify-backend`, a Rust process embedding a pinned
   fork of librespot (`engine.rs`, ~800 lines). That is the Spotify Connect
   device. A private Unix socket, JSON per line (`load`, `add_to_queue`,
   `play`, `pause`, `seek`, `set_volume`…) + MPRIS. Started on demand by a
   user systemd unit, stopped after inactivity. `spotifyd` as a fallback,
   never at the same time.
3. **Data**: the Web API from the QML.

**Authentication: two browser OAuth PKCE flows, no dashboard.**

- *Web API*: client id `d420a117a32841c2b3474932e49fb54b`, "*the public
  application identity also used by spotify-player and ncspot*" — ncspot's,
  historical, in extended mode. Callback `127.0.0.1:8989/login`, refresh
  token in the GNOME Keyring, scopes limited to the visible functions.
- *Sound*: `backend authenticate` → `librespot_oauth` with
  `SessionConfig::default().client_id`, that is, **the client id of the
  official Spotify desktop client** (`65b708073fc0480ea92a077233ca87bd`).
  Librespot presents itself as the official application. The token opens a
  librespot session, stored as a reusable credential in `~/.local/state`.
- **No API token derived from the librespot session**: two grants, two
  stores. A strong hint that this is not simple — otherwise a project this
  careful would have done it.
- **Incoming zeroconf discovery disabled** (`disable_discovery = true`): you
  do not connect from the phone, you go through the browser. Zeroconf is
  used *outwards* to activate Sonos / JBL (a 700-line Python helper, a
  Diffie-Hellman key exchange done by hand).

**Other useful facts:**

- Spotify changed the API again in 2026: the *artist top tracks* endpoint
  removed, search limited to 10 results, some non-owned playlists
  unreadable. The pipe is getting poorer; the catalog, though, is ours.
- Spotify sometimes refuses a track to librespot
  (`audio_key_unavailable`); their interface has a dedicated error case. To
  be planned for.
- 320 kbps maximum; Spotify asked librespot not to work around it.
- Serious security: the binary's GitHub provenance verified, no password and
  no client secret, tokens redacted in errors. A model to follow.

## What the spike settled (2026-09-03)

Spike `src/bin/spike-connect.rs`, run by Joel with a real Premium account
and the Spotify app on the phone (plus Omarchy-Spotify installed).

- **Incoming zeroconf discovery: ✓ it works with the current app.**
  "forkstify (spike)" appears in the phone's device list, one tap sends the
  credentials over the local network, and the librespot session opens. What
  Omarchy-Spotify had disabled was therefore not broken.
  `librespot-discovery` 0.8, `libmdns` backend (pure Rust), rustls TLS —
  nothing to install on the host. The credentials are reusable (librespot
  cache), and the tap on the phone only happens once.
- **A Web API token derived from the librespot session: ✗ unusable.**
  Two routes tested, both with the official desktop client's client id (the
  session's):
  - *keymaster* (mercury, `get_token`) → **403 "Invalid request"**. The
    legacy route, which librespot itself announces as being replaced.
  - *login5* (`login5().auth_token()`, the modern route) → the token **does
    come out** (expires in 3600 s) but the Web API refuses it **on the first
    call**: `/v1/me` → **429 "API rate limit exceeded"**, `Retry-After: 47`,
    and **the 429 persists past the window**. That is the exact symptom of a
    restricted-quota client id described by spotify-player's README. The
    desktop client id is not entitled to carry our Web API calls.

  **Conclusion: the sound goes through librespot (validated end to end), but
  the Web API cannot rely on the session token.** Route 2 in the order of
  preference below is therefore dead; we go with route 1 (ncspot's client
  id, like the whole ecosystem), route 3 as a fallback.

- **Playback through an embedded librespot player: ✓ validated**
  (`src/bin/spike-play.rs`, `librespot-playback` 0.8, rodio backend → alsa,
  `libasound.so.2` present on the host). forkstify **embeds the player**
  (not just discovery + token), loads a `spotify:track:` and **the sound
  comes out of the binary** — tested by Joel on 2026-09-03 ("it works very
  well"). That is the target architecture: forkstify is itself the device,
  we drive no other device through the API. Build: `rust:1-slim` +
  `pkg-config` + `libasound2-dev` (to be pinned in a Dockerfile).
- **The Web API through browser OAuth + ncspot's client id: ✓ validated**
  (`src/bin/spike-webapi.rs`, `librespot-oauth` 0.8, PKCE, callback
  `127.0.0.1:8989/login`). The browser opens once, you authorize, the
  refresh token is cached (the browser never opens again). Tested: `/v1/me`
  (Joël, premium), `/v1/search` ("The Cure A Forest" →
  `spotify:track:4iVTSRiJAA18d3QglhyJ6Q`), `/v1/me/albums` (247 liked
  albums). The refresh with that client id returns **all** of ncspot's
  scopes (playlist, user-top-read, library-modify…), broader than asked for.
- **The 429 lesson: the throttle is at the account/IP level, not per client
  id.** Our first attempts took 429 "rate limit exceeded" on *both* client
  ids, with a **decreasing** `Retry-After` (47 → 24 → 16 s) that clears with
  rest — that is a temporary throttle triggered by hammering the API, not a
  quota block (which would be a permanent 403). **To remember for the real
  client: respect `Retry-After` and retry** (the spike does), and do not
  chain useless calls.

## The client id moved (2026-12-06)

ncspot's id now answers only on `127.0.0.1:<port>/ncspot_login`, and its
source asks that nobody else uses it. The Web API goes through
librespot's client instead ([0047](../decisions/0047-the-web-api-through-librespot-s-client.md)).
Whether the Web API carries that client's browser-granted tokens at our
pace is **to verify** (the spike above only tried its session token).

## The session's internal endpoints, tried (2026-12-06)

librespot's client turned out blocked on the Web API: a browser-granted
token answers 429 from the first call, `Retry-After` stuck near 58 s for
five minutes — a restricted quota, not a passing throttle. So, asked by
Joel: what does the **librespot session itself** reach, the one the
sound already opens? A throwaway probe (not in the repository), with
the test profile's sound credentials, librespot 0.8:

| What forkstify needs | Through the session | Result |
|---|---|---|
| An artist's top tracks, albums, singles | `librespot-metadata` `Artist::get` (spclient extended metadata) | ✓ The Cure: 10 top tracks for the country, 32 albums, 31 singles |
| A track, an album and its tracks | `Track::get`, `Album::get` | ✓ |
| Search (a title → `spotify:track:`) | the web player's GraphQL, `api-partner.spotify.com/pathfinder/v1/query`, `searchDesktop`, with the session's login5 token and client token | ✓ 200, tracks and albums |
| — the same | spclient `searchview` (two forms tried) | ✗ 400 |
| Liked tracks | context `spotify:user:<me>:collection` | ✓ 936 in the first page |
| The playlists' list | spclient `rootlist` | ✓ |
| Liked albums, followed artists, a playlist's tracks | `get_user_following`, `get_playlist`, … | not tried |
| The Web API itself with the login5 token | `api.spotify.com/v1/search` | ✗ 429, as in September |

**The full probe, the same day** (test profile: 936 liked tracks, 248
liked albums, 70 playlists):

- the collection, paged (`/collection/v2/paging`, set `collection` and
  `artist`; its protobuf is not compiled into librespot, four fields by
  hand): 936 tracks and 248 albums in 4 calls, 0.7 s; 7 followed artists
  in 1 call;
- their main artists, by batched metadata (`extended-metadata`, 500 per
  call): 287 artists, 3 calls, 0.8 s, nothing failed — the Web API's
  harvest takes about two minutes for 5,000 tracks;
- every playlist read (`rootlist`, then `Playlist::get`): 4,757 tracks in
  8.5 s; one answered 404 (gone);
- **100 searches in a row** (`searchDesktop`): 60 s, 100 × 200, a track
  in each — no throttling seen;
- **the search's hash can be followed**: the web player's page → its
  main bundle → the chunk map → `xpui-routes-search` holds
  `"searchDesktop","query","<hash>"` (today `dd4baf2c…`; two older
  hashes still answer).

**What it means.** Everything forkstify reads from the Web API has an
internal counterpart the session reaches, with no client id of ours:
it is the official desktop client's protocol, the one librespot speaks
to play. **The costs**: it is undocumented and unsupported — the same
grey area as librespot itself, one step further (librespot plays; this
reads the catalog as the official app does); the GraphQL search rests on
a *persisted query hash* the web player changes when it updates (two
hashes answered today), so it would need a way to follow it; the
answers' shapes are Spotify's private ones; quotas unknown. **To
settle** with Joel: this route, the user's own client id, or both (the
session's route by default, one's own id as a way out).

### Decided: one reader, the session's (2026-12-06, [0048](../decisions/0048-spotify-read-through-the-session.md))

Joel chose the session alone, the Web API with one's own id kept as a
possible way out, unwritten; the search fell through (below). What
follows is the proposal as it was.

### The search, tried and closed (2026-12-06)

The probe's GraphQL search answered because its HTTP client sent no
name. forkstify's client gets 403 "Client/request not allowed" from
`api-partner.spotify.com`: only the web player is allowed. Passing
forkstify off as a browser would go around that refusal — not done.
librespot's own channels have no search left: mercury's
`hm://searchview/km/v2|v3|v4/search/…` answer 404, spclient's
`/searchview/…` 400 or 404. Hence 0048: titles resolve in the artist's
catalogue, ids come from MusicBrainz.

### The proposal (2026-12-06)

Joel: "can the core's Web API part be an abstraction, to switch from one
strategy to another?" What the core asks of Spotify, inventoried:
resolving a title to a track (`resolve`, with its cache), the search
screen (`search_tracks`), an artist's id (`find_artist`), the releases
for the discography match (`discography`, 0028), an album and a track's
album (`tA`), covers (`art`), who is signed in (`me`), and the library's
harvest (liked tracks, liked albums, followed artists, playlists and
their tracks). **Proposal**: a `Reader` with those operations, at
forkstify's level (never URLs), two implementations —
`Web` (the Web API with a client id: the user's own) and `Session` (the
librespot session's internal endpoints) — an enum rather than a trait
object (async methods, two cases), the caches above it, shared. Chosen
per profile in `config.toml`. The session's way needs no authorization
of its own: the assistant's step 4 would only remain for `Web`.

## Directions

### Forkstify is itself the Connect device

Rather than depending on `spotifyd` or the official client, forkstify
**embeds librespot** ([0006](../decisions/0006-rust.md) allows it without a
rewrite) and shows up as a device in the Connect list. The user installs
nothing else. That replaces the "separate the brain from the sound"
direction in [application-shape.md](application-shape.md) — the separation
stays true in the code (the engine does not know how the sound gets out),
but the sound comes out of the same binary.

### Connecting from the phone, with nothing to type

There is no QR code login for third-party applications. Connect discovery
takes its place, and it is shorter: launch forkstify, open Spotify on the
phone, tap the devices icon, choose "forkstify". The credentials arrive over
the local network, nothing to type, no browser. Condition: phone and
computer on the same network. Fallback: browser OAuth, like spotify-player.

### The Web API, in order of preference

1. **A shared historical client id** (ncspot's), like spotify-player and
   Omarchy-Spotify — the de facto standard of the free Linux ecosystem. A
   grey area, revocable by Spotify overnight. **The route chosen** after the
   spike of 2026-09-03.
2. ~~**A token from the librespot session**~~ — **ruled out by the spike**:
   keymaster answers 403, login5 returns a token the Web API refuses with a
   persistent 429 (a desktop client id in restricted quota). See the spike
   above.
3. **Every user creates their own application** on the dashboard (five
   minutes, development mode, five users) and pastes their client id into
   the configuration. Ugly but solid; worth keeping as a configuration
   option anyway, for the day the shared client id falls.

For Joel alone, route 3 always works.

### Two ways of getting the sound out

1. **Embed librespot**, like Omarchy-Spotify (`engine.rs`, 800 MIT lines to
   study). Forkstify is a Connect device, and it works on any Linux.
2. **Talk to Omarchy-Spotify's backend** through its socket (`load`,
   `add_to_queue`): forkstify is only the brain. Far less code, but it only
   works on Omarchy with that plugin installed. Good for a quick PoC, not
   for the product — unless we decide forkstify is an Omarchy project before
   it is a Linux project.

## To settle

- ~~**PoC step 0**: a *spike*~~ — **done on 2026-09-03** (see "What the
  spike settled"). Zeroconf discovery ✓, session token ✗; the fallback
  confirmed: browser OAuth + ncspot's client id.
- **Sound workstream: the four bricks validated** (2026-09-03) — zeroconf
  discovery, the librespot session, the Web API (ncspot client id), playback
  through the embedded player. Direct playback is settled: we **do not
  drive** the `/v1/me/player/*` API, forkstify plays by itself. Left to
  **wire**: hooking all of that onto `forkstify parcours` — resolving a
  segment's titles into `spotify:track:` (through `/v1/search`, done in
  spike-webapi), chaining them in the player, and handling `e` / the
  branches in real time.
- **A Linux project or an Omarchy project?** That decides between embedding
  librespot and leaning on Omarchy-Spotify's backend. The spike shows that
  embedding librespot works without Omarchy — Joel has in fact replaced
  Omarchy-Spotify with the official client in the meantime.
- **Terms of use**: librespot is not supported by Spotify. fastpotify states
  it knows of no suspended account; the risk exists and must be told to the
  user.

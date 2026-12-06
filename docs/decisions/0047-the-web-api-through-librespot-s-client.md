# 0047 — The Web API through librespot's client

- **Date**: 2026-12-06
- **Status**: accepted

## Context

Since the September spike, forkstify has read the Web API (the library,
searches, albums) with ncspot's client id, `d420a117…`, as
spotify-player did: "the free ecosystem reuses a historical client id
already in extended mode" (`AGENTS.md`, `docs/design/spotify.md`).

On 2026-12-06 the desktop assistant's step 4 ("let forkstify read your
library") hit a page reading "redirect_uri: Not matching configuration".
ncspot's source, read the same day, explains it:

- ncspot now registers that id with `http://127.0.0.1:<port>/ncspot_login`;
  our `127.0.0.1:8989/login` no longer matches. The terminal only kept
  working on a refresh token granted before;
- the id carries a comment: "*This is a client ID issued specifically
  for ncspot tied to my personal Spotify account. Please do not use it
  without my permission.*"

ncspot signs in with another id, `65b708073fc0480ea92a077233ca87bd`, the
official desktop client's, which librespot uses too (its OAuth example:
`127.0.0.1:8898/login`), and asks it for the library's scopes among
others. forkstify's sound already uses it.

## Decision

1. **The Web API goes through librespot's client**, `65b708…`, with the
   redirect `http://127.0.0.1:8898/login` — the sound's. ncspot's id is
   no longer used anywhere.
2. **The stored authorization remembers its client**: a refresh token
   granted to another id is asked again, once, in the browser (the
   assistant's step 4, or the terminal on its next launch).
3. The seven scopes stay as they are.

## Consequences

- Joel authorizes once more; so would anyone with an older forkstify.
- **Not verified**: whether the Web API carries this client's tokens at
  our pace. The September spike saw a persistent 429 with a token of the
  same client, but obtained through the librespot session (login5), and
  concluded the throttle was the account's — not settled. If the 429s
  come back, the next route is the user's own client id (development
  mode, five users declared by hand), as a setting.
- Supersedes the line on "a historical client id" in `AGENTS.md`'s
  Spotify constraints; `docs/design/spotify.md` keeps the history.

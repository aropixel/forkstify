# 0048 — Spotify read through the session, with no search

- **Date**: 2026-12-06
- **Status**: accepted
- **Supersedes** [0047](0047-the-web-api-through-librespot-s-client.md),
  and the Web API wherever forkstify read it

## Context

0047 moved the Web API to librespot's client the same morning. It did
not hold: a token granted to that client answers 429 from the first call,
`Retry-After` stuck near 58 s for five minutes — a restricted quota, not
a throttle. ncspot's id, used until then, is its owner's, who asks that
it is not used. A free project gets a client id of its own in
development mode only: five users declared by hand. So forkstify, as it
stood, rested on a borrowed key.

Tried the same day (`docs/design/spotify.md`, "The session's internal
endpoints"): the **librespot session** the sound already opens reaches the
official client's own endpoints — the metadata of artists, albums and
tracks in batches of 500, the collection (liked tracks and albums,
followed artists), the playlists. Far faster than the Web API (a 936-track
library imported in under 2 s instead of about two minutes), with no
throttling seen.

Two searches were tried. The web player's (`api-partner.spotify.com`,
GraphQL) answers 403 "Client/request not allowed" to anything but the
web player: getting through would mean passing forkstify off as a
browser — not a grey area any more but going around a refusal; not done.
librespot's own channels have none left (mercury's `searchview` 404,
spclient's 400/404).

## Decision

1. **Everything forkstify reads from Spotify goes through the librespot
   session**, opened with the sound's credentials by a `Reader`
   (`core/src/spotify.rs`), on first need, again when Spotify drops it.
   No client id of ours, no browser authorization for reading.
2. **No search.** A title is resolved **in its artist's catalogue** — the
   top tracks, then the albums and singles, read by the artist's Spotify
   id. The title must match, its version noise aside; another title is an
   absence, never a guess.
3. **An artist's Spotify id comes from MusicBrainz**: the Spotify page its
   MBID links, or, without an MBID, the one artist of that exact name —
   kept only when Spotify gives the artist the same name.
4. **The free search (`:search`, the app's search) looks in the
   discographies harvested on this computer** where it asked Spotify.
5. **The assistant's step 4, "let forkstify read your library", is
   removed**: the sound's sign-in reads it. The assistant has nine steps;
   the terminal opens no browser at launch any more.
6. **The surface is forkstify's operations, never an address**: a Web API
   strategy with the user's own client id stays possible as a way out,
   behind the same operations. It is not written.

## Consequences

- Nobody's key is borrowed. What remains is librespot's grey area, one
  step further: the session reads the catalog as the official client does,
  where it only played.
- The endpoints are undocumented: Spotify may change them, as it may
  change what librespot plays with.
- A card without a Spotify id, whose artist MusicBrainz does not link to
  Spotify, does not play until the id is pasted on the card (`set_ids`).
- Searching Spotify for a track nobody has harvested is gone; the search
  finds what the catalog and the harvested discographies hold.
- The Web API's state files (`web-refresh-token`, `web-scopes`) are no
  longer read; `src/bin/spike-webapi.rs` stays as the record of the
  September spike.

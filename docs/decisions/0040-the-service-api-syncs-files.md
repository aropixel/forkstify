# 0040 — The service's API syncs files; the app merges

- **Date**: 2026-12-05
- **Status**: accepted

## Context

The service ([0038](0038-the-service-symfony-in-the-repository.md)) keeps
a listener's catalog and syncs their machines. On disk a catalog is small
TOML files: one card per artist in `cards/`, one learned file per artist
in `learned/artists/`, `learned/marks/`, and the discographies. Merging the
learned layer is already written: `forkstify merge-learned` merges a file
three ways — the common ancestor, ours, theirs — counter by counter
([0017](0017-syncing-the-learned.md)).

## Decision

1. **The service syncs files, not a data model.** It stores each file as
   text with a **revision**, and does not understand its counters. **All
   merging is done by the app**, with the same `merge-learned` as the git
   store. Set aside: a structured API (counters as rows, cards as JSON
   fields) merging on the server — the merge written twice, in Rust and in
   PHP, for a website that can read TOML later.
2. **The whole sync is two calls.** The app keeps, per file, the last
   version it got from the service — the common ancestor.
   - `GET /v1/changes?since=<cursor>`: the files changed since the cursor,
     their content included (a few KB each), paginated, and the next
     cursor.
   - `POST /v1/changes`: a list of `{path, base revision, content}`; each
     file is **applied** (a new revision) or **stale** — changed meanwhile:
     the service answers with its current version, the app merges and sends
     again.
   For a card, a stale answer is a conflict shown to the listener. Deleting
   a card means back to the reference's. Each card sent says which version
   of the reference it was based on, so the app can say "the reference
   changed since your edit". Paths accepted: `cards/<slug>.toml`,
   `learned/artists/<slug>.toml`, `learned/marks/<name>.toml`; the old
   `learned/*.json` files are not synced.
3. **An account is one profile's catalog**
   ([0034](0034-profiles.md)): two profiles on a machine are two
   accounts. **One token per machine**: `GET /v1/me` lists the machines,
   one can be signed out; `DELETE /v1/me` deletes the account and
   everything personal in it.
4. **Signing in**: OAuth 2 with PKCE — `/oauth/authorize` (the sign-in or
   sign-up page, in the browser), `/oauth/token` (an access token of about
   an hour, a refresh token per machine), `/oauth/revoke`.
5. **Shared discographies**: the same feed, `GET /v1/discographies?since=<cursor>`,
   and `PUT /v1/discographies/<slug>` with the base revision, checked on
   arrival; the rule that accepts a change is still to settle. **Reading
   them takes an account** — no public reading from the service: it costs
   bandwidth, and the reference repository is the public way.
6. **The frame**: `/v1` in the paths; the app states its version and the
   service may answer 426 to one too old; errors as
   `application/problem+json`, 429 with `Retry-After` past a limit; the
   contract written as OpenAPI in `service/`.

## Consequences

- The server holds no listening logic: a service hosted by someone else
  has nothing of the engine to keep up to date.
- The app gets one sync loop for the service store, beside git's, both
  calling `merge-learned`.
- Discographies harvested on the service reach the public only if they are
  given back to the reference repository — to settle.

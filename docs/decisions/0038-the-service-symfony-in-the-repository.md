# 0038 — The service: Symfony, in this repository, on a VPS of Joel's

- **Date**: 2026-12-05
- **Status**: accepted

## Context

[0037](0037-two-catalog-stores-git-or-the-service.md) settled two catalog
stores, git or the service. The service was planned after the name and
the website ([design/desktop-app-and-website.md](../design/desktop-app-and-website.md),
"a sequence"); Joel, 2026-12-05, wants it **now**, with the getting-started
path, and no website for the time being. The detail and the open
questions are in [design/service.md](../design/service.md).

## Decision

1. **Where**: in this repository, under `service/`, with its own
   container and deployment. The repository being public, the service's
   code is too: its security never rests on hiding it — no secret and no
   infrastructure detail in the repository, ever.
2. **How**: PHP and Symfony (the current LTS), Doctrine, MySQL, JSON over
   HTTP, the contract written once as OpenAPI in `service/`.
3. **Hosted** on a VPS Joel already runs, under a subdomain of a domain
   he already holds; the
   service's address is a setting of the app.
4. **Version 1**: accounts; my added and changed cards; the learned layer
   synced between machines; the discographies shared between every
   account. Patches, public pages and proposing to the reference come
   later.
5. **Signing in** through the browser with PKCE and a local callback —
   no password typed into the app; emails through Mailjet.
6. **The reference catalog** is fetched from GitHub as an archive; the
   service keeps no copy.
7. **On the machine, the same TOML in both stores**; the service store
   syncs over HTTP and works offline with a queue.
8. **Conflicts**: a card changed on two machines is shown as a conflict;
   the learned counters add up.
9. **Discographies are shared**: MusicBrainz data only (0027), the
   Spotify match staying on each machine (0028); checked on arrival, each
   version kept with who sent it.

## Consequences

- Hosting costs next to nothing; Clever Cloud (the note's direction) is
  set aside for now.
- The core gets an HTTP client for the service store, behind the store
  interface of 0037.
- Before code: the API's shape, the tables, how a discography's change
  is accepted, the deployment, the privacy text — in the design note.

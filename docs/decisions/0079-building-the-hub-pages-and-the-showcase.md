# 0079 — Building the hub's pages and the showcase: who computes, with what

- **Date**: 2026-12-20
- **Status**: accepted
- **Completes** [0074](0074-a-public-profile-each-part-switched-on.md) to
  [0078](0078-the-service-is-called-the-hub.md)

## Context

Before building the hub's pages (accounts, the owner's page, the public
profile, hosted patches) and the private showcase, six questions of
means were open. Joel, 2026-12-20, chose among the options.

## Decision

1. **The hub computes what a profile shows**, in PHP: the reference's
   cards, fetched from GitHub at the commit it follows and kept, with the
   account's layer laid over (its cards, its links, its marks), and the
   familiarity. One path for accounts that sync and for git users'
   profiles (0076). The familiarity's formula then exists in Rust and in
   PHP: both are tested on the same cases.
2. **The hub's map is a small Svelte component built by Vite** in the
   hub, taken from the app's map — the same drawing and rules. Node
   enters the hub's tooling, in its containers.
3. **The showcase is built with Astro**, static HTML, **in a new private
   repository** of its own.
4. **A handle and a name, two fields**: the handle makes the address
   (`/@handle`: small letters, digits, hyphens; unique; reserved words —
   `admin`, `api`, `oauth`… — refused), proposed from the name; the name
   shown is free. **The handle can change**; the old address redirects
   and stays reserved for a while, so that patches shared by address
   keep working.
5. **Languages in addresses**: the showcase at `/` in English and `/fr/`
   in French, the browser's language deciding the first visit; the hub
   keeps one address per page in both languages, the language read from
   the browser then kept in a cookie — `/@handle` and patch addresses
   stay unique.
6. **One Signal stylesheet**: its tokens stay in the app; a script copies
   the tokens and the shared pieces into the hub, and a check fails when
   they drift apart. The hub serves the stylesheet; the showcase loads it
   from there.

## Consequences

- The hub gains: the reference's cards in a cache, a catalog reader, the
  familiarity in PHP with tests mirroring the core's, a Vite build for
  the map, the translator configured with English as the source.
- The showcase's repository is to be created (private), with Astro, its
  build and its redirect of `/@handle` to the hub (0077, 7).

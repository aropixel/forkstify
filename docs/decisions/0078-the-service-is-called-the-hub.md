# 0078 — The service is called the hub

- **Date**: 2026-12-20
- **Status**: accepted
- **Renames** the service of [0038](0038-the-service-symfony-in-the-repository.md)
  and every decision after it; their content holds

## Context

The open-source part that keeps accounts, syncs catalogs, shows public
profiles and hosts patches (0038, 0074–0077) was called "the service",
on `service.forkstify.app`. Joel, 2026-12-20, does not like the word
for the address. Weighed: `hub.` (where catalogs, profiles and patches
meet and are shared), `my.` (wrong on someone else's profile), `id.` or
`account.` (sign-in only), `api.` or `sync.` (too technical for pages
to visit), `app.` (mistaken for the desktop app). And whether only the
address changes or the word everywhere: everywhere.

## Decision

1. **The service is the hub**, on `hub.forkstify.app` (the domain still
   provisional, 0076, 3; `hub.forkstify.local` in development).
2. **Renamed everywhere**: the folder `hub/`, the core's module
   `core/src/hub/`, the store `store = "hub"` and the key
   `hub = "<address>"` in `[catalog]`, the tokens in `hub.toml` and the
   state in `hub/` of the profile's state directory, the subcommand
   `forkstify hub sign-in|join|sync|status|sign-out`, the frontier's
   `CatalogChoice::Hub` and `hub` fields, the environment `HUB_OPERATOR`
   and `HUB_CONTACT`, the discographies' branch `hub/discographies-*`,
   the user agent `forkstify-hub`, the words on screen ("hub" in English
   and in French).
3. **No transition**: no profile uses the store yet (checked on Joel's
   machine, 2026-12-20), nothing is released with it.
4. **What stays**: the decisions' file names and text (a decision is
   never changed), the design notes' file names (`design/service.md`,
   `design/service-privacy.md`, linked from those decisions; their text
   says hub), the past entries of `progress.md`, and "service" in its
   other senses — a music service (0026's `audience`), Symfony's and
   Docker's services.

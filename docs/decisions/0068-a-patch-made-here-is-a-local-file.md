# 0068 — A patch made here is a local file; the official patches as a list

- **Date**: 2026-12-18
- **Status**: accepted
- **Completes** [0067](0067-patches.md) on two of the points it left to
  settle

## Context

0067 left open whether the service hosts patches published from the
website, making a patch from "my catalog" in the app, and how the app
shows the official patches — the mockups draw them as a grid
(`App-Patches-Official`) and as a list (`App-Patches-Official-List`).
Joel, 2026-12-18: creating a patch writes a local TOML file; the website
is left aside for now; creating a patch from "my catalog" in the app is
wanted, and needs framing first; the official patches as a list and as a
grid, the list by default.

## Decision

1. **Creating a patch writes a TOML file on the machine**, in 0067's
   format. Sharing it is its author's business: put it at an address
   (a repository, a site) for others to add, or propose it to the
   reference's `patches/` by pull request. The service does not host
   patches; the website's "My patches · published by me" and "Create a
   patch" wait.
2. **The app makes it from "my catalog"** — its framing is to come
   ([design/desktop-app-and-website.md](../design/desktop-app-and-website.md),
   "Making a patch from my catalog"), and nothing of it is coded before.
3. **The official patches show as a list, or as a grid**, a switch on the
   screen; **the list by default**. Both sorted a to z, with no ranking
   (0067, 1).

## Consequences

- No patch endpoint in the service for now; the service only follows
  the reference's `patches/` (0067, 4).
- The patches screen of the app carries the list/grid switch.

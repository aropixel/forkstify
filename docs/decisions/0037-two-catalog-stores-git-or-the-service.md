# 0037 — Two catalog stores: git or the service

- **Date**: 2026-12-04
- **Status**: accepted · **Supersedes**, for the service's accounts only,
  [0008](0008-the-fork-is-the-overlay.md),
  [0016](0016-broad-base-and-on-the-fly-generation.md) (one fork per user)
  and [0017](0017-syncing-the-learned.md); they stay the rule of the git
  store

## Context

The catalog lives in git today: a fork of the reference, or a clone in the
local mode ([0034](0034-profiles.md)), committed into
([0008](0008-the-fork-is-the-overlay.md)), the learned layer synced by
push and pull ([0017](0017-syncing-the-learned.md)). The desktop app aims
at a wider audience, who will not have git, nor want a GitHub account.

The working note [design/desktop-app-and-website.md](../design/desktop-app-and-website.md)
("Storage: layers, not forks", 2026-11-27 and 28) had set the direction of
a hosted service storing catalogs as layers — the reference, the patches,
each account's edits, its learned layer — and dropped git as the service's
storage (a fork per account weighs 50–150 MB with a broad reference). It
also kept git "where it makes sense": the reference, and the autonomous
mode.

Joel, 2026-12-04: the service, **and** for those who want it a catalog
fork in git, as he has now — people who would rather not go through a
service and keep their hand on what they store and how.

## Decision

1. **Two catalog stores, chosen by the user, per profile**
   ([0034](0034-profiles.md)):
   - **git** — a clone on the machine, with the remote of one's choice,
     or none;
   - **the service** — layers: the reference and the shared discography,
     the patches applied in order, my edits (which always win), my
     learned layer.

   The core has both behind one interface; the engine and the interfaces
   do not know which one they read.
2. **TOML is the common language.** Both stores read and write the same
   card, discography and learned files; going from one to the other is an
   export or an import, both ways. Nothing is locked in.
3. **The git store stays complete**: sync between machines, history and
   undo, the pull request to the reference. It **requires neither `git`
   installed** — the core moves to an embedded git library — **nor
   GitHub**: any remote works (a Forgejo, a Gitea, a home server). Only
   proposing to the reference stays tied to the reference's host, or is
   done by hand.
4. **0008, 0016 and 0017 are superseded for the service's accounts
   only.** They remain the rule of the git store: the fork is the
   overlay, one fork per user, the learned layer synced through git and
   merged by counter.

## Consequences

- The work on a git without `git` (an embedded library in place of the
  command line in `fork.rs`, `sync.rs`, `import.rs`, `edit.rs`,
  `releases.rs`, `install.rs`) serves both this decision and installing
  forkstify on a machine with no developer tools — it comes first, and
  needs no service.
- The `gh` calls (making the fork, opening the pull request) become one
  case among remotes, no longer a requirement of the git store.
- Two paths to maintain and test for sync, history and proposals: the
  price of the promise, and the abstraction is justified by its second use
  from the start.
- Patches, being layers composed at load time, can work in both stores;
  in the git store the app fetches the patch itself.
- **To settle later**: whether a git user can be read by the service
  (their public fork's URL given to it) to have a profile page without
  storing there; the sync protocol, authentication and the patch format
  of the service store.

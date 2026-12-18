# 0072 — A patch made here goes in the catalog tree, with both stores

- **Date**: 2026-12-18
- **Status**: accepted
- **Supersedes** [0071](0071-making-a-patch-from-my-catalog.md), 4, for
  the service store only

## Context

0071, 4 put a patch made with the service store in a `patches/` folder
of the profile's data directory, since that store has no fork (0045).
The code wrote it in the catalog tree's `patches/` instead, as with the
git store: the patches page reads the patches there, and a second
folder would have needed a second reading for no gain.

## Decision

With the service store too, a patch made here is written in the
catalog tree's `patches/<slug>.toml`. That tree has no `.git` and
`patches/` is not among the folders the service syncs (0045), so the
file stays on the machine, uncommitted — the privacy 0071 wanted. It
lists under "my patches" when the reference lacks it or holds another
text, as with the git store. The rest of 0071 stands.

## Consequences

- One place for a patch made here, whatever the store; no second
  folder to read.
- With the service store, the file lives beside the reference's
  patches in the tree: should the reference one day publish a patch of
  the same slug, an update of the reference may overwrite it. To watch
  when the service store makes its first patch; no code for it now.
- No address to share with the service store: the file is only on the
  machine (0071 already said the service hosts none, 0068).

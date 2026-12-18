# 0070 — Applied patches live in `learned/patches/`, one file each

- **Date**: 2026-12-18
- **Status**: accepted
- **Completes** [0067](0067-patches.md) (7 to 10: following, the copy in
  `learned/`, freezing, removing) and [0069](0069-the-patch-format.md)

## Context

0067 says an applied patch is kept as a copy in `learned/`, followed or
pinned, frozen when its file disappears, and that the layers go
reference → patches in the order applied → mine. It left open the shape
of that copy, what a patch from an address may bring, and which catalog
stores carry it. Joel settled the three on 2026-12-18, when the patches
went into the core.

## Decision

1. **One file per applied patch: `learned/patches/<slug>.toml`.** The
   file is the patch as applied — 0069's text, kept as it came — then
   its state in an `[applied]` table:

   ```toml
   [applied]
   order = 2          # 1 is laid first; a higher one wins
   follow = true      # follow its updates, or pinned to its version
   source = "reference"   # or the address it was taken from
   ```

   The engine reads only these files: the reference's `patches/` is
   where an official one is found and where its newer versions come
   from, never what plays. A followed official patch takes the newer
   version the catalog carries when the store opens and after an update
   of the reference; a pinned one stays. A patch whose file disappears
   from the reference stays as its copy has it — frozen. Taking a patch
   off removes its file, the others keep their order.
2. **Between two computers**, an applied patch changed on both sides
   keeps the side at the higher version, whole, its state with it; at
   the same version, the side merging. A patch taken off on one side is
   off. The same rule in the git store and in the service store.
3. **A patch from an address brings no cards yet.** It is applied only
   when every artist of its `[artists]` already has a card here;
   otherwise it is refused, and looking inside lists the artists
   missing. Embedded cards (0067, 3) wait for a need. An official patch
   carries no cards (0069, 7): its new artists are in the reference's
   `cards/`; a link of it whose end has no card here — a fork behind
   the reference — is left aside until that card arrives.
4. **Both stores, from the start.** The service syncs
   `learned/patches/` beside `learned/artists/` and `learned/marks/`,
   and its reference archive brings `patches/` with `cards/` and the
   vectors.
5. **A link a patch laid carries the patch's name**, and its reason
   says it: "via the patch After Bristol" (0067, 11). With no `how`, its
   type is `patch` and the reason is that phrase alone.

## Consequences

- `core/src/patch.rs` reads, applies, orders, follows and merges; the
  learned layer weaves the applied patches before my own links, and
  `weave_except` gives my catalog without one patch, to show what it
  changes.
- The frontier: `LookAtPatch`, `ApplyPatch`, `ApplyPatchAt`,
  `RemovePatch`, `MovePatch`, `FollowPatch`, `UpdatePatch`; the
  questions `Patches`, `Patch`, `PatchAt`.
- A followed patch from an address is not fetched by itself yet:
  `UpdatePatch` fetches it again on demand.
- The service's server must accept `learned/patches/` before a service
  profile applies a patch: until it is deployed, it refuses the path.

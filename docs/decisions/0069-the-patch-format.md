# 0069 — The patch format, and patches in the reference

- **Date**: 2026-12-18
- **Status**: accepted
- **Completes** [0067](0067-patches.md) (2: one TOML file) and
  [0068](0068-a-patch-made-here-is-a-local-file.md)

## Context

0067 described a patch — a name, a description, a kind, an author, a
version, cards, links in 0055's shape — without fixing its fields, nor how
the reference holds the official ones. Joel settled both on 2026-12-18,
from an example (`patches/born-bad-records.toml`), before the six starter
patches are written.

## Decision

1. **In the reference, one file per patch: `patches/<slug>.toml`**, its
   file name its slug, beside `cards/` and `discography/`.
2. **The file**:

   ```toml
   format = 1
   name = "Born Bad Records"
   kind = "label"            # label | scene | era | family-tree | style
   by = "forkstify"
   version = 1
   description = "One or two sentences."

   [artists]                 # slug = MBID
   arthur-satan = "e132cae0-ce10-46d2-b695-5101b79d28f7"
   jc-satan = "148283ec-55e2-4469-ae3d-5b54b229c866"

   [[links]]
   from = "arthur-satan"
   to = "jc-satan"
   strength = 5              # 1–5, always set
   how = "member"            # optional
   why = ["the band before his own name"]   # optional tokens (0055)

   [[links]]
   from = "…"
   to = "…"
   removed = true            # a reference link the patch takes away
   ```

3. **`[artists]` is both the patch's roster and its identity**: every
   artist "look inside" lists, linked or not; each slug finds the card in
   this catalog, each MBID finds it in any other (0009). Every slug a link
   names is in it.
4. **A link is read both ways**, like a card's. `strength` is always set,
   except on a removed link. `how` is one of `member`, `collab`, `similar`,
   `family`, `scene`, `influence` — **not `audience`**: a patch is an
   opinion, not what a service reports (0026). `why` holds free tokens, a
   sentence being one token. A link the reference already has with another
   strength is a changed proximity.
5. **`kind` is a closed list**: `label`, `scene`, `era`, `family-tree`,
   `style`. `person` comes with the unofficial patches.
6. **`version` is an integer**, raised by every change; the reference's
   CI refuses a pull request that changes a patch without raising it. No
   date field: git gives it.
7. **An official patch carries no cards.** Its artists that the reference
   lacks enter `cards/` in the same pull request — one card per artist,
   checked by the CI, indexed in the vectors, *to discover* for everyone
   (0053). Cards inside the file (`[cards.<slug>]`, in the card format)
   are for unofficial patches only, which cannot count on the reference.

## Consequences

- `forkstify validate` checks `patches/`: the format, the slugs in
  `cards/` and their MBIDs, the link types, the strengths, the version
  raised against `main`. The catalog's CI lets `patches/` change.
- The vectors do not read patches: the index is untouched by them.
- The six starter patches of 2026-12-18 (Vicious Circle, Born Bad
  Records, Prague and Brno around 2000, French touch family tree, After
  Bristol, Post-punk the long way round) are written in this format, with
  their missing cards, in one pull request on the reference.

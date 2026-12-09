# 0055 — Links are mine: one kind, a private layer, never proposed

- **Date**: 2026-12-09
- **Status**: accepted
- **Supersedes**, for what I do to links: the link edits written into the
  card ([0010](0010-revised-format-links-without-doors.md) keeps the card's
  format) and the connection as a second notion (`ac`, 2026-09-23)

## Context

Joel (2026-12-09), looking at the proposal mockup: *any change to links —
what is called a link today or a connection — should stay private. The
reference's links should only be a starting point: we receive them as the
defaults, and we make them ours by changing them. Changing the reference's
links should stay ultra rare, a specific undertaking. There should be one
kind of link, and links should never go to the reference.*

Until now there were two notions for one intention ("I want these two
artists to follow one another, more or less"): a **link**, typed, in the
card — editing it from the app rewrote the card of the fork, which made it
a card change, proposable, and a card the reference could no longer update
without putting its version aside (0046, 4); and a **connection** (`ac`),
a proximity alone in `learned/`, private, drawn apart on the map.

## Decision

1. **One kind of link** for the listener. A link has, in this order:
   - its **strength**, 1 to 5 — the main criterion, always set;
   - **how they are linked** — optional, one of the catalog's types
     (`similar`, `same-scene`, `member-of`, `influence`…), which names the
     reason of a branch;
   - **why** — optional, free words entered as **tokens** (each one a chip,
     suggested from the tokens already used, compared case- and
     accent-folded): `late-night`, `the voice`, `sunday mornings`.
   The word *connection* goes; the map draws one kind of line.
2. **The reference's links are the defaults.** The card's links are read,
   never rewritten for a link. What I change — a link added, a link of the
   reference removed, its strength, how or why changed — is a **private
   layer** in `learned/artists/<slug>.toml`, a `links` table keyed by the
   other artist (`strength`, `how`, `why`, or `removed = true`), merged
   between machines field by field as the rest of the learned. The engine
   reads the reference's links, then my layer over them.
3. **A link never goes to the reference**: neither `Cp` nor the proposal
   screen (0056) carries one. "Changed by me" is about knowledge only:
   tags, tops, identity, description, new artists, discographies.
4. **What the sources say stays in the card**: a card generated here is
   born with the links its sources give (MusicBrainz relations, Deezer,
   0026), and a new card proposed carries them — an artist must not
   arrive alone in everyone's catalog. What I do to them afterwards is my
   layer, as for any card.
5. **Changing the reference's links is a separate undertaking**, rare: for
   now outside the app, on the reference itself (an edit and a pull request
   on GitHub). A dedicated gesture may come later; not now.
6. **Explaining a branch**: my *why* if I gave one, else *how*, else the
   reference's type, else "your link, strength n". The one-sentence rule
   holds.
7. **Once, on each machine**: the links I wrote into my cards (what my card
   holds beyond the reference's) move into my layer, and those cards go
   back to the reference's links; my connections become links (strength =
   their proximity, no how, no why).

## Consequences

- An update of the reference reaches every card whose links I touched:
  nothing is put aside for a link any more.
- The map, the card and the link editor show one notion; the map may mark
  discreetly a link I changed, with a way back to the reference's.
- `audience` (0026) stays a card's word, out of the map and the vectors;
  promoting one is now a link of mine.
- The keys: `ac` becomes "link to another artist"; the detail goes to
  `docs/keybindings.md` with the code.
- The vectors do not read links: nothing changes there.

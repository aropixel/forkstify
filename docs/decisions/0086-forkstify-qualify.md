# 0086 — `forkstify qualify`: the agent that qualifies the reference

- **Date**: 2026-12-22
- **Status**: accepted
- **Completes** [0085](0085-the-reference-process.md) (points 1 and 5)

## Context

0085 gave the reference an agent that qualifies its cards — genres, top
tracks, links — by reviewed pull requests, and left how to the note.
Four trials on ten cards (2026-12-22, in
[`docs/design/musicbrainz-dump.md`](../design/musicbrainz-dump.md))
compared Opus and Sonnet, one card or several a call, and links picked
from the catalog or named freely. Joel: the links must not be drawn from
the catalog, which would bias them towards his cards and his taste.

## Decision

1. **A command of the CLI, `forkstify qualify`**, run by the maintainer
   on a clone of the reference; the prompt, the check and the writing in
   the core beside `suggest.rs`; Claude Code called as `claude -p
   --safe-mode --tools ""` with a JSON schema — no LLM client in the
   core. On Joel's machine first; a scheduled workflow with an API key
   once the prompt is settled.
2. **Which cards**: those born raw since the last pass — no genre tag,
   or no top, or no link but MusicBrainz's —; on the first pass, every
   card. `--limit` bounds a pass.
3. **Batches of 5, Opus.** Sent once: MusicBrainz's genre vocabulary
   (CC0). Per card: its MusicBrainz facts, records and up to 200 track
   titles. **Nothing from Deezer, and no list of the catalog's artists.**
4. **The answer**: how well the agent knows the artist; 1 to 4 genres
   from the vocabulary; 5 to 10 tops from the card's titles; up to 8
   links named freely — name, country, type (`similar`, `scene`,
   `influence`), strength 3 to 5, why in one sentence; the relations it
   sees (member, own project, family) apart, never written as links; a
   note.
5. **Checked by code**: a genre outside the vocabulary, a top outside the
   titles, a malformed link are dropped and listed. A link's name is
   resolved to a card (name, aliases), else to an MBID through the
   name → MBID index (0085, 6), its country breaking homonyms; an
   ambiguous or unknown name is listed, never guessed.
6. **A link to an artist without a card is written at once**, with the
   slug that artist will have: the engine ignores it until the card
   exists, as it does the graph's gaps today, and it comes alive when
   the card arrives.
7. **Written**: the cards' tags, tops and links (replacing Deezer's),
   the vectors regenerated, one commit per batch on `qualify/<date>`
   with the trailer `Forkstify: qualify <version>`, **one pull request
   per pass**, read card by card — genres, tops, links with their
   reason, what was dropped, the notes, how well each artist is known.
8. **The widening list** beside it: the artists linked without a card,
   how many cards name them, their MBID — what Joel picks from.

## Consequences

- Measured: $0.054 a card at the API's list price, about $28 for the
  first pass over 517 cards, about 35 s a batch; with a subscription,
  quota rather than money.
- The widening's first source (the graph's gaps) is drawn by the agent
  from now on, no longer by Deezer.
- The name → MBID index is needed before the links can be resolved to
  MBIDs; until then, resolution to the reference's cards and the
  unresolved listed.

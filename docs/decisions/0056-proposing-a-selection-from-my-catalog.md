# 0056 — Proposing a selection, from "my catalog"

- **Date**: 2026-12-09
- **Status**: accepted
- **Completes** [0025](0025-the-review-is-the-pull-request.md) (the review
  is the pull request) for the desktop app; links are out of it
  ([0055](0055-links-are-mine.md))

## Context

Proposing to the reference exists only in the terminal: `Cd` shows what the
fork holds beyond the reference, `Cp` sends **all** of it as one pull
request. The desktop app has no screen for it. Joel (2026-12-08) asked
whether "my catalog", which already filters by state, could be that place,
with a filter for his changes; and agreed (2026-12-09) to propose a
**selection** rather than everything, the service store later. Mockup:
"My catalog · changed by me: propose a selection to the shared catalog"
(canvas, 2026-12-09).

## Decision

1. **No new state.** The filter *changed by me* (already in "my catalog")
   is the way in. Provenance is not a state (0053): when it is on, it
   looks in **every** state — a correction on an excluded artist is worth
   proposing too — and the state selector counts the changed cards in each.
2. **A selection**: one box per artist, all ticked by default; untick what
   is taste rather than knowledge. The core commits only the chosen paths
   on the proposal branch (cards and discographies), no longer the whole
   folders.
3. **What changed, in plain words**: the row says it ("1 tag", "top
   tracks", "new artist", "MusicBrainz identity", "discography") and opens
   on the change read as a person reads it — tags as chips, tops before and
   after, a new card as a small sheet — never a diff of lines.
4. **One pull request**, titled from the selection, with an optional word
   for whoever reviews it; proposing again updates the same pull request,
   as `Cp` does.
5. **Git store only** for now: with the service store (0045) the bar says
   it is not there yet. How the service proposes cards is a decision of its
   own, later.

## Consequences

- `Cp` in the terminal keeps proposing everything; the selection is the
  app's until the terminal needs it.
- Undoing a change of mine (back to the reference's card) is a gesture the
  mockup shows and the core does not have yet: to settle with the code.

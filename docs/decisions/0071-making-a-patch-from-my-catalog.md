# 0071 — Making a patch from my catalog

- **Date**: 2026-12-18
- **Status**: accepted
- **Completes** [0068](0068-a-patch-made-here-is-a-local-file.md) (2: the
  framing to come) — with [0056](0056-proposing-a-selection-from-my-catalog.md),
  [0069](0069-the-patch-format.md) and
  [0070](0070-applied-patches-in-learned.md)

## Context

0068 wants the app to make a patch from "my catalog" and left its
framing open. It was framed on 2026-12-18
([design/desktop-app-and-website.md](../design/desktop-app-and-website.md),
"Making a patch from my catalog"), from the website's mockups "Create a
patch" and "My patches · published by me", read for the app; Joel
settled the four open points the same day.

A patch made here is for sharing a slice of my catalog — a scene, a
label, the links I wrote — with someone else, or for proposing it to
the reference as an official patch; not for my own listening.

## Decision

1. **A mode of "my catalog": *make a patch*,** beside *changed by me*.
   One box per artist, none ticked at the start; the filters, the search
   and the state selector work as usual, and "tick all shown" makes a
   tag or a search a starting point. The ticked artists are the patch's
   `[artists]`, with their cards' MBIDs.
2. **The links as I have them.** A link goes in only when both its ends
   are ticked; it is the link as the engine walks it — the reference's,
   the applied patches', mine laid over —, each one untickable in a
   review step. My removal of a reference link between two ticked
   artists goes in as `removed = true`. `audience` never goes in
   (0069, 4); the strength is the proximity as the engine reads it,
   `how` the type, `why` the note's tokens.
3. **A card only here is flagged, not embedded.** A ticked artist whose
   card the reference lacks is marked "its card is only here"; the patch
   is still written, in 0069's format, with no cards. Proposed to the
   reference, that card goes in the same pull request (an official
   patch's new artists enter `cards/`, 0069, 7). 0070, 3 stands: a
   patch from an address still brings no cards.
4. **The file goes in the catalog's `patches/`, committed** — with the
   git store, in my fork: its address is the fork's file, shareable as
   is. It lists among the official ones, marked *made by me*, as a card
   is mine when it differs from the reference's. With the service store,
   which has no fork (0045), it goes in a `patches/` folder of the
   profile's data directory instead. The form: a name, a kind (0069's
   closed list), one or two sentences, `by` (the profile's name by
   default); the slug from the name; version 1.
5. **Its life after.** The file is its own memory: its `[artists]` is
   the selection. "My patches", a section of the patches page, shows for
   each what my catalog would carry now against the file — the reading
   of a patch looked inside —, and "write v2" raises the version
   (0069, 5), the review step showing the links again. Unticked links
   are not remembered.
6. **Proposed from the app**, as 0056 proposes cards: one pull request
   to the reference with `patches/<slug>.toml` and the cards only here
   it needs; proposing again updates the same pull request, the
   reference's CI checking the version raised. Git store only, as 0056.

## Consequences

- The core: build a patch from a selection against the woven catalog
  (links, removals, the cards only here), write and commit it, compare
  a patch made here with what my catalog carries now, and propose it
  with its cards; `forkstify validate` already checks the file.
- The app: the *make a patch* mode of "my catalog", its review step and
  form; "my patches" on the patches page.
- A patch made here and lying in `patches/` is not applied to my own
  catalog by being there: applying stays a gesture (0067).

# 0074 — A public profile, each part switched on by its owner; my links can be published

- **Date**: 2026-12-20
- **Status**: accepted
- **Completes** [0055](0055-links-are-mine.md): publishing is not proposing

## Context

Joel's website mockups in Signal (Claude Design, artifact "forkstify —
listening screen", page "Website · Signal", 2026-12-20) draw a public
profile at `/@name`: the map and the catalog, the tags, the links the
person tied with their words, the patches published, and a page to pick
artists and links from it into a patch of one's own. Two things there
met earlier rules. 0055 makes my links a private layer, never proposed
to the reference. And the map's circles are sized by familiarity, which
comes from what I play, while the site promises that plays are shown to
no one unless I decide so. Joel, 2026-12-20, chose among the options.

## Decision

1. **The profile page is off until its owner turns it on** — "my page is
   public"; off, its address answers "this page is private".
2. **Each part has its own switch** on the owner's page: the tastes (tags
   by number of artists), the map and the catalog, the links tied by me,
   the albums I liked, how familiar each artist is to me, what I played
   lately. The last two come from my listening and are **off by
   default**; so is "the links tied by me".
3. **My links can be published.** With "the links tied by me" on, all of
   them — strength, type and words — show on the profile, and visitors
   can pick them into a patch (0075). **Publishing is not proposing**:
   nothing goes to the reference, no pull request; 0055 holds.
4. **Familiarity off, the map draws every circle the same size** and the
   artist's panel says nothing of it.

## Consequences

- The account stores the profile's settings: a public flag, the switches,
  the name shown and a few words (140 characters).
- The service reads the account's catalog — the reference with the
  account's own layer laid over — to draw the profile (0076).
- A per-link choice was weighed and left aside: heavier to use and to
  build than one switch.

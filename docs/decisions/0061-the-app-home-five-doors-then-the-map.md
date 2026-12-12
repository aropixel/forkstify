# 0061 — The app's home: five doors, then the map

- **Date**: 2026-12-12
- **Status**: accepted. It replaces the desktop app's home (the resume
  block, the door blocks, the collection). The terminal's home is
  unchanged.

## Context

The app's home lists the core's blocks of doors (regulars, never
played, neglected) and the liked collection, with resume as one block
among them. Joel drew three new directions on the Claude Design canvas
*forkstify — listening screen*: the map as the way in (`Home-Map`), five
doors with their reasons (`Home-Doors`), and both together
(`Home-Both`). He kept the third and adjusted it after review
(2026-12-12). The open questions are in
[`docs/design/home-screen.md`](../design/home-screen.md); Joel settled
them the same day.

## Decision

1. **Layout, top to bottom.** The header holds the search (`/`). Below
   it comes a resume bar when there is something to resume. Then five
   doors. Then the map, as "or find your own way in". The map is below
   the fold on purpose. It uses the same component as the map screen,
   which stays a screen of its own.
2. **Resume is a bar, not a door.** It appears only when a journey is
   saved. It shows the track it stopped on and its artist, "paused
   *n* ago · track *at* of *total*", the next fork ("fork in *n*
   tracks", from what is left in the queue), a progress line, and a play
   button (`r`). The saved journey records **when** it was paused: today
   `last.json` writes `"just now"`. **The doors leave out the artist of
   the journey to resume.**
3. **Five doors, numbered 1 to 5**, each a seed, a kind and one sentence
   of why — the home is fork zero. `1`…`5` start from a door, **enter**
   lets forkstify pick (the weighted draw), and "other doors" redraws
   them. **The comfort dial orders the doors** (0012 §4): in the cocoon
   the regular and the neglected come first; wide open, *to discover*
   and *far from your habits* come first. The numbers stay positional.
4. **The kinds, and what the core adds.** Each kind is a reason code at
   the frontier (0033), worded by each interface.
   - **a regular**: exists (`Familiarity`);
   - **not played for a while**: exists (`Neglected { months }`);
   - **far from your habits**: an artist little known or never played,
     *n* links from one you know well. This is new. It is computed from
     the catalog's links and the link layer (0055);
   - **new in my catalog**: an artist added recently. New: `learned/`
     records **the date an artist was added**, from now on. Artists
     added earlier have no date and are never offered by this door;
   - **to discover** (0053): new as a door. It draws among the cards
     nobody has decided on, at their weight (0054).

   A kind with no candidate gives its place to the next kind in the
   comfort order. **"liked, never a starting point" waits**: `learned/`
   starts counting where journeys begin now. The door comes once that
   counter has a few months behind it, taking the regular's place.
   Before that, it would claim that every liked artist was never a
   starting point.
5. **The map is weighed, not filtered** (0054). A circle's opacity
   follows its weight in the draw at this comfort (`Comfort::favours`).
   Nothing is greyed out as "outside the comfort zone". The draw's line
   says how far apart the likeliest and the least likely are. The map
   draws what it shows by default (0053), so **not the artists to
   discover**. A door may propose an artist the map does not draw;
   clicking its name opens the card.
6. **Keys on the home** (the app): `1`…`5` the doors, enter the draw, `r`
   resume. When a session plays, `r` goes back to listening instead.
   While listening, the digits and enter keep their meaning (branches,
   `Auto`).
7. **"the map"**: the header's "my connections" becomes "the map". 0055
   retired the word *connection*.

## Consequences

- The collection (liked artists, by familiarity) leaves the home. The
  map and "my catalog" cover it.
- `Home` at the frontier changes: `resume` gains its pause date and the
  queue's length to the next fork; `blocks` becomes the five doors in
  comfort order. The map's nodes and weights come from the map screen's
  question.
- Two new things in `learned/`, both merged by the 0017 rules: an
  artist's `added` date and a count of journeys started from it.

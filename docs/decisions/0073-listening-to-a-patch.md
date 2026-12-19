# 0073 — Listening to a patch

- **Date**: 2026-12-19
- **Status**: accepted

## Context

A patch (0067) is a set of artists and the links between them: a
label, a scene, an era. Inside one, the app shows what it would change
in my catalog, and "apply this patch" — but nothing to *hear* it. The
question, from Joel: a button that starts a listening tied to the
patch, and how such a journey behaves.

## Decision

1. **"Listen to it"**: a button on a patch inside, beside "apply this
   patch", and a play button on each row of the patches list. The
   desktop app first; the terminal later.
2. **The start**: the first artist is drawn among the patch's, by
   comfort, as the home draws its doors — towards an artist to
   discover wide open, towards a known one in the cocoon.
3. **A journey framed by the patch**: an ordinary journey, its forks
   of three branches, but the branches are built from the patch's
   artists along the patch's links. The listening screen shows the
   frame as a chip — "in *the patch's name*" — whose cross leaves it:
   the journey goes on, unframed, from there.
4. **Artists from outside, mixed in the branches**: no branch leaves
   the patch as a whole. Within every branch, each artist's place may
   go to an artist from outside the patch, so that the mix is natural
   and one never feels shut in.
   - The chance, for each place, slides with the comfort dial:
     `patch_outside_cocoon` (0.10) at comfort 5,
     `patch_outside_open` (0.35) at comfort 0, two numbers of
     `[tuning]` (0023), capped at 0.5 — the patch keeps at least half
     the places.
   - An artist from outside is one step away: tied, by a link in force
     in my catalog (mine included), to the patch artist just before it
     in the branch; drawn by the link's strength and the comfort, as
     any next artist; never an excluded one, the cooldowns as always.
     `patch_outside_hops` (1) lets it reach further.
   - An artist from outside is always followed by a patch artist: the
     branch steps aside, it does not drift.
   - Where no patch artist is free — all of them resting —, an artist
     from outside takes the place: a small patch never loops.
   - It says why it is there: "outside the patch · tied to *name*".
5. **A patch not applied is heard before it is applied**: for the
   journey, its links are laid over my catalog in memory, as 0070 lays
   an applied one; nothing is written. When the journey leaves the
   frame or ends, the chip offers "apply this patch".
6. **What stays**: the plays count as any play (they are real
   listens); hearing an artist to discover does not add it (0053); the
   journey is saved for "resume" with its frame.
7. **The frontier**: `Start` takes a frame beside its seed —
   `within: Patch(slug)` —, and the state carries it, so that every
   interface shows the chip.

## Consequences

- A patch can be tried by ear before it is applied: the point of the
  button.
- The artists to discover in a patch often have no Spotify match yet:
  the background warm-up takes the framed patch's artists first, and
  the first track may take a few seconds.
- Three numbers more on the engine page.
- The terminal has no way into it for now (`:listen-patch` to come).

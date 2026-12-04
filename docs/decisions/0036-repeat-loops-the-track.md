# 0036 — Repeat loops the track that plays

- **Date**: 2026-12-04
- **Status**: accepted

## Context

Joel, 2026-12-04: a repeat button in the desktop app's player, beside
previous, play and next. The core had no notion of repeating, and
[0012](0012-track-rotation.md) says repetition must never be *imposed* —
which a loop asked for by hand is not.

## Decision

1. **Repeat is a loop on the track that plays**, switched on and off: while
   it is on, the track starts again each time it plays through. A toggle,
   not a one-off "play it once more".
2. **It lapses by itself when another track plays** — `Next`, a jump, a
   branch taken now, going back to the previous track. It holds the track,
   not a mode: the next track is never looped unless asked again.
   "Previous" that only restarts the track keeps it.
3. **Every pass counts as a listen** in the learned layer
   ([0014](0014-shape-of-the-learned.md)), as any track played through
   does: looping a track is listening to it.
4. On the frontier ([0033](0033-the-shape-of-the-core-frontier.md)):
   `Command::Repeat { on }`, an intention — repeating it changes nothing —
   refused when nothing plays; `State.repeat` says whether what plays
   loops.

## Consequences

- The app's two players (the full one and the one-line one) carry the
  button, lit while the loop holds.
- MPRIS publishes it as `LoopStatus` — `Track` while the loop holds,
  `None` otherwise — and takes it back: the desktop setting `Track` or
  `None` (`playerctl loop Track`) sends the same command; `Playlist` is
  ignored, a journey does not come back round (Joel, 2026-12-04).
- The terminal takes it on `R`, a bare playback key like `p`, on home
  too, and `:repeat [on|off]` (0013); `⟲` beside the play mark while it
  holds. `r` was set aside — it resumes on home — and `tr` too: the `t`
  gestures follow the highlight (0020), the loop only what plays (Joel,
  2026-12-04).

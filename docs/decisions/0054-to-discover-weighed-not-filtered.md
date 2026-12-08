# 0054 — Artists to discover are weighed, not filtered

- **Date**: 2026-12-08
- **Status**: accepted
- **Supersedes** point 5 of [0053](0053-added-to-discover-excluded.md)
  (the threshold `discover_up_to`)

## Context

0053 let the engine lead to an artist "to discover" only up to comfort 2,
and never above. Joel (2026-12-08) wants something more supple: proposed
at every comfort, through a multiplier one can tune, so that they come up
regularly at comfort 0 and now and then at comfort 5. It is also the
engine's own rule since 0001: comfort leans, it does not forbid.

## Decision

1. **No threshold**: an artist to discover can head a branch, be crossed
   on the way or be a far wander at **every** comfort.
2. **A multiplier in the draw**: wherever the engine draws an artist —
   the heads (graph and leap), the next hop of a walk, `fw`'s far ones —
   the weight of an artist to discover is multiplied by a number that
   slides from `discover_weight_cocoon` (comfort 5) to
   `discover_weight_open` (comfort 0), as the liked tracks' weight does.
   An added artist is multiplied by 1.
3. **Defaults**: ×**0.5** at the cocoon, ×**1** wide open — on top of the
   lean by familiarity comfort already gives (an artist never played
   weighs ×2 wide open and ×0.25 in the cocoon), so: regularly at 0, now
   and then at 5. 0 means never, for whoever wants 0053's strictness back.
4. Both numbers are in `[tuning]` and on the engine page, under "the
   journey". `discover_up_to` is withdrawn.

## Consequences

- The cocoon can surprise with a new artist of the reference; how often
  is the listener's to tune.
- What the listener aims at explicitly (a journey from an artist, `fw` to
  a target, a gap taken) is not weighed at all, as before.

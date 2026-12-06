# 0051 — The engine page applies at once, with an "apply" button

- **Date**: 2026-12-06
- **Status**: accepted
- **Supersedes** points 3 and 4 of [0050](0050-the-engine-page-writes-the-tuning.md);
  completes [0023](0023-engine-numbers-are-tunable.md), whose numbers were
  read at launch only

## Context

0050's page wrote each change into `[tuning]` at once, and the engine took
it at the next launch. Tuning then meant a restart between a change and
hearing its effect. Joel (2026-12-06): apply the numbers without
relaunching, with an "Apply" button.

## Decision

1. **The changes wait on the page** until **apply**: nothing is written
   while you move bars. A bar at the bottom of the page, always in view,
   counts the numbers not applied yet, offers to discard them, and holds
   the button.
2. **Apply writes, then puts in force**: `Command::SetTuning` writes the
   changed lines into `[tuning]` as before (comments kept, refused whole
   when a value is out of its range), then puts the file's numbers in
   force at once. The button is off while a value is in red.
3. **In force means from the next use of each number**: the next draw, the
   next cooldown, the next gesture. What is already drawn is not drawn
   again — the branches on screen stay, the next ones follow the new
   numbers.
4. In the core, `config::tuning()` returns the numbers in force behind a
   lock (an `Arc<Tuning>`) instead of a value fixed for the process; the
   first load of the configuration still sets them, and only `SetTuning`
   moves them afterwards.

## Consequences

- The file stays the truth: what is applied is what the file holds, and
  the next launch starts from the same numbers.
- A number changed by hand in `config.toml` while the app runs is put in
  force at the next apply, or at the next launch.
- The terminal has no apply: it reads the file at launch, as before.

# 0050 — The engine page writes the tuning

- **Date**: 2026-12-06
- **Status**: accepted
- **Completes** [0023](0023-engine-numbers-are-tunable.md)

## Context

0023 made every number of the engine a setting of `[tuning]` in
`config.toml`, read at launch. They could only be changed by hand in the
file. Joel drew a settings page for them ("Settings · the engine", the
mockups), each number told in plain words, and a settings icon in the
header that leads to it and to the setup page.

## Decision

1. **The settings are one icon of the header**, at the right of the
   screens; it opens two pages side by side, **setup** (0045) and
   **engine**. "setup" leaves the screens' list.
2. **The engine page shows every number of `[tuning]`** in eight groups
   (rest, taste, familiarity, the draw, the journey, the adventurous leap,
   Spotify, legacy folded), each with a sentence, its name, its range, its
   default, a bar of steps, − and +, and a small graph where one helps.
3. **Each change is written at once** into `[tuning]`, line by line, the
   file's comments kept (`config::set_tuning`) — only when the whole is
   sane: a value out of its range, or a floor above the ceiling, is shown
   in red and not written. The core refuses the same.
4. **They are in force at the next launch**, as 0023 says: the page says so,
   and counts the numbers written and not yet in force.
5. The frontier: `Question::Tuning` answers the file's numbers, the
   defaults and those in force; `Command::SetTuning { values }` writes.

## Consequences

- Taking back the algorithm no longer needs the file: the page is its
  readable face, the file stays the truth.
- `door_weight`, `door_bonus` and `warm_pause_seconds` are shown folded,
  as legacy: doors left the format (0010), and the warm-up's pause was
  sized for the Web API (0048). Their withdrawal is a question of its own.

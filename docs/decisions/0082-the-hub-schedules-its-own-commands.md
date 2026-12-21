# 0082 — The hub schedules its own commands

- **Date**: 2026-12-21
- **Status**: accepted
- **Changes** how a hosted hub runs its scheduled commands (the hub's
  README, its *Scheduled tasks*)

## Context

The hub has four commands to run on a schedule: `app:reference:pull`
and `app:reference:propose` every hour, `app:forks:read` and
`app:accounts:inactive` every day. Until now the README listed them,
and whoever hosts a hub wrote four entries in their cron. Joel, setting
ours up, asked for Symfony's scheduler instead. Weighed: the four crons
(no dependency); the scheduler with a permanent worker (systemd or
supervisor — root, outside the server's hosting tools, restarted on
every deploy); the scheduler with a short worker started by the cron
every minute.

## Decision

1. **The schedule is in the code**: each command says when it runs,
   with `#[AsPeriodicTask]` beside its `#[AsCommand]` — the pull at :05
   and the proposal at :15 every hour, the forks at 04:10 and the
   inactive accounts at 04:40 every day. Changing it is one commit.
2. **One worker runs it**: `bin/console messenger:consume
   scheduler_default`, started **every minute by one cron entry** with
   `--time-limit=55`. The schedule is `stateful` (its state in a cache
   pool, so a worker takes up where the last stopped) and locked (one
   worker at a time, `LOCK_DSN=flock`); a task missed several times
   runs once.
3. **Three dependencies**, for that need: `symfony/scheduler`,
   `symfony/messenger` (the scheduler's transport only, no other) and
   `symfony/lock`.
4. A host that prefers a permanent worker runs the same command without
   the time limit; nothing else changes.

## Consequences

- The README's table of four commands becomes the one cron entry; the
  commands still run by hand.
- A test checks the four commands are on the schedule.

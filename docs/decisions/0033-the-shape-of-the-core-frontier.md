# 0033 — The shape of the core's frontier

- **Date**: 2026-11-29
- **Status**: accepted — completes
  [0032](0032-the-core-is-a-library-behind-commands.md)

## Context

0032 makes the core a library whose only public surface is serializable
commands, state and events. Today both sides of that frontier are mixed:
the key parser's `Cmd` (`src/keys.rs`) holds intentions (`Fork`, `Encore`,
`Track('l')`, `Comfort(3)`) beside screen mechanics (`Up`, `Down`,
`Escape`, `Pending`, `Typing`, `Help`); the listening session's `Live`
(`src/listen.rs`) holds the journey — catalog, learned layer, past, current
track, queue, pause, comfort, wander — beside the screen's selection,
typed line, overlays and notices. The domain modules themselves (catalog,
engine, learned, sound, Spotify, generation, sync) do not depend on the
interface.

Joel, 2026-11-29: he is the only user for now — no transition layer, no
compatibility kept for other installations.

## Decision

1. **Commands are intentions, never keys**: playback (play, pause, resume,
   next, previous), branches (fork with its *when*, generate a gap, reroll,
   wander, undo the fork, auto), encore, the track and artist gestures
   (like, skip, ban, mark, insert, edit a card, link), the queue (move,
   remove), the session (start from a seed, resume, comfort, undo), the
   catalog (update, propose).
2. **The target is explicit, and the rule of
   [0020](0020-the-target-of-a-gesture.md) is written once, in the core**:
   an interface sends its highlighted row or nothing, and nothing means
   what is playing. The highlight itself stays in the interface.
3. **The core answers with**:
   - **its whole state**, sent at every change — seed, axis (past, current,
     queue, each row with its reason and source), branches and gaps, when
     the fork comes, pause and position, comfort, wander, connections. It
     is small; whole is simpler and sturdier than differences;
   - **events** for what passes — a track starting, a notice, an error, the
     progress of a background job (card generation, harvest, sync);
   - **replies** for what is asked — a search, a discography, a card, why a
     track is here, the catalog's diff: the question is a command with an
     id, the reply an event carrying it — what a daemon will need as is.
4. **Reasons and notices are structured**: a code and its parameters, not a
   sentence. Each interface puts them into words — the terminal in English,
   the desktop app in the profile's language. No English text travels
   beside them: the terminal's wording moves into the terminal.
5. **What stays in each interface**: reading keys and their grammar, the
   highlight and scrolling, typing a `/` or `:` line, the key helper,
   modals, how a list is sorted on screen.
6. **MPRIS and the bar widget are a client of the frontier**, like an
   interface: they read the state and send play or next.
7. **Migration by slices**, the terminal working at every step: playback
   and the queue; branches and encore; the `t` and `a` gestures; catalog
   edits; home and setup; then profiles — one core opened per profile.

## Consequences

- The application becomes a workspace: a core library and the terminal
  binary, the desktop app joining later. The core's internals are public
  while the slices move, and closed once the last one has.
- `suggest.rs` is the one domain module that reaches into the listening
  session: it moves to the frontier with its slice.

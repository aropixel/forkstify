# 0035 — The desktop app: Svelte on the frontier

- **Date**: 2026-12-01
- **Status**: accepted

## Context

Step 3 of the sequence in
[design/desktop-app-and-website.md](../design/desktop-app-and-website.md):
the desktop app in autonomous mode. The spike (`spikes/desktop/`) showed
Tauri and librespot working on Linux and macOS; the core is a library
behind a frontier of commands, state, notices and answers
([0032](0032-the-core-is-a-library-behind-commands.md),
[0033](0033-the-shape-of-the-core-frontier.md)), with profiles
([0034](0034-profiles.md)). Four choices were open before coding.

Joel, 2026-12-01: he will not write the interface's code himself — the
agent generates it — and may edit it by hand to learn. The choice is left
to the agent: the best fit and the most efficient for that.

## Decision

1. **Svelte 5 with TypeScript, built by Vite**, in the build container.
   Compiled, it leaves almost nothing running: a window redrawn every
   second stays light. A component reads as HTML with a little script —
   the easiest to pick up by hand. Weighed and set aside: plain JavaScript
   (it would not hold several screens updating at once), React (heavier,
   more verbose), Vue (close, a little heavier), Leptos (the frontier's
   types shared in Rust, but a slower edit-and-try loop and code generated
   less reliably).
2. **The frontier's types are generated for TypeScript from the core's
   Rust** (`ts-rs` or an equivalent), so the contract cannot drift between
   the two sides.
3. **One thread owns the session**, with its own runtime, as the spike
   does with librespot. The page sends a `Command` as JSON; the thread
   emits three Tauri events: `state` (the whole state, at every change),
   `notice` and `answer`. That is 0032's frontier as it stands — a daemon
   will only swap the pipe.
4. **The app is a member of the workspace**, `app/` (Rust and Tauri) with
   `app/ui/` (Svelte), depending on `forkstify-core` as the terminal does.
   The spike stays as a reference, then goes.
5. **Listening first** — the mockup "Mix 5", the classic playlist — on an
   existing profile; the setup stays the terminal's until the app's first
   launch is built. Then the home, the artist card "C", the album card,
   the first launch, the languages, the packaging.

## Consequences

- The core needs, along the way: the album of each track in the state
  (Mix 5 shows it), a `Link` command, a query for the vector neighbours
  not yet linked, serializable answers (the diff and the proposal are not
  yet).
- The build container gains Node for Vite; the CI builds the app as it
  builds the spike.
- The interface words the notices and reasons itself, in the profile's
  language — English first.

# 0032 — The core is a library, driven by commands and events

- **Date**: 2026-11-29
- **Status**: accepted

## Context

Forkstify is to get a second interface, a desktop app, beside the terminal
one, both on one core
([design/desktop-app-and-website.md](../design/desktop-app-and-website.md)).
Two shapes were weighed:

- **a library**: each interface embeds the core — engine, catalog,
  learned layer, sound — in its own process;
- **a daemon**: the core runs as a background service that plays the music,
  and every interface — the terminal, the desktop app, the bar widget, a
  phone's browser through `forkstify serve` — is a remote control for it.

The daemon brings music that outlives the window, two interfaces on one
listening, a remote from the phone, a home server. It costs a service to
start, find and stop on three systems, a protocol to version and protect,
and debugging across two processes — for needs nobody has yet. Joel had no
preference beyond two criteria: the integration effort, and how hard it
would be to move from one shape to the other later.

The desktop spike (`spikes/desktop/`) already runs librespot this way:
commands in through a channel, events out, the page never calling it
directly.

## Decision

1. **The core is a library, embedded in each interface.**
2. **It is driven only by commands and observed only through its state and
   its events**, all of them serializable. Nothing else of it is public: a
   crate whose only public surface is that frontier, so an interface cannot
   reach inside — no shared mutable state, no references into its
   structures, no callbacks — and the compiler refuses the shortcut.
3. **The daemon comes later, as a transport in front of the same
   frontier**: a local socket or HTTP carrying the same commands and the
   same events, `forkstify serve` among its forms. It is added when a need
   calls for it: a phone as remote, a home server, two interfaces on one
   listening.

## Consequences

- One process per interface; closing the desktop app's window stops the
  music unless it stays in the tray. The terminal and the desktop app are
  not meant to run at the same time on one profile.
- Moving to a daemon is mechanical as long as point 2 holds — a server
  that forwards commands, a stream that sends the events back, the clients
  swapping their channel for that transport. What a daemon needs anyway —
  starting with the system, protecting the local API, keeping daemon and
  clients compatible — is no harder then than now.
- The `:` commands ([0013](0013-keyboard-tuning-measure-or-edit.md)) are
  the natural base of the command set; its shape is the next question.

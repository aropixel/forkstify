# 0034 — Profiles: several people on one computer

- **Date**: 2026-11-29
- **Status**: accepted

## Context

Joel, 2026-11-29: two people of one household, each with their own
catalog and connections, on the same computer — often one system session.
The core is a library driven by commands
([0032](0032-the-core-is-a-library-behind-commands.md),
[0033](0033-the-shape-of-the-core-frontier.md)), whose last slice is
"profiles — one core opened per profile". The direction of
[design/desktop-app-and-website.md](../design/desktop-app-and-website.md)
had sketched them; this settles them for the autonomous mode, with git.

## Decision

1. **A profile has a clone of its own** — its fork, or the local mode for
   whoever has no GitHub account — with its learned layer in it, as 0008
   and 0017 say. A shared clone with a learned layer per profile was set
   aside: one person's listening would end up in another's public fork,
   and their card edits would mix.
2. **One folder per profile in each XDG directory**:
   - `$XDG_CONFIG_HOME/forkstify/profiles/<name>/config.toml`;
   - `$XDG_DATA_HOME/forkstify/profiles/<name>/catalog`;
   - `$XDG_STATE_HOME/forkstify/profiles/<name>/` — librespot's
     credentials, the Web API's token and scopes, the Spotify library
     ([0030](0030-the-spotify-library-stays-on-the-machine.md)), the
     comfort, the pending proposal, the suggestions, the setup's date, the
     journey kept for "resume".

   **Shared by the machine**, in `$XDG_CACHE_HOME/forkstify/`: the
   harvested discographies, the embedding model, the resolution cache —
   universal on one machine, one country.
3. **Choosing**: one profile opens directly, as before; several, a choice
   screen at launch, the last used highlighted. `forkstify --profile
   <name>` skips it. `:profile` switches while listening — the sound
   stopped, the journey kept, a session opened on the other profile —
   and `:profile new <name>` creates one and walks its setup.
4. **The Spotify Connect device is named after the profile**, "forkstify ·
   <name>": the phone says whose credentials it hands over. One profile
   plays at a time, so one device is announced, on port 57500. The bar
   widget and MPRIS show the active profile.
5. **The installation that exists becomes a profile**, moved once at the
   first launch of the version that brings profiles — Joel's is named
   `joel`. A migration for the one user there is, not a compatibility
   layer.

## Consequences

- Every path of the core goes through the active profile, except the
  shared caches.
- The desktop app follows the same layout: a profile is a folder set, the
  frontier opened once per profile.
- The hosted service will carry the profile as an account; the folders
  stay its local cache.

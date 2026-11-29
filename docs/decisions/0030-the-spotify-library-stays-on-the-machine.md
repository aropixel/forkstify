# 0030 — The Spotify library stays on the machine

- **Date**: 2026-11-29
- **Status**: accepted — amends [0014](0014-shape-of-the-learned.md) on
  where the starting familiarity lives

## Context

The setup harvests the listener's Spotify library — liked tracks, liked
albums, followed artists, ticked playlists — into `learned/library.toml`
(`src/library.rs`), and the learned layer reads it as the **starting
familiarity** ([0014](0014-shape-of-the-learned.md)). `learned/` is
committed and pushed with the fork ([0017](0017-syncing-the-learned.md)).
Before it, the Python scripts of `tools/` left `classement.json` and five
`artistes-*.json` there, French names included.

A fork of the public reference is public, and GitHub does not let a fork of
a public repository be made private. So the harvest is published: playlist
ids and names, each artist's Spotify id, liked counts. That is Spotify
Content obtained through the Web API, and the Developer Terms say "*you may
not store, aggregate or create compilations or databases of Spotify
Content*" (IV.3) and "*do not transfer Spotify Content to third parties*"
(IV.2). It is also the listener's library, out in the open without having
been asked.

Found while designing the desktop app and the website
([design/desktop-app-and-website.md](../design/desktop-app-and-website.md)).

## Decision

1. **The harvest of the Spotify library is a local cache, per machine**:
   `library.toml` in the state directory (`$XDG_STATE_HOME/forkstify`,
   else `~/.local/state/forkstify`), beside the tokens and the Spotify
   match. It never goes into the catalog. It belongs to the Spotify
   account, not to the catalog: switching catalog keeps it.
2. **A `learned/library.toml` found in the catalog is moved** there on the
   first read, and the learned layer's next commit records its removal.
   Another machine of the same listener gets that removal from the pull and
   harvests again with `:library` — one gesture, the playlists ticked once
   more.
3. **`classement.json` and the five `artistes-*.json` leave the forks**:
   the library replaced them. The code still reads `classement.json` as the
   seed when no library exists, for a fork that never ran the setup.
4. **The git history is not rewritten.** Rewriting a public repository
   would take a forced push and would not remove the copies already made.
5. **The rest of `learned/` does not move**: the counters of
   `learned/artists/` — plays, likes, skips, by track title — stay in the
   fork and sync as 0017 says. A fork is public, its learned layer with it;
   the README says so. Keeping one's listening private is a matter for the
   hosted service, where it is private by default.

## Consequences

- No Spotify Content is pushed with a fork any more; the Spotify artist id
  of a card stays ([0027](0027-the-discography-is-catalog-material.md)).
- The starting familiarity now differs per machine until each one has
  harvested; the learned counters, synced, take over as one listens.
- The setup's messages name the new place.

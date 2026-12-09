# 0058 — The desktop app speaks French too; a profile page

- **Date**: 2026-12-09
- **Status**: accepted — supersedes [0022](0022-english-interface.md)
  for the desktop app only

## Context

[0022](0022-english-interface.md) put everything the user sees in
English, to reach as many people as possible. The desktop app now has a
listener who would rather read it in French — Joel — and the frontier
already makes a translation cheap: the core says codes, never sentences
([0033](0033-the-shape-of-the-core-frontier.md)), and the app words them
in one place.

At the same time the header was carrying the profile's name and the
sync's state, and the bar of notices has gone to the corner: Joel wants
the header for the screens, and a place where the profile is read and
changed — the language among it.

## Decision

1. **The desktop app can be read in English or in French.** English
   stays the original and the default; French is a translation. The
   terminal, the command line and the Omarchy widget stay in English.
2. **The core does not change for it**: it keeps sending codes. The
   app's words go through one function, `t()`, keyed by the English
   sentence itself, with a dictionary per language (`app/ui/src/lib/i18n`).
   A sentence missing from a dictionary shows in English — nothing ever
   shows empty. No dependency.
3. **Not translated**: what the catalog holds (names, tags, a link's why,
   a card's text — the catalog is shared, in English), the commits the
   app writes, the repository (code, documentation, decisions:
   [0024](0024-everything-in-english.md) holds).
4. **The language is a setting of the profile**: `[interface] language =
   "en" | "fr"` in its `config.toml`, changed on the profile page and in
   force at once, without a relaunch.
5. **A profile page, first of the settings** (profile · setup · engine),
   reached by the gear: the profile's name and folders, the other
   profiles and the way to switch (forkstify closes as the window would,
   then opens again on the one chosen), the catalog's store and remotes,
   the sync's last word with *sync now*, what is mine (links, top tracks)
   and the artists' three states counted, the Spotify device, the
   language. Setup's steps are not repeated there.
6. **The header loses the profile and the sync**: the sync shows on the
   gear only when it failed — a red dot, its why on hover.

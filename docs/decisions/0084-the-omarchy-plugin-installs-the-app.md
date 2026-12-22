# 0084 — The Omarchy plugin installs the desktop app

- **Date**: 2026-12-22
- **Status**: accepted
- **Changes** [0021](0021-the-repository-is-the-omarchy-plugin.md) §2:
  what the plugin installs and launches

## Context

`omarchy plugin add` followed by the bar's "Install" put the terminal
interface on the PATH: 0021 was written before the desktop app existed.
The showcase's install page gives that command, and Joel wants it to
give the app. No release carried the app: `release.yml` built the
terminal only, and the showcase said the app was in no release yet.

## Decision

1. **Every release carries the desktop app** beside the terminal:
   `forkstify-app-<version>-x86_64-linux.tar.gz` (the binary and the
   licence), built by `release.yml` in `app/Dockerfile`'s base, checked
   by the same `SHA256SUMS`, which now covers every archive. The app's
   version follows the release (`bin/release` sets `app/Cargo.toml`,
   `tauri.conf.json` carries none).
2. **The plugin's "Install" installs the app**: `omarchy/install.sh`
   fetches and checks the released archive, else builds with
   `app/build`, puts `forkstify-app` in `~/.local/bin`, and an entry with
   its icon in the app launcher. It says so when WebKitGTK 4.1 is
   missing (the window's), and exits 3 so the bar shows it.
3. **The terminal stays one flag away**: `install.sh --tui`, the same
   way as before. The AUR package stays the terminal's.
4. **The bar launches the app** (`omarchy-launch-or-focus` on its window
   class, `forkstify-app`). "Show forkstify" focuses whichever window
   plays — the app's or the terminal's —, and a "Terminal" button stays
   when the terminal is the only one installed. Both speak MPRIS as
   `forkstify`: the widget watches them the same way.

## Consequences

- The next release (0.3.0) is the first that the plugin can install the
  app from; until then "Install" falls back to the container build.
- The showcase's Omarchy card says the plugin installs the app, and
  stops saying the app is in no release once the latest release carries
  it.
- `bin/dev-install` still links the terminal: the developer's machine
  keeps `app/dev` for the app.

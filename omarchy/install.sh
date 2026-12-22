#!/usr/bin/env bash
# Put forkstify on the PATH. Run by the bar widget's "Install" button, from
# the plugin directory (the clone `omarchy plugin add` made), or by hand.
#
# The **desktop app** by default (0084): `forkstify-app` in ~/.local/bin, an
# entry in the app launcher and its icon. The terminal interface stays one
# flag away. A **released binary** either way: no Docker, no Rust toolchain
# (Joel, 21/09/2026). The container build stays for developers, for
# architectures without an asset, and whenever the download cannot be
# trusted.
#
#   install.sh                     the app: released, else the container build
#   install.sh --tui               the terminal interface, the same way
#   install.sh --from-source       the app's container build, always
#   install.sh --tui --from-source the terminal's container build, always
#
# Exits 3 when the app is installed but WebKitGTK is missing, so the bar
# shows that line rather than "installed".
set -euo pipefail
cd "$(dirname "$0")/.."

REPO="aropixel/forkstify"
BINDIR="$HOME/.local/bin"
TMP=""

say() { printf '%s\n' "$*"; }
warn() { printf '%s\n' "$*" >&2; }
cleanup() { if [ -n "$TMP" ]; then rm -rf "$TMP"; fi; }  # never fails: set -e would make it the exit code
trap cleanup EXIT

tui=false
source_only=false
for arg in "$@"; do
  case "$arg" in
    --tui) tui=true ;;
    --from-source) source_only=true ;;
    *) warn "usage: install.sh [--tui] [--from-source]"; exit 2 ;;
  esac
done

if $tui; then
  cmd="forkstify"        # the binary, and the release asset's prefix
  built="target/release/forkstify"
else
  cmd="forkstify-app"
  built="target/app/release/forkstify-app"
fi
BIN="$BINDIR/$cmd"

# Installed by a package manager (the AUR package, say)? Leave it alone.
already_packaged() {
  local found
  found=$(command -v "$cmd" 2>/dev/null) || return 1
  case "$found" in
    "$BINDIR"/*) return 1 ;;
    *) say "$cmd is already installed by a package: $found"; return 0 ;;
  esac
}

version_wanted() {
  sed -n 's/.*"version"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' manifest.json | head -1
}

from_release() {
  [ "$(uname -m)" = "x86_64" ] || { warn "no released binary for $(uname -m)"; return 1; }
  command -v curl >/dev/null 2>&1 || { warn "curl missing"; return 1; }
  command -v sha256sum >/dev/null 2>&1 || { warn "sha256sum missing"; return 1; }

  local version name base
  version=$(version_wanted)
  [ -n "$version" ] || { warn "no version in manifest.json"; return 1; }
  name="$cmd-$version-x86_64-linux.tar.gz"
  base="https://github.com/$REPO/releases/download/v$version"

  TMP=$(mktemp -d)
  say "fetching $cmd $version…"
  curl -fsSL "$base/$name" -o "$TMP/$name" || { warn "download failed"; return 1; }
  curl -fsSL "$base/SHA256SUMS" -o "$TMP/SHA256SUMS" || { warn "no checksums published"; return 1; }

  # the binary is only as trustworthy as its checksum: never install past a
  # mismatch, build from source instead
  ( cd "$TMP" && grep -F " $name" SHA256SUMS | sha256sum -c --status - ) || {
    warn "checksum mismatch for $name — refusing it"
    return 1
  }

  tar -xzf "$TMP/$name" -C "$TMP" "$cmd"
  mkdir -p "$BINDIR"
  install -m755 "$TMP/$cmd" "$BIN"
  say "$cmd $version installed: $BIN"
}

from_source() {
  command -v docker >/dev/null 2>&1 || {
    warn "docker missing — \"omarchy install docker\", then try again"
    return 1
  }
  say "building in a container (a few minutes the first time)…"
  if $tui; then bin/build; else app/build; fi
  mkdir -p "$BINDIR"
  ln -sf "$PWD/$built" "$BIN"
  say "$cmd installed from source: $BIN"
}

# The app in the launcher: an entry and its icon, pointing at what was just
# installed. StartupWMClass is the window's class, the binary's name.
desktop_entry() {
  local data="${XDG_DATA_HOME:-$HOME/.local/share}"
  mkdir -p "$data/applications" "$data/icons/hicolor/128x128/apps"
  install -m644 app/icons/128x128.png "$data/icons/hicolor/128x128/apps/forkstify.png"
  cat >"$data/applications/forkstify.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=forkstify
Comment=Music by branches, wired to Spotify
Exec=forkstify-app
Icon=forkstify
Terminal=false
Categories=AudioVideo;Audio;Player;
StartupWMClass=forkstify-app
EOF
  if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database -q "$data/applications" 2>/dev/null || true
  fi
}

if $source_only; then
  from_source
else
  already_packaged || from_release || { say "falling back to the container build"; from_source; }
fi

case ":$PATH:" in
  *":$BINDIR:"*) ;;
  *) say "note: $BINDIR is not on your PATH" ;;
esac

if ! $tui; then
  desktop_entry
  # the window is WebKitGTK's: without it the app does not open. Not
  # `grep -q`: it stops reading, ldconfig dies of SIGPIPE, and pipefail
  # calls the library missing.
  if ! ldconfig -p 2>/dev/null | grep 'libwebkit2gtk-4\.1\.so\.0' >/dev/null; then
    if command -v pacman >/dev/null 2>&1; then
      warn "installed, but the app needs WebKitGTK: sudo pacman -S webkit2gtk-4.1"
    else
      warn "installed, but the app needs WebKitGTK 4.1 (libwebkit2gtk-4.1) from your distribution"
    fi
    exit 3
  fi
fi

# Build environment for the desktop app (0035): the application's image
# plus WebKitGTK (Tauri's webview on Linux), Node for the Svelte page, and
# the Tauri CLI for bundles. macOS and Windows come from the CI.
#
#   app/build          → the page (npm), then the binary (cargo, release)
#   app/build bindings → the frontier's TypeScript types, from the core
FROM rust:1-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
       pkg-config libasound2-dev g++ git make perl file nodejs npm \
       libwebkit2gtk-4.1-dev libsoup-3.0-dev libjavascriptcoregtk-4.1-dev librsvg2-dev libssl-dev \
    && rm -rf /var/lib/apt/lists/*

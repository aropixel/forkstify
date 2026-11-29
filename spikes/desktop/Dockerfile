# Build environment for the desktop spike, Linux side: the application's
# image plus WebKitGTK (Tauri's webview on Linux) and the Tauri CLI. The
# macOS and Windows builds come from the CI (.github/workflows/desktop-spike.yml).
#
#   spikes/desktop/build            → cargo build --release (binary to run on the host)
#   spikes/desktop/build tauri icon ../app-icon.png
FROM rust:1-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
       pkg-config libasound2-dev g++ git file \
       libwebkit2gtk-4.1-dev libsoup-3.0-dev libjavascriptcoregtk-4.1-dev librsvg2-dev libssl-dev \
    && rm -rf /var/lib/apt/lists/* \
    && cargo install tauri-cli --version "^2" --locked \
    && rm -rf /usr/local/cargo/registry

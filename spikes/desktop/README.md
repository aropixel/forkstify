# Desktop spike

Step 1 of the sequence in
[`docs/design/desktop-app-and-website.md`](../../docs/design/desktop-app-and-website.md):
**does forkstify's sound brick run inside a Tauri window on Linux, macOS
and Windows?** A throwaway project, apart from the application — its build
does not see it.

One window, five things to prove on each system:

1. **It builds and bundles** — Tauri 2 and librespot 0.8 (rodio backend).
2. **The phone finds it** — zeroconf discovery: "forkstify spike" appears
   in Spotify's device list on a phone on the same network, and picking it
   hands over the credentials. The phone then connects to the app on
   **TCP port 57500**, which a firewall must let in: on Windows it asks;
   on a Linux with ufw (Omarchy's default), allow it from the local
   network, e.g. `sudo ufw allow from 192.168.0.0/16 to any port 57500 proto tcp`.
3. **A session opens** from the cached credentials.
4. **Sound comes out** — CoreAudio, WASAPI, ALSA.
5. **The bridge works** — commands from the page, player events back.

Spotify Premium is required, as for forkstify.

## Getting it

- **macOS and Windows**: from the CI. Each push to `spikes/desktop/` runs
  [`desktop spike`](../../.github/workflows/desktop-spike.yml) (or run it
  by hand from the Actions tab); the bundles are the run's artifacts. They
  are **unsigned**:
  - macOS: open the `.dmg`, drag the app to Applications, launch it once,
    then System Settings › Privacy & Security › **Open Anyway**. If the
    button is missing: `xattr -dr com.apple.quarantine "/Applications/forkstify-spike.app"`.
  - Windows: run the installer; at "Windows protected your PC", **More
    info** › **Run anyway**.
- **Linux**: `spikes/desktop/build` builds it in a container (WebKitGTK and
  the Tauri CLI inside); the binary is
  `spikes/desktop/src-tauri/target/release/forkstify-desktop-spike` and runs
  on the host (it needs `webkit2gtk-4.1`).

## Trying it

1. **connect from the phone**, then pick "forkstify spike" in Spotify's
   device list on the phone. The log says `✓ credentials received`.
2. **open the session**: `✓ session open`.
3. **play**: A Forest by default, or any `spotify:track:` uri. The log
   follows the player: loading, playing, paused.

What to note for each system: which step failed, the log's last lines, and
for step 4 whether the sound came out.

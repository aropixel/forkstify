# 0083 — Whether the phone reaches this computer, watched

- **Date**: 2026-12-22
- **Status**: accepted
- **Changes** the sound's phone way, in the app's assistant (step 3) and
  in the terminal (its setup step and its not-connected home)

## Context

Joel, connecting the sound again from his phone, did not see forkstify
among the devices. The kernel log told why: the phone (192.168.1.20)
had found forkstify over mDNS and its connections to the discovery's
port, 57500, were dropped by ufw — the rule let in on 2026-11-29 was
gone. Nothing on screen could have said so: the assistant only offered
a fixed text naming two usual reasons.

What forkstify can know without root: ufw's own configuration
(`/etc/ufw/ufw.conf`, readable) and whether firewalld runs, but never
the rules themselves; the kernel log on some systems, ufw's lines only;
and what reaches the process itself. ufw's default rules accept mDNS
(`before.rules`), so the usual failure is exactly Joel's: found, then
turned away.

librespot keeps its discovery server and its mDNS responder to
itself — the responder's handle cannot be built from outside, so no
proxy in front of the server can be announced in its place.

## Decision

1. **The symptom is the signal**, whatever the firewall: a device that
   asks the network for Spotify devices and never connects to the
   discovery's port within six seconds was turned away. Watched beside
   librespot, in `core/src/reach.rs`:
   - a passive socket on the mDNS group (bound to 224.0.0.251:5353, so
     it only gets what is sent to everyone), reading the queries for
     `_spotify-connect._tcp.local` and who sent them;
   - the process's own connections to the port, read in
     `/proc/net/tcp` and `tcp6` every 200 ms — a connection a firewall
     drops never shows there.
   This computer's own addresses are left out: its queries come back
   from every interface, Docker bridges and VPNs included.
2. **Three states, told once each** as they change — `Seen` (a device
   is looking), `Blocked` (it found forkstify and cannot reach it) and
   `Reached` (it connected: only the pick is left) — through
   `sound::discover_watched`, as `SetupProgress::Phone` to the app and
   to the terminal's screens. Each interface words them (0033).
3. **The firewall found only chooses the command shown**: ufw (its
   configuration says `ENABLED=yes`) or firewalld (active for systemd);
   the rule names the private block of this computer's address
   (`10.0.0.0/8`, `172.16.0.0/12`, `192.168.0.0/16`). No firewall
   recognized: the port and "your firewall's settings", in words.
4. **A command to copy, never a change made by forkstify**: no
   `pkexec`, no button that opens the port. The browser's way stays
   offered beside it — it needs no port at all.
5. **No kernel log read**: ufw's lines only, and readable or not
   depending on the system.
6. **Linux only**: elsewhere the watch says nothing, and the plain help
   stays. When the tables cannot be read, no firewall is ever blamed.

## Consequences

- The assistant's waiting box follows the state: "a device is looking
  for forkstify…", "your phone sees forkstify — choose it", or a red
  box naming the firewall with its command and a copy button. The
  fixed "my phone doesn't show forkstify" text stays, for a phone never
  seen.
- The terminal's setup step and its not-connected home show the same
  states, the command on its own line.
- A phone that only speaks mDNS over IPv6 is never seen: the plain help
  still names both reasons, the network and the firewall.
- One more direct dependency, `socket2` (already in the tree through
  tokio), for the mDNS socket's options; tokio's `net` feature.

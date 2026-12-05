# 0044 — How the service accepts a discography

- **Date**: 2026-12-05
- **Status**: accepted

## Context

A discography sent by one account reaches every account
([0038](0038-the-service-symfony-in-the-repository.md)), so the service
cannot take it on faith. [0041](0041-the-reference-is-the-top-of-the-pyramid.md)
set the frame — the service takes in automatically only what adds, the
reference's review is the real gate, the reference wins — and left the
rule itself to settle. [0042](0042-the-service-tables.md) gave
`discography_version` three statuses: `current`, `superseded`,
`rejected`.

## Decision

1. **Checked on arrival**, refused (422) otherwise: the file reads as
   TOML; `format = 1`; `artists` a list of MBIDs; each `[[release]]` has
   only 0027's fields — `mbid` (an MBID), `title` (not empty), `type`
   (`album`, `ep` or `single`), `date` (`YYYY`, `YYYY-MM`, `YYYY-MM-DD`
   or empty), `spotify` (optional, a 22-character id), `tracks` (`n`,
   optional `disc`, `title`, `mbid`); no release twice; no other field;
   1 MB at most.
2. **Accepted at once**, and shared with every account: an artist the
   service has no discography for yet; or **a pure addition** — every
   release of the version in force is still there, unchanged, and the
   new version only adds releases (0027's new releases) or MBIDs to
   `artists` (0029's projects).
3. **Anything else is held, not refused**: a fourth status, **`pending`**,
   added to 0042's three. A held version is not served to anyone; it goes
   into the service's next pull request to the reference (0041), and if
   the reference merges it, it comes back down and comes into force. A
   correction reaches everyone through the review; a broken client
   cannot damage anyone else's.
4. **Following the reference**: the service takes in a reference file
   **when it changed in the reference** since the service last took it —
   then it comes into force, whatever the service had (the reference
   wins). A file the reference did not touch leaves the service's
   additions in place, so that they can still be proposed up. A file
   removed from the reference is left as it is.
5. **The API** is 0040's: `PUT /v1/discographies/<slug>` with the base
   revision — `applied`, `pending`, or `stale` with the version in force;
   `GET /v1/discographies?since=<cursor>` the versions in force, the
   cursor being the version's id.
6. TOML is read in PHP with **`devium/toml`** (1.1.2, 2026-11-20, TOML
   1.0); `yosymfony/toml`, unmaintained since 2018, set aside.

## Consequences

- `discography_version.status` takes `current`, `superseded`,
  `rejected`, `pending`.
- Pushing up (the pull request every 50 files) comes in the next slice:
  it needs a GitHub account and a token for the service.

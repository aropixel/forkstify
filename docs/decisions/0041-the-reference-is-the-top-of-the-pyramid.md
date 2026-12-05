# 0041 — The reference catalog is the top of the pyramid

- **Date**: 2026-12-05
- **Status**: accepted

## Context

The service shares discographies between its accounts
([0040](0040-the-service-api-syncs-files.md)), and reading them takes an
account: the public way is the reference repository. But what the
service's listeners harvest would reach the service only, never the
reference — nor the listeners of the git store. Joel, 2026-12-05: the
reference catalog on GitHub is the top of the pyramid; the service feeds
it, and it flows back down to the service and the listeners.

## Decision

1. **Down**: the service follows the reference. On each of its updates,
   it fetches the archive and updates its shared discographies; the apps
   of the service store keep one source, the service's feed. The
   reference's cards are still fetched from GitHub by the app (0038).
2. **Up**: the service opens a **pull request on the reference every 50
   files** — discographies new or completed on the service and not yet in
   the reference — in one batch. The review stays the pull request
   ([0025](0025-the-review-is-the-pull-request.md)), with the catalog's
   CI checking the files.
3. **The reference wins**: where it differs from the service, its version
   replaces the service's. On its own side the service takes in
   automatically only what adds (checked on arrival); the real gate is the
   pull request's review. A version merged into the reference comes back
   identical: nothing to merge.
4. **Discographies only in version 1.** Proposing listeners' cards through
   the same channel comes later.
5. The service knows where each version comes from — the reference (and
   its commit) or an account — and proposes only what the reference does
   not have.

## Consequences

- The listeners of the git store get what the service's listeners
  harvested, through the reference, with no call to MusicBrainz.
- The service needs write access to the reference to open pull requests
  — a GitHub App or a token limited to that repository, in the server's
  environment, never in the repository; it never pushes to `main`.
- A service hosted by someone else has this as a setting: off by default,
  or towards the repository of their choice.
- Signing up says that what one sends may end up in the reference, under
  CC0 ([0031](0031-the-catalog-is-cc0.md)) — MusicBrainz data already is.
- Below 50 files, a harvest waits for the next batch; a time limit can be
  added if it waits too long.

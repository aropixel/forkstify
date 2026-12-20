# 0076 — The website: accounts, profiles for git users, the CC0 line, the address a setting

- **Date**: 2026-12-20
- **Status**: accepted
- **Completes** [0037](0037-two-catalog-stores-git-or-the-service.md) on the
  point it left to settle (a git user's profile page), and
  [0038](0038-the-service-symfony-in-the-repository.md) on the website

## Context

The website mockups in Signal (2026-12-20) draw a home, creating an
account and signing in, a public profile, the owner's page and picking
into a patch. Questions came with them: whether a user whose catalog
lives in a git repository has a profile, where the consent for the
shared discographies (0044) goes now that the sign-up form drops its
box, and the site's address while the name is provisional. Joel,
2026-12-20, chose among the options.

## Decision

1. **A git user gets a profile through a light account**: a name and an
   email, no sync, and the address of their public fork pasted in it. The
   service reads the fork again regularly and draws the same profile, with
   the same switches (0074), as an account that syncs.
2. **The CC0 consent becomes a line**, in the terms and under the
   "create my account" button: the discographies sent join the public
   domain (CC0). They are MusicBrainz data, already CC0; the box goes.
3. **The site's address is a setting of the service**, never written in
   the templates. `forkstify.app` in the mockups is an example; the name
   and the domain stay to be chosen.

## Consequences

- To build: reading a public git repository from the service (a clone or
  its archive, kept in a cache, refreshed), and the reference's cards on
  the service, to lay an account's layer over them.
- The terms page is written, with the CC0 line in it; the sign-up form
  loses its box.

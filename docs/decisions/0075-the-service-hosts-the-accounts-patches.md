# 0075 — The service hosts the accounts' patches, each at its address

- **Date**: 2026-12-20
- **Status**: accepted
- **Supersedes** [0068](0068-a-patch-made-here-is-a-local-file.md), point 1,
  for the service only: "the service does not host patches". A patch made
  in the app stays a local file.

## Context

The website mockups (2026-12-20) show patches published on a profile and
a page that picks artists and links from someone's catalog into a patch
of one's own. 0068 had left the website aside and said the service hosts
no patch. 0067 already lets the app apply any patch from its address.
Joel, 2026-12-20, chose to host them.

## Decision

1. **The service hosts patches made by accounts**, each at a stable
   address under its owner's profile (`<site>/@name/patches/<slug>.toml`),
   in 0069's format. **The app opens it as any patch from its address**
   (0067, 5): no new mechanism in the app.
2. **Picking from a catalog needs an account.** The patch made goes into
   the account of whoever picks, private until they publish it; the page
   gives its address to copy. A `forkstify://` link opening the app
   directly may come later.
3. **The patch carries the cards the reference does not have**, as a
   patch made from "my catalog" does (0071), so that 0070's rule — applied
   only when all its artists have cards — is met.
4. **It is a copy** of the catalog as it was when picked: it does not
   follow the original's later changes. Its author publishes a new
   version (0069's integer `version`) to change it.
5. A published patch shows on its author's profile, under "patches
   published"; unpublished, its address answers "not found".

## Consequences

- The service gains patch storage and an endpoint serving the TOML file.
- The picking page builds the patch from the profile's catalog (0074, 0076);
  links between two ticked artists come ticked, a link ticked brings the
  artist at its other end.

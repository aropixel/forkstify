# 0077 — The showcase and the service, apart: two domains, private and open

- **Date**: 2026-12-20
- **Status**: accepted
- **Completes** [0038](0038-the-service-symfony-in-the-repository.md) and
  [0076](0076-the-website-accounts-and-git-profiles.md); replaces the
  direction "the account's pages under the website's domain" of
  [design/service.md](../design/service.md)

## Context

The website mockups in Signal (2026-12-20) mix two things: a showcase —
the home, the pages that describe forkstify, the download — and the
service's pages — accounts, the owner's page, public profiles, hosted
patches. The service is open source in this repository so that anyone
can run their own (0038). The showcase is Joel's: he alone decides what
it says. The service was meant for `service.forkstify.app`, the showcase
for `forkstify.app`. Joel, 2026-12-20, chose among the options.

## Decision

1. **Two things, apart.** The **showcase** on the main domain
   (`forkstify.app` in the mockups, the name still provisional): the home,
   the descriptive pages, the download. **Private**: its source lives with
   the private deployment, not in this repository. The **service** on its
   subdomain (`service.forkstify.app`): sign up, sign in, the owner's
   page, public profiles, hosted patches, the API, OAuth, privacy and
   terms. **Open source**, in `service/`.
2. **The showcase is a static site**, in English and French, with no
   database and no session; "download" reads the latest GitHub release.
3. **The account's pages stay on the service's domain.** The session lives
   in one place, and a self-hosted service has everything under one name.
4. **They link both ways.** The showcase's "create an account" and "sign
   in" lead to the service; the service's header leads back to the
   showcase, whose address is a setting (0076, 3) — a self-hosted
   instance gives its own, or none.
5. **Privacy and terms belong to the service**: they depend on who runs
   the instance (0043). The showcase links to them.
6. **The service keeps a neutral home of its own** — which instance this
   is, who runs it, sign in, create an account —, enough for a
   self-hosted one.
7. **Public profiles have a short address on the main domain**:
   `forkstify.app/@name` redirects to `service.forkstify.app/@name` — one
   rule in the private deployment. A self-hosted instance needs none.
8. **One look**: the Signal stylesheet lives in the open service; the
   showcase reuses it.

## Consequences

- In this repository, the website work is the service's: its pages in
  Signal, FR/EN through Symfony's translation component, its neutral home,
  the profile, the owner's page, patches. The mockup "Website · home" is
  built in the private showcase.
- The service needs two addresses in its configuration: its own and the
  showcase's (optional).
- One application answering on both names, with the private home laid
  over at deployment, was weighed and left aside: private content would
  mix into the open app's deployment, and every change to the showcase
  would redeploy the service.

# 0045 — The service store in the core

- **Date**: 2026-12-05
- **Status**: accepted

## Context

[0037](0037-two-catalog-stores-git-or-the-service.md) gave a profile two
catalog stores, git or the service; [0038](0038-the-service-symfony-in-the-repository.md)
to [0044](0044-how-the-service-accepts-a-discography.md) built the
service. The core only knows git: the learned layer's sync lives in
`sync.rs`, the comparison with the reference in `fork.rs`, and each gesture
commits on its own — an edit, an import, a card generated for the library,
a discography harvested. This decision says how the core uses the service
instead, for a profile that chose it.

## Decision

1. **Chosen per profile**, in its `config.toml`: `[catalog] store =
   "service"` and `service = "<address>"` (the address a setting, 0038).
   Absent, the store is git. One account per profile (0040).
2. **The same tree on disk, with no `.git`**: `cards/`, `catalog.toml`,
   `vectors/`, `discography/`, `learned/`.
   - **The reference's cards, `catalog.toml` and vectors come from
     GitHub as an archive** (0038), with no git. A **pristine copy** of
     the reference is kept beside the catalog: it tells my cards from
     the reference's, and an update replaces only the files I have not
     changed.
   - **The discographies come from the service's feed** (0041).
3. **The sync state lives in the profile's state directory**: the feed's
   cursor, and for each file the revision and the content last received
   from the service — the common ancestor. A local change is a file that
   differs from its ancestor: no queue to keep, and offline works by
   itself (the "queue" of 0038 is that comparison).
4. **The rhythm of git's** (0017): a whole round at start and on `:sync`
   (what the service has, then what is mine), what is mine sent every ten
   minutes and on exit. The gestures that commit go through **one test of
   the store**: with git they commit; with the service they do nothing —
   the next round sends the file. A harvested discography is also sent at
   once (`PUT /v1/discographies`), and again at the next round if it did
   not go.
5. **Merges**:
   - the learned counters through `merge_artist` (ancestor, mine, the
     service's), with no git;
   - **a card or a mark file changed on both sides: mine stays on disk,
     the service's is kept aside** and a notice says the card was changed
     on another computer. Neither is sent until it is settled; the screen
     that settles it (keep mine, take the other) is a later slice.
6. **The vectors are not synced**: each machine vectorizes the cards it
   receives that have no vector, or whose text moved. Same model, same
   vector (0019).
7. **Signing in**: the browser opens the service's sign-in page; the code
   comes back to `127.0.0.1` on a free port, with PKCE (0040). The tokens
   go into `service.toml`, mode 0600, in the profile's state directory,
   as Spotify's credentials do — no system keyring, no dependency for it.
8. **Dependencies**: `ureq` already there; `sha2` and `base64` (PKCE),
   `flate2` and `tar` (the reference's archive). The first three were in
   the build already, through other crates.
9. **From one store to the other** (0037): `forkstify service join
   <address>` moves a git profile to an account — the cards git calls
   mine and the learned layer are sent, the rest of the catalog becomes
   the reference's archive. The `.git` folder is left in place, unused.
10. **Plain HTTP only for a development address** (`.local`, `localhost`,
    a loopback address): the local stack serves the service over HTTP as
    well as its self-signed HTTPS, so the app can talk to it. Anything
    else is HTTPS.

**Slices**: (1) the core and the terminal — sign-in, sync, discographies,
the reference as an archive, the gestures' test, `join`; (2) the
catalog step of the desktop app's setup; (3) settling a card changed on
both sides.

## Consequences

- `store.rs` decides between the two stores; `sync.rs` and `fork.rs`
  stay git's, `service/` is the client. Every interface calls `store`
  where it called `sync`.
- `fork`'s proposing (`Cd`, `Cp`) has no service form yet: giving back to
  the reference from the service is not in v1 (0038). `Cu` updates from
  the archive.
- The pristine reference doubles the reference's size on disk (a few
  megabytes).

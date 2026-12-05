# 0042 — The service's tables

- **Date**: 2026-12-05
- **Status**: accepted

## Context

The service's API syncs files with a revision
([0040](0040-the-service-api-syncs-files.md)); its discographies follow
the reference and go back up to it by pull requests
([0041](0041-the-reference-is-the-top-of-the-pyramid.md)). MySQL 8.4
(0038), utf8mb4, ids as UUID v7 (Symfony's Uid component).

## Decision

**Accounts and machines**

- `account` — one profile's catalog (0040): `id`, `email` (unique),
  `password` (hashed by Symfony), `email_verified_at`, `revision` (the
  account's counter: every write of a file moves it on; the feed's cursor),
  `created_at`, `last_seen_at`.
- `device` — a machine signed in: `id`, `account_id`, `name` (given by
  the app), `platform`, `app_version` (for the 426), `created_at`,
  `last_sync_at`, `revoked_at`.
- OAuth's tables come from **`league/oauth2-server-bundle`** (2.0, which
  accepts Symfony 8.1 and later — read on Packagist on 2026-12-05); each
  refresh token is tied to its `device`. `reset_password_request` comes
  from SymfonyCasts' reset-password bundle; checking an address is a signed
  link, with no table.

**The personal catalog**

- `file` — one synced file: `account_id` and `path` (unique together,
  e.g. `learned/artists/slowdive.toml`), `content` (the TOML as is),
  `sha256`, `revision` (the account's counter at its last write — the
  base revision of `POST /v1/changes`, the cursor of `GET /v1/changes`),
  `based_on` (a card's reference commit), `deleted` (a deletion leaves a
  trace, so the feed can tell the other machines), `updated_at`,
  `updated_by_device_id`. Indexed on (`account_id`, `revision`).
- **`file_version` — the history, from version 1**: every write kept
  (`account_id`, `path`, `revision`, `content`, `sha256`, `deleted`,
  `device_id`, `created_at`). It stands in for git's history in the service
  store: what changed, from which machine, and going back.

**The shared discographies**

- `discography_version` — every version received: `id` (auto-increment —
  the feed's cursor, common to every account), `slug`, `content`,
  `sha256`, `source` (`reference` or `account`), `reference_commit`,
  `account_id` (who sent it; emptied when the account is deleted — the
  MusicBrainz data stays), `status` (`current`, `superseded`, `rejected`),
  `proposal_id`, `created_at`.
- `discography` — the version in force per artist: `slug` →
  `current_version_id`.
- `proposal` — a pull request towards the reference: `id`, `pr_number`,
  `url`, `state` (open, merged, closed), `created_at`, `closed_at`. 0041's
  threshold reads as: 50 versions from an account, current, with no
  proposal, not in the reference.
- `reference_state` — one row: the last commit of the reference taken in,
  and when.

Rate limits and the sign-in pages' sessions go through Symfony's cache,
with no table.

## Consequences

- Deleting an account removes its `file`, `file_version`, `device` and
  tokens; its discography versions stay, without their sender.
- The history grows with listening: a learned file is rewritten at every
  sync where it moved. Its retention — everything kept for the cards and
  the marks, the learned layer thinned out with age? — is to settle once
  real volumes are measured.

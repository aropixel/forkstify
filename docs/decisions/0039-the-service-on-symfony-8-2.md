# 0039 — The service on Symfony 8.2, not the LTS

- **Date**: 2026-12-05
- **Status**: accepted · **Supersedes** the version in point 2 of
  [0038](0038-the-service-symfony-in-the-repository.md) ("the current
  LTS")

## Context

0038 put the service on the current LTS of Symfony, 7.4. Joel,
2026-12-05: Symfony 8.2 instead. Read on Packagist the same day: 8.2.0 was
released on 2026-11-27 and requires PHP ≥ 8.4.1 — the service's PHP 8.4
fits.

## Decision

The service starts on **Symfony 8.2**. The rest of 0038 stands.

## Consequences

- A minor version, not an LTS: it is maintained for months, not years,
  so the service follows Symfony's minor versions (8.3, then 8.4, the
  next LTS) as they come — a small upgrade each time rather than a large
  one later.
- The docker-starter's `castor symfony` task creates the project from
  `symfony/skeleton:8.2.*`.

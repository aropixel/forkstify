# 0081 — The hub runs on MariaDB 10.11, and our deployment is a copy

- **Date**: 2026-12-21
- **Status**: accepted
- **Changes** the database of [0038](0038-the-service-symfony-in-the-repository.md)
  (MySQL 8.4 in the stack of 2026-12-05) and the means of our private
  deployment stack (Castor and Ansible, same day)

## Context

The hub goes into production on a server Joel already runs, whose
hosting tools manage the sites, their PHP, their databases and their
backups. The database they provide is the distribution's, MariaDB
10.11; the hub was developed on MySQL 8.4. Weighed: MySQL
8.4 in a container beside the server's own tools — the same engine as
in development, but its backups and updates outside what the server
already does —, or MariaDB 10.11 everywhere. The hub's SQL is plain
Doctrine (no native queries but one migration's `ALTER TABLE`, a `JSON`
column MariaDB knows), so the engine is a setting more than a port.

And how our instance is deployed: the stack of 2026-12-05 said Castor
and Ansible, for a server Joel provisions himself. This one is
provisioned by its hosting tools; Ansible would fight them.

## Decision

1. **The hub runs on MariaDB 10.11**, in production and in development:
   the docker-starter's database service is `mariadb:10.11`, the
   `DATABASE_URL` says `serverVersion=10.11.2-MariaDB`. Development and
   production run the same engine.
2. **MySQL is not refused**: the hub stays plain Doctrine, so whoever
   hosts their own may run it on MySQL 8.4 with their own
   `DATABASE_URL`; we test on MariaDB only.
3. **Our deployment is a copy, not a provisioning**: the release is
   built on the workstation (in the containers: Composer without the
   development packages, the map's build), sent with `rsync` over SSH,
   then migrated and warmed over SSH; the scheduled commands are the
   server's cron. **No Ansible.** The tasks stay in Joel's private
   repository (2026-12-05), as do every address, user and path.
4. **The production images stay**: `castor build -c prod` and the CI
   keep building them, for whoever hosts a hub with containers.

## Consequences

- The local database is a new volume (`mariadb-data`); the MySQL one is
  left untouched until Joel removes it.
- `hub/README.md`'s hosting guide names MariaDB 10.11 first.
- The design note's "Castor and Ansible" is superseded on its means; the
  stack staying private is unchanged.

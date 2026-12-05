# 0043 — The service's privacy: what it keeps, why, for how long

- **Date**: 2026-12-05
- **Status**: accepted

## Context

The service keeps an account, a catalog, the listening as forkstify
learns it — personal data under the GDPR — and their history
([0042](0042-the-service-tables.md)). Its privacy page is drafted in
[design/service-privacy.md](../design/service-privacy.md); this settles
the choices behind it.

## Decision

1. **Legal bases**: the contract for the account, the catalog, the
   listening and their history; a legitimate interest and a host's legal
   obligation for the technical logs. No consent to collect: nothing is
   collected that the service does not need.
2. **Retention**: everything personal as long as the account; technical
   logs (IP address, date, address requested) 12 months; backups purged
   30 days after a deletion; **an account none of whose computers has
   synced for a year is deleted**, after an email warning a month before.
3. **Discographies** stay after an account is deleted, without their
   sender: they are MusicBrainz's public data.
4. **No tracking**: the sign-in pages' session cookie only, so no cookie
   banner.
5. **English and French**: the page in English like the interface (0022),
   a French version beside it.
6. **The operator names themselves in the configuration**: the identity,
   the contact, the service's address come from the service's settings,
   never from the repository — whoever hosts a service is its controller.
7. **Our hosting is in the European Union.**

## Consequences

- A daily task deletes inactive accounts and sends the warnings a month
  before.
- Still owed apart from the page: the record of processing (GDPR art. 30),
  the data processing agreements with the hosting provider and Mailjet,
  the legal notice of a host in France (LCEN). Where Mailjet stores its
  data is to verify.

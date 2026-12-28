# 0101 — A record added by hand

- **Date**: 2026-12-28
- **Status**: accepted · **Builds on**
  [0027](0027-the-discography-is-catalog-material.md) §2 ("a fork adds one
  by hand if it wants it") and
  [0059](0059-a-release-spotify-album-pasted-by-hand.md) · **Amends**
  [0096](0096-the-application-no-longer-calls-musicbrainzs-api.md) §1

## Context

*Národ psích vojáků* (Psí vojáci, 1996) is an album MusicBrainz types as a
compilation, so the harvest leaves it out, and with it a top of the card,
*Sbohem a řetěz*, that is on no other record of the file. Thirteen of its
fourteen recordings are on none of the records kept: it is a record of
its own, not a best-of.

Widening the filter on that measure does not work: *The Best of Už jsme
doma* has fifteen recordings of fifteen found nowhere else — probably
because MusicBrainz did not tie them to the albums'. Three artists were
measured, enough to refute it. Keeping every compilation would fill the
files with best-ofs.

0027 let a fork add a record by hand; nothing in the application did it,
and a new harvest would have wiped it.

## Decision

1. **"Add a record" on the artist's card**: the listener pastes the
   record's MusicBrainz page — the release group's, one of its editions',
   or the bare id. Whatever its type: compilation, live, demo.
2. **The record must be credited to the card's artist**, or to a project
   its file gathers (0029). Anything else is refused, with the reason.
3. **It is written as the harvest writes one** (0028 §1) — the earliest
   official edition's tracks, at its date's place —, with
   **`by_hand = true`** after `date`, and committed (`Forkstify: edit`).
   A card with no file yet is harvested first; an artist with nothing
   else kept gets a file with that record alone.
4. **A harvest never takes away a release marked `by_hand`.** One the
   harvest finds by itself since — retyped on MusicBrainz — is the
   harvest's again, without the mark.
5. **This one gesture asks MusicBrainz's API**, the only exception to 0096
   §1: the hub's files do not hold the records left out. Three or four
   calls for one record, at its pace, only when asked; when it stays busy
   the application says so and writes nothing.

## Consequences

- The Spotify match (0028 §5, 0060) treats it as any release, its album
  pasted by hand (0059) if it is missed.
- `by_hand` is a new field of the discography format. An older forkstify
  ignores it — and drops the record if it harvests again. The hub refuses
  fields it does not know: **it must be deployed before such a file
  reaches it**, from an account or from the reference.
- A reviewer reads in the file why a compilation is there.
- Later, if it is worth it: the records left out listed on the card, to
  pick from without leaving the application. That asks for their titles
  in the hub's files, and would remove the exception of §5 if their
  tracks came too.
- The terminal has no such gesture yet.

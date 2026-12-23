# 0090 — A Latin name for a name in another script

- **Date**: 2026-12-23
- **Status**: accepted
- **Completes** [0007](0007-cards-in-toml.md) (one optional field) and
  [0088](0088-the-names-index.md) (whose aliases already let the search
  find *Молчат Дома* by typing *Molchat Doma*)

## Context

A few cards are named in their artist's own script, as MusicBrainz names
them: *Молчат Дома*, *ሙላቱ አስታጥቄ*, *ማሕሙድ አሕመድ*, *Булат Окуджава*.
The interfaces speak English and French only, both written in Latin
script: a listener there reads *Mulatu Astatke*, and cannot say the name
shown. Joel, on 2026-12-23, asked for the name "adapted" to Latin script,
as the search already does for Molchat Doma. The names index carries
Latin aliases, but often several (*Mulatu Astatqé & Ethio-Jazz*, *Mulatu
Astatke*…; *Bulat Okudzhava* and *Boulat Okoudjava*): which one is not a
rule but a choice.

## Decision

1. **A card may carry `latin`**: the artist's name in Latin script, for a
   `name` written in another one — `latin = "Mulatu Astatke"`. Optional,
   one value (not one per language), left out when `name` is Latin
   already. `name` stays the artist's own, as MusicBrainz has it.
2. **Chosen once, in the catalog, reviewed by its pull request** — not
   picked at display time from the index, whose aliases are several and
   may change from one build to the next.
3. **Filled at the card's birth**: when MusicBrainz's name is not in
   Latin script, the artist's primary alias for English, else for French,
   else none — then by hand, or by the reference's review. The reference's
   existing cards are given theirs by hand.
4. **Shown everywhere instead of `name`** — the app, the terminal, the
   widget, MPRIS — while every interface language is written in Latin
   script, which is the case of English and French. The core lays it over
   `name` when it loads the catalog, and keeps `name` as the card's
   *original*: the artist's card shows it under the Latin name, and the
   search finds either.
5. A language in another script, when one comes, decides then whether the
   original is shown instead.

## Consequences

- The name shown matches the slug and Spotify's own spelling (*Molchat
  Doma*): `validate`'s warning on such a file name goes, and the library
  import matches by the name shown.
- The hub's pages, which read the cards in PHP, show `name` until they
  read `latin` too.

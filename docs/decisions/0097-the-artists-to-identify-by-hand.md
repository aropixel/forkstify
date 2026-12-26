# 0097 — The artists to identify by hand: listed, named by a pasted link, or set aside

- **Date**: 2026-12-26
- **Status**: accepted
- **Builds on** [0094](0094-every-library-artist-gets-a-card.md) §5,
  [0096](0096-the-application-no-longer-calls-musicbrainzs-api.md) §4

## Context

0094 lists an artist of the library that the hub's files do not identify
as *to identify by hand*. The core kept the list in `backlog.toml`, but no
interface showed it: such an artist had no card, and nothing said so.

On the trial profile (a listener who only likes tracks), 17 of 194 artists
were left. Checked one by one against the dump on 2026-12-26:

- **collaborations** that Spotify counts as one artist and MusicBrainz as
  two: *Nikl Petr & Lakome Barky*, *The Ex + Tom Cora*;
- **artists MusicBrainz does not have**, or has under another spelling:
  *Djmarkie*, *Typhillosion*, *Music Falcon*, *Moondai*,
  *Kingmichaelbeats* (MusicBrainz has a *kingmichael*);
- **a leading article**: *Frères Misère* is *Les Frères Misère* on
  MusicBrainz. The names did not match;
- **another Spotify artist**: MusicBrainz's *Lo’Jo* and *Les Frères
  Misère* are linked to Spotify ids other than the library's. These are
  Spotify duplicates, or stale links;
- **absent from the files although MusicBrainz has them**: *Mazouni*,
  *Adriana Paz*, *Chasing Mirrors*. They are credited on no record the
  harvest keeps, so the build leaves them out. Adriana Paz carries the
  library's very Spotify id.

Joel agreed to the proposal on 2026-12-26.

## Decision

1. **The list is shown.** In the app it sits under the coverage item of
   the setup page. It reads "N artists to identify by hand" and unfolds to
   one row per artist. Each row shows:
   - the name, and why in plain words (no artist of that name, another
     Spotify artist, or an id that is not in the files yet);
   - its Spotify page, and MusicBrainz's search on its name;
   - **identify** and **set aside**.

   In the terminal, the coverage step lists the names with
   `:generate <name> <mbid>`.

2. **Identify = paste the MusicBrainz page.** The pasted link or bare
   MBID is kept in the artist's backlog entry and asked of the hub's
   files at once. The library's Spotify id is kept unless another is
   pasted. The card is born the way the backlog's are, and the outcome is
   told. An MBID the files do not hold yet stays in the entry and is asked
   again at their next build: a listener who adds the artist to
   MusicBrainz gets the card without doing anything more.

   A card born for the entry's MBID or slug, however it came, takes the
   artist off the list (`:generate` included).

   When the files link the artist to no Spotify id, or to another one,
   the MBID and the library's Spotify id that were paired by hand form
   the pair 0095 has reviewed. Sending it up is 0095's work, not this
   decision's.

3. **Set aside = no card wanted.** This covers a podcast, a *Various
   Artists*, or an artist the listener does not want. The flag
   (`ignored`) lives in the backlog entry. Such an artist:
   - is never fetched;
   - is never counted missing by the coverage, nor proposed again by it;
   - stays at the bottom of the list, where **take back** returns it.

   It is a cache of this machine, like the backlog itself (0030).

4. **Collaborations stay by hand.** There is no rule that splits them
   safely, so a card is not tied to the first artist credited.

5. **The names index also holds each name without its leading
   article** (*les, le, la, l’, los, las, el, il, lo, gli, die, der, das,
   de, het, os, as, a, an*; *the* is already out of the key). Such an entry
   ranks after every artist named exactly, whatever their fame. The hub's
   next build carries it.

## Consequences

- `Backlog` gains `mbid` and `ignored`, and lists `ToIdentify { name,
  spotify, why, mbid, ignored }` with `why` as a code (`NotFound`,
  `SomebodyElse`, `NotInFilesYet`, `Other`), worded by each interface.
- Two commands: `Identify { name, musicbrainz, spotify }` and
  `SetAside { name, aside }`. The app reads the list through
  `setup_to_identify`.
- The coverage leaves out the artists set aside, in both interfaces.
- The terminal does not set aside; the app does.
- Not settled here: whether the files should also hold the artists that
  MusicBrainz has but credits on no kept record (*Adriana Paz*,
  *Mazouni*). That widening is a question for Joel.

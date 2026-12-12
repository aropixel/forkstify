# Listening by album, and the liked tracks

Note opened on **2026-12-12**. Joel: some records are listened to whole —
the *Pulp Fiction* soundtrack on a friend's turntable, not one track of it
alone — and some artists almost only by album (Odezenne, Stupeflip),
"a thousand times", never by the track. forkstify only knows one rhythm:
from a track to a track, from an artist to an artist.

## What is already there

- **A whole album plays**: the album card's "listen to the album" in the
  app, `A` and ⏎ on an album row in the terminal (`start_album`). Once it
  ends, the journey forks **by track** from the artist.
- **An album's plays** are the sum of its tracks' (`explore::Album::plays`),
  shown on the artist card's releases.
- **A track's like names its albums** since
  [0062](../decisions/0062-a-like-is-given-on-an-album.md). That is the
  like of a recording, not of the record.
- No album is ever a door of the home, nor a branch at a fork.

## Decided (Joel, 2026-12-12)

1. **Two rhythms**: the journey by track, as now, and a **journey by
   album**: a whole album in its order, then a fork of **three albums**,
   each with its reason; when none is chosen, forkstify picks — as a fork
   of tracks does.
2. **How one listens to an artist is not a setting.** Odezenne is heard
   mostly by album and stays proposed in the journeys by track as today:
   the two rhythms are independent. No per-artist "by album" flag.
3. **An album has its own like**, apart from its tracks'.
4. **A "tracks" entry**: the liked tracks as a list, in the image of
   "my catalog"'s list of artists. Its navigation is to design: it has to
   stay easy with hundreds of rows.
5. **The home stays as it is** (0061). Listening by album is a way in of
   its own: **a new entry of the header, "albums"**, opens on the list of
   the **liked albums**, from which a journey by album starts.

## Direction (proposed, not contradicted)

### The journey by album

- **The fork's candidates**: the artist's other albums, and the albums
  of the artists tied to it (the links, 0055), as the track engine walks
  them. Albums and EPs; singles and compilations of one's own tracks
  stay out.
- **The comfort dial** weighs them by the album's familiarity: plays of
  the album, its like. In the cocoon, the records known by heart; wide
  open, the ones never played. Weighed, never filtered (0012, 0054).
- **Repetition never imposed** (0012): an album played lately steps back
  for a while, as a track does (its cooldown).
- **A reason per branch**, in one sentence: "another Stupeflip, not
  played for 8 months", "Odezenne, tied to Stupeflip", "far from your
  habits".
- **An album listened to** is counted when most of it played (a
  threshold to tune, `[tuning]`), in `learned/` beside its artist.

### The album's like

- In `learned/artists/<slug>.toml`, an `albums` table by release title:
  `liked`, and the album's plays. Release titles come from MusicBrainz
  (0027), so nothing of Spotify enters the fork (0030).
- A heart on the album card's head and on the releases of the artist
  card.
- It weighs in the journey by album; in the journey by track it changes
  nothing (decided 2).

### The "albums" entry

- The liked albums, one row each: cover, title, artist, year, plays,
  last listened; filtered by text and by artist, sorted by artist, by
  plays, by last listened.
- From a row: start a journey by album from it, open the album card.

### The liked tracks

- One row per liked track: cover, title, artist, album, plays, last
  play; filtered by text and by artist, sorted by artist, by plays, by
  last play.
- From a row: play it, start a journey from it, open its album. From
  the list: play it all, in order or shuffled.

## To settle

- **Compilations of several artists** (*Pulp Fiction*): the catalog files
  every album under one artist. A record with no single artist has
  nowhere to live; it touches the catalog's format. To take up after the
  rest.
- **When forkstify picks the next album**: at the end of the album, or a
  few tracks before so the choice is visible ahead, as a track fork
  shows its branches.
- **Turning a journey around**: from the listening screen, can a
  journey by track become one by album, and back? Or does a journey keep
  the rhythm it started with?
- **The liked albums list when it is empty**, at first: no album liked
  yet. What it shows — the albums most listened to, to like from there?
- **"Recently liked"** as a sort of the tracks list needs the day of the
  like, which `learned/` does not keep: written from now on, the older
  likes without one?
- **The list's navigation**: grouped by artist and folded, or flat with
  a sticky filter; the keyboard's way through it.
- **The album card's heart and the tracks' hearts**: liking the album,
  does it say anything of its tracks? (Proposed: no — decided 3.)
- **Where "tracks" lives**: in the header beside "albums", "my catalog"
  and "the map"?

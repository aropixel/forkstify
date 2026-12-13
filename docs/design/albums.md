# Listening by album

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

**Status (2026-12-12)**: decided in
[0063](../decisions/0063-listening-by-album.md); the journey by album and
the album's like are in the core; the "albums" entry is in the app
(2026-12-12).

## Decided (Joel, 2026-12-12)

1. **Two rhythms**: the journey by track, as now, and a **journey by
   album**: a whole album in its order, then a fork of **three albums**,
   each with its reason; when none is chosen, forkstify picks — as a fork
   of tracks does.
2. **How one listens to an artist is not a setting.** Odezenne is heard
   mostly by album and stays proposed in the journeys by track as today:
   the two rhythms are independent. No per-artist "by album" flag.
3. **An album has its own like**, apart from its tracks'.
4. **The home stays as it is** (0061). Listening by album is a way in of
   its own: **a new entry of the header, "albums"**, opens on the list of
   the **liked albums**, from which a journey by album starts.
5. **The three albums show from the start** of the album, as a track
   fork shows its branches from the start; at the end of the album, with
   nothing chosen, forkstify picks among them.
6. **A journey keeps its rhythm**: one started by album stays by album to
   the end; to listen by track, start another journey.
7. **An album's like says nothing of its tracks**, and changes nothing in
   the journeys by track.
8. **The liked albums list's empty state** (no album liked at first):
   the records already heard whole (*from your listens*), and when
   there are none, the artists heard the most and their records (*by
   artist*) — Joel, 2026-12-12, after the mockups.
9. **EPs and singles**: the harvest flags them alike; a flagged release
   of four tracks or more is an EP and is proposed, under four a single
   and stays out (chosen in the core slice, confirmed by Joel the same
   day).
10. **The lists sort by their columns**: "my albums" and "my catalog",
   a click on a column's title sorts by it, a second turns the order
   round; the "sorted:" buttons go. "My albums" has an artist column.
   In the header, "albums" comes after "my catalog".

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
- **One album at a time in the playlist** (Joel, 2026-12-13, app only):
  the journey's list shows the album on air and what is queued after it;
  when the next album starts, the one before leaves the list (the core
  keeps it in the past — the back key and the counts still see it).
- **An album taken by hand while another plays asks** (Joel,
  2026-12-13): a dialog, *play it now* (`1`) — the album on air and what
  was queued after it are dropped, the chosen one starts at once — or
  *play it after* (`2`) — it goes to the end of the playlist. With
  nothing on air, it simply plays. The keyboard's `f<n>` keeps its
  grammar, without the dialog.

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

## The mockups (Joel, 2026-12-12)

On the canvas *forkstify — listening screen*, row "Albums", approved by
Joel the same day:
- **`Albums-List`** — "my albums", the screen of the header's entry.
  Joel turned it to the **list** layout: one row per liked album, cover,
  title and artist, year, listened whole, last listened, its heart and
  "listen"; a filter, the orders last listened / most listened / artist /
  year; "let forkstify pick one" draws an album, then reads "pick again".
- **`Albums-Empty`** — no album liked yet, three ideas behind its `idea`
  property: *from your listens* (the albums already played whole, a
  heart on each), *by artist* (the artists heard by the album, their
  records in a row), *explained* (how to like one, the album card's head
  drawn with its heart ringed). Joel kept the first, and the second
when the first has nothing to show.
- **`Album-Like`** — the album card: a heart beside the title, a notice
  after the like ("see my albums", "undo"); **two buttons**, "listen to
  the album, then three more" (by album) and "a journey by track from
  it" — so the album card keeps both rhythms (done in the app on
  2026-12-12).

## To settle

- **Compilations of several artists** (*Pulp Fiction*): the catalog files
  every album under one artist. A record with no single artist has
  nowhere to live; it touches the catalog's format. To take up after the
  rest.


## Set aside

**The terminal**: no journey by album there (Joel, 2026-12-12, "laisse
le terminal de côté"); its branches column words an album branch if a
resumed journey brings one.

**A "tracks" entry** listing the liked tracks, in the image of "my
catalog"'s list (Joel's idea, 2026-12-12): set aside the same day, Joel
not sure he wants it. Kept here should it come back: one row per liked
track, filtered and sorted, its navigation to design for hundreds of
rows; "recently liked" would need the day of the like, which `learned/`
does not keep.

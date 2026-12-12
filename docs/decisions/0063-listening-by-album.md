# 0063 — Listening by album

- **Date**: 2026-12-12
- **Status**: accepted. A second rhythm beside the journey by track,
  which is unchanged. The "albums" screen of the header waits for Joel's
  mockups.

## Context

Some records are listened to whole — the *Pulp Fiction* soundtrack on a
friend's turntable — and some artists almost only by album (Odezenne,
Stupeflip). forkstify knew one rhythm: from a track to a track. A whole
album could play (`start_album`), then the journey forked by track. The
questions are in [`docs/design/albums.md`](../design/albums.md); Joel
settled them on 2026-12-12.

## Decision

1. **Two rhythms.** The journey by track, as before, and the **journey
   by album**: a whole album in its order, then a fork of **three
   albums**, each with its reason.
2. **The three albums show from the album's start**, as a track fork's
   branches do; at the album's end, with nothing chosen, forkstify draws
   one of them by weight, and so on.
3. **A journey keeps its rhythm**: one started by album stays by album to
   its end, saved and resumed so.
4. **No per-artist setting.** How one listens to an artist is not a
   setting: an artist heard by album stays proposed in the journeys by
   track as before.
5. **An album has its own like**, in `learned/artists/<slug>.toml` under
   `albums`, by release title (MusicBrainz data, 0027, 0030), beside the
   album's listens. It says nothing of its tracks and changes nothing in
   the journeys by track.
6. **The home stays as it is** (0061). The way in is **a new entry of the
   header, "albums"**, opening on the liked albums. That screen and its
   empty state wait for Joel's mockups; until then a journey by album
   starts from the album card.
7. **The fork's candidates**: the other albums of the artist that plays,
   and the albums of the artists tied to it by a link (not `audience`).
   Albums and EPs (a release of four tracks or more); the singles stay
   out. The albums already played in this journey stay out; one album
   per artist among the three.
8. **Their weight**: the comfort dial on the album's familiarity — its
   like, its listens, its artist's familiarity — weighed, never filtered
   (0012, 0054); the link's strength; a liked album ×`album_liked_weight`;
   an album listened to lately steps back for a while (a cooldown,
   `album_cooldown_floor`, `album_cooldown_half_life`).
9. **A reason per branch**, in one sentence: another album of the artist,
   or an artist tied to it, said with the link; liked, never listened, or
   how long since.
10. **An album is counted listened** once a share of its tracks played to
    their end (`album_heard_share`).

## Consequences

- `learned`: `albums` per artist (`liked`, `plays`, `last`), merged three
  ways; `like_album`, `unlike_album`, `album_listened`, the album's
  familiarity and freshness.
- The session keeps the rhythm (`by_album`), proposes album branches
  (`albums::propose`), and counts the albums heard. `Round` carries the
  album it played.
- Frontier: `StartAlbum` takes the album's title to start a journey by
  album; `LikeAlbum`; `AlbumCard.liked`; `Journey.by_album`;
  `Reason::Album`.
- Four tuning keys.

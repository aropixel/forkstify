# The engine's settings (`[tuning]`)

Every number the engine uses to decide what plays is a setting, in the
`[tuning]` section of `~/.config/forkstify/config.toml`
([0023](decisions/0023-engine-numbers-are-tunable.md)). This page says, for
each one, **what it does, its default value, and what raising or lowering
it does**. The file is read at launch: you edit, you relaunch. The desktop
app's engine page (the settings icon of the header) shows and writes the
same numbers, in plain words
([0050](decisions/0050-the-engine-page-writes-the-tuning.md)); its
"apply" button writes them and puts them in force at once, no relaunch
([0051](decisions/0051-the-engine-page-applies-at-once.md)).

Three rules for all of them:

- **Writing nothing keeps the default.** A line removed from the file goes
  back to its original value; to restore a setting, put it back at the
  value in the "default" column or delete the line.
- **A setting discourages or favors, it never forbids.** No number closes a
  branch or removes a track: the only bans are the bans themselves (`tb`,
  `ab`), which are not settings.
- **An absurd value is reset to its default, alone**, and reported on stderr
  at launch (a share outside 0–1, a negative half-life, a zero weight). The
  other lines stay as written.

The full commented template is the one forkstify writes on first run
(`src/config.rs`, `TEMPLATE`); on a machine installed before 2026-09-17,
copy it into the file by hand.

## The cooldowns (0012 §2)

What has just played steps back in the draw, then comes back with time.
Every cooldown has a **floor** (what is left of the weight on the same day)
and a **half-life** in days (the time to recover half of the rest).

| Setting | Default | What it does | Raise / lower |
|---|---|---|---|
| `track_cooldown_floor` | `0.1` | The share of its weight a track keeps on the day it played. | `1.0` = no cooldown at all, a track can come back the same evening. `0.0` = it does not come back that day (by the next one, it has already recovered a little). |
| `track_cooldown_half_life` | `7.0` | In days. At the default, a track played today is at 55 % of its weight a week later, 78 % at two, 94 % at a month. | Longer = tracks come back more slowly, the rotation widens. Shorter = you hear them again sooner. |
| `artist_cooldown_floor` | `0.3` | The share of their appeal an **artist** heard today keeps as a branch head. | `1.0` = the same artists can lead branch after branch. Lower = you cycle more between artists. |
| `artist_cooldown_half_life` | `4.0` | In days: the time for the artist to become a full branch head again. | Longer = an artist heard this week leads less; shorter = they come back quickly. |

The artist cooldown only touches the choice of **branch heads** and of the
`stay` branch; it does not remove that artist's tracks from the pool. The
track cooldown multiplies the track's weight inside its artist's pool.

## Taste (0018): `al` / `as`, `tl` / `ts`

Every artist carries a **weight** in `learned/`, starting at 1. "More often"
and "less often" multiply it; that weight then multiplies the weight of the
branches that start from that artist.

| Setting | Default | What it does | Raise / lower |
|---|---|---|---|
| `less_often` | `0.7` | What `as` / `ts` multiplies the artist's weight by. | Closer to 1 = a gentler gesture, it takes several to feel the difference. Lower = a single gesture clearly sets the artist aside. |
| `more_often` | `0` | What `al` / `tl` multiplies the weight by. `0` = the mirror of `less_often` (1 ÷ 0.7 ≈ 1.43), so that one `al` exactly undoes one `as`. | A value of its own (≥ 1) breaks the symmetry: `2.0` = "more often" weighs more than "less often". |
| `weight_floor` | `0.1` | The weight never goes below this value: an artist marked "less often" ten times stays possible. | Lower = you can almost erase an artist from the keyboard. Higher = the gesture tops out quickly. |
| `weight_ceiling` | `3.0` | The weight never goes above it: one key cannot run away with things. | Higher = a loved artist can dominate what gets proposed. |

## Familiarity (0001, 0014)

An artist's familiarity (0 to 1) comes from the imported library **or** from
plays inside forkstify, whichever is higher. That is what the comfort zone
reads: at the cocoon it attracts, wide open it repels.

| Setting | Default | What it does | Raise / lower |
|---|---|---|---|
| `plays_reference` | `5.0` | The number of (decayed) plays at which familiarity through listening reaches half. At 10 plays, 75 %; at 20, 94 %. | Lower = an artist becomes "familiar" quickly; higher = you have to have listened a lot. |
| `plays_half_life` | `182.5` | In days: the half-life of the play counters (six months, 0014). A play from a year ago counts for a quarter. | Shorter = familiarity follows what you are listening to now; longer = it has a memory. |

## The pool (0012 §1)

An artist's pool is the set of their drawable tracks, each with a weight;
the engine draws from it at weighted random. A top is worth 1: everything
else reads relative to it.

| Setting | Default | What it does | Raise / lower |
|---|---|---|---|
| `top_weight` | `1.0` | The weight of a top. The yardstick for the others; changing it alone amounts to changing all the others the other way. | Leave it at 1 unless there is a precise reason. |
| `liked_weight_cocoon` | `10.0` | The weight of a liked track (`tl`) at comfort 5. A liked track outranks the tops: tops are only the entry doors of a fresh fork (0018). | Higher = at the cocoon, you hear almost nothing but your liked tracks. Lower = the tops take their place back. |
| `liked_weight_open` | `2.0` | The same, at comfort 0; in between, the dial slides from one to the other. | Lower = wide open, a liked track counts for barely more than a top: you are after the unknown. |
| `door_weight` | `0.4` | The weight of a door (0011) that is not a top, when the branch does not go in its direction. | Higher = doors come out often, even with no direction. |
| `door_bonus` | `2.5` | What a door is multiplied by when the branch **does** go in its direction (one of the branch head's tags matches). | Higher = the door becomes the mandatory way into that direction. |
| `tail_weight` | `0.25` | The weight of **one** long-tail track (the rest of the discography), before the dial and familiarity cut it down. A tail has ten times more tracks than a card has tops: low per track, it weighs a lot in aggregate. | Higher = more deep cuts, even at middling comfort. Lower = the tail only shows up wide open, with familiar artists. |

The tail's share is `tail_weight × openness × familiarity`: nil at comfort 5
(nothing to tune here, that is the dial), and nil with an unknown artist,
who is led by their tops.

## Where the journey stands

The branch that **stays in the universe** aims at the middle of what has
been played. An evening drifts, though: starting at Can and ending at M83
by way of Paul McCartney, a plain average still sits back at the beginning,
and that branch kept proposing the artists of the first hour (Joel,
2026-09-23). So the middle follows the drift.

| Setting | Default | What it does | Raise / lower |
|---|---|---|---|
| `universe_half_life` | `5.0` | In **artists**: one played that far back counts half as much as the last one. At the default, roughly the last two branches say where the evening is. | Very large = the whole journey weighs the same, as it did before. Smaller = only the last few artists count, and the branch follows every turn. |

This changes **that branch alone**. The two others already looked at the
last branch only, never at the whole journey.

## The home's regulars

"Your regulars" offers two doors and a liked track. They used to be the
**two most familiar artists and the first liked track** — the same three
lines at every launch (Joel, 2026-09-30: "j'ai toujours Odezenne et
Calexico"). They are now **drawn at each launch**, among the most
familiar, weighted by familiarity: the closest still come up most often,
so the promise holds, and the pool is wide enough that the pair changes.

The draw happens once and is then held for as long as the home is up: it
redraws at every tick while a session plays underneath, and a page that
reshuffled under the fingers would make `1` and `2` untrustworthy.

| Setting | Default | What it does | Raise / lower |
|---|---|---|---|
| `regulars_pool` | `12.0` | In **artists**: how many of the most familiar the two doors are drawn from. Only artists actually played enter it. | Raise it for more surprise, and the pair reaches further down your regulars. `2` gives the two most familiar every time, as before. |

## The app's home doors (0061)

The app's home offers five doors: a regular, one not played for a
while, one new in my catalog, one far from your habits, and one to
discover. The dial puts the close ones first from comfort 3 up and the far
ones first below 3. "A regular" draws from `regulars_pool`, like the
terminal's. The other numbers:

| Setting | Default | What it does | Raise / lower |
|---|---|---|---|
| `far_known` | `0.6` | The **familiarity** (0 to 1) from which an artist counts as known well. "Far from your habits" counts its links from these artists. | Raise it to count only from your closest; lower it to start from more of them, and the door reaches further. |
| `far_little` | `0.2` | Under this **familiarity** (0 to 1), an artist is little known, and "far from your habits" may propose it. | Raise it to let artists you have heard a little through; lower it toward 0 to keep only the never played. |
| `far_hops` | `3.0` | In **links**: how far from an artist known well the door still looks. | Raise it for stranger proposals; `1` keeps only artists tied straight to one you know. |
| `new_days` | `30.0` | In **days**: how long an artist you added stays "new in my catalog". Only artists added from 2026-12-12 on have a date. | Raise it to keep them longer; lower it so that only last week's additions come up. |

## The journey by album (0063)

A journey by album plays a whole album, then offers three albums: the
artist's other albums and those of the artists tied to it, one per
artist. Each weighs the link's strength (the artist itself counts 5) ×
the comfort dial on the album's familiarity (its like or its listens,
half; its artist's familiarity, the other half) × its cooldown, × a
bonus when liked. The numbers:

| Setting | Default | What it does | Raise / lower |
|---|---|---|---|
| `album_heard_share` | `0.6` | The **share** of an album's tracks that must play to their end for it to count as listened to whole — its listens, its cooldown. | Raise it toward 1 to count only albums heard to the last track; lower it to count one heard in part. |
| `album_cooldown_floor` | `0.05` | What an album listened to today keeps of its weight at the next forks (0 to 1). | Raise it to let a record come back sooner; lower it toward 0 to hide it for a while. |
| `album_cooldown_half_life` | `30.0` | In **days**: how fast an album heard gets its weight back — half after this many days. | Raise it to space your records out; lower it to hear the same ones again soon. |
| `album_liked_weight` | `2.0` | What a **liked album** is multiplied by at the fork (1 and above). | Raise it for your liked albums to come up much more; `1` makes the like count for nothing here. |

## The artists to discover (0053)

An artist of the catalog is **added** (your library, a like, `aa`, a card
made here), **excluded** (`ax`), or **to discover**: neither — every card
the reference brings, its new ones after an update included. The engine
proposes them at every comfort, their weight multiplied by a number that
slides from the cocoon value (comfort 5) to the open value (comfort 0),
on top of the lean by familiarity
([0054](decisions/0054-to-discover-weighed-not-filtered.md)). What you
aim at yourself (a journey from an artist, `fw` to a target, a gap taken)
is never weighed.

| Setting | Default | What it does | Raise / lower |
|---|---|---|---|
| `discover_weight_cocoon` | `0.5` | At comfort 5: what an artist to discover's chances are multiplied by, when a branch head or a next artist is drawn. | Raise it to meet new artists in the cocoon more often; `0` = never there. |
| `discover_weight_open` | `1.0` | The same at comfort 0, where never-played artists are already favoured. | Raise it above 1 to lean further towards them; lower it to keep the exploration among your own. |

## Listening to a patch

"Listen to it", on a patch, starts a journey framed by it
([0073](decisions/0073-listening-to-a-patch.md)): its branches are built
from the patch's artists, along its links. So that one never feels shut
in, each artist's place in a branch may go to an artist from outside the
patch, tied to the patch artist just before it — never two in a row,
the branch steps aside and comes back. Where no patch artist is free,
one from outside takes the place.

| Setting | Default | What it does | Raise / lower |
|---|---|---|---|
| `patch_outside_cocoon` | `0.10` | At comfort 5: the chance that a place in a branch goes to an artist from outside the patch. | Raise it for more air around the patch; `0` keeps it closed — save when it runs out. Never above `0.5`. |
| `patch_outside_open` | `0.35` | The same at comfort 0. | Lower it to hear the patch alone wide open; never above `0.5`, the patch keeping at least half the places. |
| `patch_outside_hops` | `1.0` | In **links**: how far from the patch artist before it an artist from outside may be. | `2` reaches the neighbours' neighbours — around a large patch, much of the catalog. |

## The adventurous leap

Every round proposes a branch "through the graph" (the cards' links) and an
"adventurous" branch: an artist outside the graph, close in vector space.
Proximity is a cosine, from −1 to 1; in practice the useful neighbors sit
between 0.5 and 0.9. Every threshold has a value at the cocoon (comfort 5)
and one wide open (comfort 0); in between, the dial slides.

| Setting | Default | What it does | Raise / lower |
|---|---|---|---|
| `leap_floor_cocoon` | `0.80` | At comfort 5, below this proximity there is no leap outside the graph. | Higher = almost never an adventurous branch at the cocoon. Lower = it reaches further. |
| `leap_floor_open` | `0.60` | The same at comfort 0. It is also the floor below which `fw` goes looking for its "far away" ones. | Lower = wide open, you leap very far. |
| `leap_trust_cocoon` | `0.86` | At comfort 5, above this proximity a leap no longer needs a genre tag in common with the branch. | Lower = you trust the vectors alone sooner. |
| `leap_trust_open` | `0.70` | The same at comfort 0. | Likewise, wide open. |

Between floor and trust, a leap requires **a shared genre tag** (country and
decade do not count). A floor higher than the trust threshold makes no
sense: the trust threshold would never be used.

## The Spotify match of the discographies (0028 §6)

What an artist released is in the catalog (`discography/`, MusicBrainz);
what plays it is matched with Spotify on each machine and kept in
`~/.cache/forkstify/discography/`. Spotify's terms forbid keeping its
content for good, so the match has an age.

| Setting | Default | What it does | Raise / lower |
|---|---|---|---|
| `warm_pause_seconds` | `120.0` | In seconds: while forkstify runs, the discographies of the artists you listened to are matched ahead in the background — what is about to play first, then the most familiar — one artist, then this pause; never within a minute of the player's own calls, ten minutes of rest after a match that failed. `:catalog` counts what is ready. | Higher = gentler on the shared client id, the catalog ready later. Lower than ~60 = the warm-up competes with the player's calls (the client id gives about one call every 20 s). |
| `spotify_match_days` | `30.0` | In days: how long an artist's match is kept. Past it, the tracks still play, and the match is made again, behind, the next time the artist is needed — never all at once. | Lower = a track Spotify withdrew is noticed sooner, at the price of a few calls per played artist on a client id shared with every ncspot user. Higher = fewer calls, closer to the lasting storage the terms rule out. |

## What is not a setting, and why

- **Interface delays** (how long a toast lasts, the threshold for restarting
  a track, the seed offer): they decide nothing about what plays.
- **The shapes of the draw**: the number of candidates kept before the draw
  (`6` vector heads, `12` for `stay` and `fw`; the graph keeps all its
  links since 2026-10-06), the powers that deepen the
  weighting (`weight²` on the graph, `(proximity − 0.5)³` on the vectors),
  the fixed `4.0` weight of the `stay` branch, the `0.25`–`2` range of what
  comfort does to a familiarity. Those are mechanics, not numbers; opening
  one up is one more line in `[tuning]` and one more line here.

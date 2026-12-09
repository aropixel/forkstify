# 0059 — A release's Spotify album, pasted by hand

- **Date**: 2026-12-09
- **Status**: accepted — supersedes
  [0028](0028-the-discography-file-and-its-match.md) §1 on the
  `spotify` field ("only when MusicBrainz has the link"), and qualifies
  [0027](0027-the-discography-is-catalog-material.md) §3 on the same
  point

## Context

A release of a discography plays only when it is matched with one of the
artist's Spotify albums: MusicBrainz's own link when it has one, otherwise
by title ([0028](0028-the-discography-file-and-its-match.md) §5). The
title match fails when Spotify only has an edition whose words the rule
does not know: Miossec's *Baiser* (1997) is on Spotify only as *Baiser
(25ème Anniversaire)* — `EDITION_WORDS` are English —, so the release has
no album, does not play, and does not show.

An artist had the same hole and got a way out on 2026-12-04: "who is it?"
takes a pasted Spotify link and writes the id into the card, committed,
then the discography is matched again. Joel asked for the same on a
release: "a button to paste the Spotify album link when the match is not
made, like what we did for artists".

0028 §1 sets a release's `spotify` **only when MusicBrainz has the link**,
and 0027 §3 says the file carries MusicBrainz data only.

## Decision

1. **The gesture is paste.** A release of the discography with no
   Spotify album matched shows a button that takes the album's link —
   `https://open.spotify.com/album/<id>`, `spotify:album:<id>`, or the
   bare id. A text that is none of these is refused, said in one
   sentence; so is a release the artist's discography does not hold.
2. **The id is written into the discography file**, in that release's
   `spotify` field — 0028 §1's place and order (after `date`, before
   `tracks`), replacing the one there if any — and committed like an
   artist's Spotify id (an edit, `Forkstify: edit`). The artist's match is
   then due again, and the release plays: a release with its own
   `spotify` is matched to that album and no other (0028 §5).
3. **A hand link is allowed.** It is a person's word on which album is
   that release — the same nature as a card's Spotify artist id, not
   Spotify Content harvested from its API (0027 §3 keeps forbidding
   that): one id, shared like the rest of the file.
4. **The file wins over a harvest.** A harvest — a card generated again
   for the same artist, and later the watch's appended releases — never
   removes nor replaces a `spotify` the file already holds; MusicBrainz
   fills only an empty one. On disk a hand link and MusicBrainz's look
   the same, so the rule is about the file, not about who wrote it: to
   change a release's album, paste another. (The better home for the
   link stays MusicBrainz itself; the paste is the way out until
   someone enters it there.)
5. **Where the releases are listed** (the artist's card, the album
   card's "more from"), the unmatched ones now show too, after the
   matched ones, visibly not playable, each with the paste button.

## Consequences

- `discography/<artist>.toml` can hold album ids MusicBrainz does not
  link. A reviewer of a pull request reads them as any other change of
  the file (0025).
- **Through the service** ([0044](0044-how-the-service-accepts-a-discography.md)):
  setting `spotify` on a release already in force is a change, not a pure
  addition, so the version is **held `pending`** for the reference's
  review (0044 §3). It plays on this machine at once; the other accounts
  get it once the reference merges it.
- A regenerated card keeps the `spotify` of the releases it finds again
  in the old file (§4); an artist changed by the regeneration drops the
  old file as before.
- The new releases' list ([new-releases.md](../design/new-releases.md),
  point 6) is not concerned: it still lists only what Spotify plays.
- French edition words in the title rule (`EDITION_WORDS`) are a separate
  question, not settled here.

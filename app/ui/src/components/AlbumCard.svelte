<script lang="ts">
  // An album (mockup "album card"): its tracks in order, what the engine
  // draws from it, the gestures on each track, the artist's other records.
  import { ask, onDiscography, onSpotifyAlbum, queueTrack, send, type SpotifyAlbum } from "../lib/frontier";
  import { go, names, route } from "../lib/route.svelte";
  import { plays } from "../lib/wording";
  import { t, plural } from "../lib/i18n/index.svelte";
  import type { AlbumCard } from "../lib/bindings/AlbumCard";
  import type { AlbumTrack } from "../lib/bindings/AlbumTrack";
  import Cover from "./Cover.svelte";
  import Icon from "./Icon.svelte";
  import ReleaseTile from "./ReleaseTile.svelte";
  import UnmatchedReleases from "./UnmatchedReleases.svelte";

  let { slug, title, row = null, track: known = null }: {
    slug: string; title: string; row?: number | null; track?: { title: string; uri: string } | null;
  } = $props();
  /** Why the album does not show, as the core says it; `waiting`: what it
   * waits for is underway, and the page asks again when it comes. */
  let why = $state<string | null>(null);
  let waiting = $state(false);
  let album = $state<AlbumCard | null>(null);
  let missing = $state(false);
  /** Not in the discography, opened from a journey's row: the album as
   * Spotify has it, alone (`tA`) — nothing of it written to the catalog. */
  let lone = $state<SpotifyAlbum | null>(null);
  let fetching = $state(false);

  function load() {
    if (!slug) return lonely();
    ask({ Album: { slug, title } }).then((r) => {
      if (typeof r === "object" && "Album" in r) { album = r.Album; missing = false; why = null; waiting = false; return; }
      if (typeof r === "object" && "NoAlbum" in r) { why = r.NoAlbum.why; waiting = r.NoAlbum.loading; }
      // what is underway may bring it: Spotify's own only when it will not
      if (waiting) missing = true;
      else lonely();
    });
  }
  function lonely() {
    missing = true;
    if (fetching || lone) return;
    // from a row of the journey, or from a track known outright (a top)
    const asked = row !== null ? send({ SpotifyAlbum: { row } })
      : known ? send({ TrackAlbum: { slug, artist: names[slug] ?? "", title: known.title, uri: known.uri } })
      : null;
    if (!asked) return;
    fetching = true;
    asked.then((a) => { if (a === "Refused") fetching = false; });
  }
  $effect(() => {
    load();
    const off = onDiscography((s) => s === slug && load());
    const offAlbum = onSpotifyAlbum((a) => { lone = a; fetching = false; });
    return () => { off.then((u) => u()); offAlbum.then((u) => u()); };
  });
  const head = $derived(lone?.tracks[0] ?? null);
  /** Opened from its artist's card: the app's way back already leads there. */
  const fromCard = (s: string) => { const left = route.behind.at(-1)?.screen; return left?.name === "artist" && left.slug === s; };
  async function startLone(t: { title: string; uri: string }) {
    await send({ Start: { seed: { Track: { slug: lone!.slug, title: t.title, uri: t.uri } } } });
    go({ name: "listening" });
  }

  // the album rides along: a like given here is this album's (0062)
  const named = (t: AlbumTrack) => ({ Named: { slug, artist: album!.artist, title: t.title, album: title } });
  async function track(t: AlbumTrack, gesture: "Like" | "Ban") {
    await send({ Track: { aim: named(t), gesture } });
    load();
  }
  async function toggleTop(t: AlbumTrack) {
    await send({ SetTops: { slug, add: t.card_top ? [] : [t.title], remove: t.card_top ? [t.card_top] : [] } });
    load();
  }
  /** The album's own like (0063), apart from its tracks'. */
  async function likeAlbum() {
    await send({ LikeAlbum: { slug, title, like: !album!.liked } });
    load();
  }
  // by album (0063): this album whole, then albums follow; by track: the
  // album whole, then the branches fork from the artist, as before — the
  // mockup "Album card · like the album" keeps both
  async function startAlbum(byAlbum: boolean) {
    const tracks = album!.tracks.filter((t) => !t.banned).map((t) => [t.title, t.uri] as [string, string | null]);
    await send({ StartAlbum: { slug, name: album!.artist, tracks, ...(byAlbum ? { album: title } : {}) } });
    go({ name: "listening" });
  }
  async function startTrack(t: AlbumTrack) {
    await send({ Start: { seed: { Track: { slug, title: t.title, uri: t.uri } } } });
    go({ name: "listening" });
  }
  const time = (ms: number) => (ms ? `${Math.floor(ms / 60000)}:${String(Math.floor(ms / 1000) % 60).padStart(2, "0")}` : "");
  const nTop = $derived(album ? album.tracks.filter((t) => t.card_top).length : 0);
  const nLiked = $derived(album ? album.tracks.filter((t) => t.liked).length : 0);
  const nTail = $derived(album ? album.tracks.filter((t) => !t.card_top && !t.liked && !t.banned).length : 0);
</script>

{#if missing && lone && head}
  <main>
    {#if lone.carded && !fromCard(lone.slug)}<nav class="back"><button class="small" onclick={() => go({ name: "artist", slug: lone!.slug })}>{t("{name}'s card →", { name: lone.artist })}</button></nav>{/if}
    <section class="album">
      <div class="who">
        <Cover url={head.cover ?? null} size={212} alt={t("cover of {title}", { title: head.album })} />
        <div class="titles">
          <span class="meta">{t(head.single ? "single / EP" : "album")} · {head.released.slice(0, 4) || "—"} · {t("as Spotify has it, not in the discography")}</span>
          <h1 class="mono">{head.album}</h1>
          {#if lone.carded}<button class="mono artist" onclick={() => go({ name: "artist", slug: lone!.slug })}>{lone.artist}</button>
          {:else}<span class="mono artist plain">{lone.artist}</span>{/if}
        </div>
      </div>
    </section>
    <section class="rest">
      <div class="tracks">
        <div class="head"><h2>{t("tracks")}</h2><span class="small meta">{plural(lone.tracks.length, "{n} track, in album order", "{n} tracks, in album order")}{lone.carded ? "" : ` · ${t("its artist has no card: these can be queued, not started from")}`}</span></div>
        {#each lone.tracks as tk}
          <div class="row" class:asked={tk.uri === lone.uri}>
            <span class="mono n">{tk.number || ""}</span>
            <div class="mono what"><span class="t">{tk.title}</span>
              <span class="small meta">{tk.uri === lone.uri ? `${t("the track you opened it from")} · ` : ""}{time(tk.duration_ms)}</span></div>
            <div class="acts">
              <button class="ico" title={t("play it next")} aria-label={t("play {title} next", { title: tk.title })}
                onclick={() => queueTrack({ slug: lone!.slug, artist: lone!.artist, title: tk.title, uri: tk.uri }, true)}><Icon name="next_up" size={20} /></button>
              <button class="ico" title={t("add it to the queue")} aria-label={t("add {title} to the queue", { title: tk.title })}
                onclick={() => queueTrack({ slug: lone!.slug, artist: lone!.artist, title: tk.title, uri: tk.uri }, false)}><Icon name="queue" size={20} /></button>
              {#if lone.carded}<button class="ico go" title={t("start a journey from this track")} onclick={() => startLone(tk)}>→</button>{/if}
            </div>
          </div>
        {/each}
      </div>
    </section>
  </main>
{:else if missing}
  <p class="pad meta">{title || t("this album")} — {fetching ? t("not in the discography as matched: asking Spotify for it…") : why ?? t("not in the discography")}</p>
{:else if album}
  <main>
    <!-- the artist's name below is a link too, but not one you think of
         clicking (Joel, 2026-12-02): the way back says so -->
    {#if !fromCard(slug)}<nav class="back"><button class="small" onclick={() => go({ name: "artist", slug })}>{t("{name}'s card →", { name: album.artist })}</button></nav>{/if}
    <section class="album">
      <div class="who">
        <Cover url={album.release.cover} size={212} alt={t("cover of {title}", { title: album.release.title })} />
        <div class="titles">
          <span class="meta">{t(album.release.single ? "single / EP" : "album")} · {album.release.year ?? "—"}</span>
          <h1 class="mono">{album.release.title}</h1>
          <button class="mono artist" onclick={() => go({ name: "artist", slug })}>{album.artist}</button>
          <div class="row-acts">
            <button class="btn go" onclick={() => startAlbum(true)}><span aria-hidden="true">▶</span> {t("listen to the album, then more albums")}</button>
            <button class="btn" onclick={() => startAlbum(false)}><span class="accent" aria-hidden="true">→</span> {t("a journey by track from it")}</button>
            <button class="ico heart" class:liked={album.liked} aria-pressed={album.liked}
              aria-label={t(album.liked ? "album liked: remove the like" : "like this album")} title={t(album.liked ? "album liked" : "like this album")}
              onclick={likeAlbum}><Icon name="heart" size={22} /></button>
          </div>
        </div>
      </div>
      <div class="draws">
        <h2>{t("what the engine draws from it")}</h2>
        <span class="mono"><span class="top">♪</span> {plural(nTop, "{n} top track", "{n} top tracks")} <span class="meta">{t("play first")}</span></span>
        <span class="mono"><span class="top">♥︎</span> {plural(nLiked, "{n} liked", "{n} liked|many")} <span class="meta">{t("come back more often")}</span></span>
        <span class="mono"><span class="tail">·</span> {t("{n} in the long tail", { n: nTail })} <span class="meta">{t("only when the comfort zone is wide")}</span></span>
      </div>
    </section>
    <section class="rest">
      <div class="tracks">
        <div class="head"><h2>{t("tracks")}</h2><span class="small meta">{plural(album.tracks.length, "{n} track, in album order", "{n} tracks, in album order")}</span></div>
        {#each album.tracks as tk}
          <div class="row" class:banned={tk.banned}>
            <span class="mono n">{tk.number || ""}</span>
            <div class="mono what">
              <span class="t">{tk.title}</span>
              <span class="small meta"><span class:top={tk.card_top || tk.liked} class:tail={!tk.card_top && !tk.liked}>{tk.liked ? "♥︎" : tk.card_top ? "♪" : "·"}</span>
                {t(tk.banned ? "never again" : tk.card_top ? "top" : tk.liked ? "liked" : "long tail")} · {plays(tk.plays)}{tk.duration_ms ? ` · ${time(tk.duration_ms)}` : ""}</span>
            </div>
            <div class="acts">
              <button class="ico mono" class:on={tk.card_top} aria-pressed={!!tk.card_top} title={t(tk.card_top ? "a top track — click to remove" : "make it a top track")} onclick={() => toggleTop(tk)}>♪</button>
              <button class="ico heart" class:liked={tk.liked} aria-pressed={tk.liked} title={t(tk.liked ? "liked — click to remove" : "more often")} onclick={() => track(tk, "Like")}><Icon name="heart" size={20} /></button>
              <button class="ico danger" title={t("never again")} aria-label={t("never again: never play this track")} onclick={() => track(tk, "Ban")}><Icon name="never" size={20} /></button>
              <button class="ico" title={t("play it next")} aria-label={t("play {title} next", { title: tk.title })}
                onclick={() => queueTrack({ slug, artist: album!.artist, title: tk.title, uri: tk.uri }, true)}><Icon name="next_up" size={20} /></button>
              <button class="ico" title={t("add it to the queue")} aria-label={t("add {title} to the queue", { title: tk.title })}
                onclick={() => queueTrack({ slug, artist: album!.artist, title: tk.title, uri: tk.uri }, false)}><Icon name="queue" size={20} /></button>
              <button class="ico go" title={t("start a journey from this track")} onclick={() => startTrack(tk)}>→</button>
            </div>
          </div>
        {/each}
      </div>
      <div class="others">
        <div class="head"><h2>{t("more from {name}", { name: album.artist })}</h2><span class="small meta">{plural(album.others.length, "{n} release, newest first", "{n} releases, newest first")}</span></div>
        <div class="tiles">{#each album.others as release}<ReleaseTile {slug} {release} />{/each}</div>
        <UnmatchedReleases {slug} unmatched={album.unmatched} onchange={load} />
      </div>
    </section>
  </main>
{:else}
  <p class="pad meta">…</p>
{/if}

<style>
  .pad { padding: var(--space-9); }
  .back { padding: var(--space-5) var(--space-9) 0; line-height: 1; }
  .back button { color: var(--text-meta); }
  .back button:hover { color: var(--text-bright); }
  .album { display: flex; flex-wrap: wrap; gap: var(--space-9) 48px; padding: var(--space-9); align-items: flex-end; }
  .who { flex: 2 1 520px; display: flex; flex-wrap: wrap; align-items: flex-end; gap: var(--space-9); }
  .titles { display: flex; flex-direction: column; gap: var(--space-3); min-width: 0; }
  h1 { margin: 0; font-size: var(--text-2xl); line-height: var(--leading-tight); color: var(--text-bright); }
  .artist { font-size: var(--text-lg); text-align: left; color: var(--role-catalog); }
  .artist:hover { opacity: .5; }
  .accent { color: var(--role-branch); font-weight: 700; }
  .draws { flex: 1 1 300px; display: flex; flex-direction: column; gap: var(--space-2); }
  h2 { margin: 0 0 var(--space-3); font-size: var(--text-cell); color: var(--text-bright); }
  .top { color: var(--role-playing); }
  .tail { color: var(--role-vector); }
  .rest { display: flex; flex-wrap: wrap; gap: var(--space-9) 48px; padding: var(--space-9); border-top: var(--border-panel); background: var(--surface-panel); }
  .tracks { flex: 1 1 520px; min-width: 0; }
  .head { display: flex; flex-direction: column; margin-bottom: var(--space-5); }
  .row { display: flex; align-items: center; gap: var(--space-6); padding: var(--space-2) 0; border-bottom: 1px solid var(--rule-color); }
  .row.banned .t { text-decoration: line-through; color: var(--text-meta); }
  .row.asked .t { color: var(--role-playing); }
  .plain { color: var(--text-bright); }
  .n { width: 3ch; text-align: right; color: var(--text-meta); }
  .what { flex-grow: 1; min-width: 0; display: flex; flex-direction: column; }
  .t { color: var(--text-bright); font-weight: 700; }
  .acts { display: flex; gap: 2px; }
  .ico { width: 36px; height: 36px; border-radius: 6px; display: inline-flex; align-items: center; justify-content: center; color: var(--text-meta); }
  .ico:hover { background: var(--surface-raised); }
  .ico.on { color: var(--role-playing); font-weight: 700; }
  .heart { color: var(--role-playing); }
  .heart.liked :global(svg path) { fill: currentColor; }
  .danger { color: var(--role-danger); }
  .row-acts { display: flex; align-items: center; gap: var(--space-5); }
  .go { color: var(--role-branch); font-weight: 700; }
  .others { flex: 1 1 420px; min-width: 0; }
  .tiles { display: flex; flex-wrap: wrap; gap: var(--space-9) var(--space-8); }
</style>

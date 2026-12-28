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
  /** The album in its order, the tracks Spotify does not play here greyed
   * in their place (Joel, 2026-12-28). */
  const inOrder = $derived(album
    ? [...album.tracks.map((tk) => ({ tk, off: null })), ...album.blocked.map((off) => ({ tk: null, off }))]
        .sort((x, y) => { const a = x.tk ?? x.off!, b = y.tk ?? y.off!; return a.disc - b.disc || a.number - b.number; })
    : []);
  const nTop = $derived(album ? album.tracks.filter((t) => t.card_top).length : 0);
  const nLiked = $derived(album ? album.tracks.filter((t) => t.liked).length : 0);
  const nTail = $derived(album ? album.tracks.filter((t) => !t.card_top && !t.liked && !t.banned).length : 0);
</script>

{#snippet acts(tk: { title: string; uri: string | null }, who: { slug: string; artist: string }, start: (() => void) | null)}
  <button class="sg-ico sg-ico-s" title={t("play it next")} aria-label={t("play {title} next", { title: tk.title })}
    onclick={() => queueTrack({ slug: who.slug, artist: who.artist, title: tk.title, uri: tk.uri }, true)}><Icon name="next_up" size={18} /></button>
  <button class="sg-ico sg-ico-s" title={t("add it to the queue")} aria-label={t("add {title} to the queue", { title: tk.title })}
    onclick={() => queueTrack({ slug: who.slug, artist: who.artist, title: tk.title, uri: tk.uri }, false)}><Icon name="queue" size={18} /></button>
  {#if start}<button class="sg-ico sg-ico-s go" title={t("start a journey from this track")} onclick={start}><Icon name="go" size={18} /></button>{/if}
{/snippet}

{#if missing && lone && head}
  <main>
    {#if lone.carded && !fromCard(lone.slug)}<nav class="back"><button onclick={() => go({ name: "artist", slug: lone!.slug })}>{t("{name}'s card →", { name: lone.artist })}</button></nav>{/if}
    <section class="hero">
      <Cover url={head.cover ?? null} name={head.album} size={220} alt={t("cover of {title}", { title: head.album })} />
      <div class="titles">
        <span class="sg-kick">{t(head.single ? "single / EP" : "album")} · {head.released.slice(0, 4) || "—"} · {t("as Spotify has it, not in the discography")}</span>
        <h1 class="sg-h1">{head.album}</h1>
        {#if lone.carded}<button class="artist" onclick={() => go({ name: "artist", slug: lone!.slug })}>{lone.artist}</button>
        {:else}<span class="artist plain">{lone.artist}</span>{/if}
      </div>
    </section>
    <section class="rest">
      <div class="panel tracks">
        <div class="head"><h2 class="sg-title">{t("tracks")}</h2><span class="small meta">{plural(lone.tracks.length, "{n} track, in album order", "{n} tracks, in album order")}{lone.carded ? "" : ` · ${t("its artist has no card: these can be queued, not started from")}`}</span></div>
        {#each lone.tracks as tk}
          <div class="row sg-lr" class:asked={tk.uri === lone.uri}>
            <span class="n tn">{tk.number || ""}</span>
            <div class="what"><span class="sg-name t">{tk.title}</span>
              <span class="small meta">{tk.uri === lone.uri ? `${t("the track you opened it from")} · ` : ""}{time(tk.duration_ms)}</span></div>
            <div class="acts">{@render acts(tk, { slug: lone.slug, artist: lone.artist }, lone.carded ? () => startLone(tk) : null)}</div>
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
    {#if !fromCard(slug)}<nav class="back"><button onclick={() => go({ name: "artist", slug })}>{t("{name}'s card →", { name: album.artist })}</button></nav>{/if}
    <section class="hero">
      <Cover url={album.release.cover} name={album.release.title} size={220} alt={t("cover of {title}", { title: album.release.title })} />
      <div class="titles">
        <span class="sg-kick">{t(album.release.single ? "single / EP" : "album")} · {album.release.year ?? "—"}</span>
        <h1 class="sg-h1">{album.release.title}</h1>
        <button class="artist" onclick={() => go({ name: "artist", slug })}>{album.artist}</button>
        <div class="row-acts">
          <button class="sg-btn sg-btn-go" onclick={() => startAlbum(true)}><Icon name="play" size={16} /> {t("listen to the album, then more albums")}</button>
          <button class="sg-btn" onclick={() => startAlbum(false)}><Icon name="go" size={16} /> {t("a journey by track from it")}</button>
          <button class="sg-ico sg-ico-s heart" class:liked={album.liked} aria-pressed={album.liked}
            aria-label={t(album.liked ? "album liked: remove the like" : "like this album")} title={t(album.liked ? "album liked" : "like this album")}
            onclick={likeAlbum}><Icon name="heart" size={20} /></button>
        </div>
      </div>
      <div class="draws">
        <h3>{t("what the engine draws from it")}</h3>
        <span><i class="on"></i><span><b>{plural(nTop, "{n} top track", "{n} top tracks")}</b> {t("play first")}</span></span>
        <span><i class="on"></i><span><b>{plural(nLiked, "{n} liked", "{n} liked|many")}</b> {t("come back more often")}</span></span>
        <span><i></i><span><b>{t("{n} in the long tail", { n: nTail })}</b>, {t("only when the comfort zone is wide")}</span></span>
      </div>
    </section>
    <section class="rest">
      <div class="panel tracks">
        <div class="head"><h2 class="sg-title">{t("tracks")}</h2><span class="small meta">{album.blocked.length
          ? t(plural(album.tracks.length, "{n} track of {all} plays, in album order", "{n} tracks of {all} play, in album order"), { all: inOrder.length })
          : plural(album.tracks.length, "{n} track, in album order", "{n} tracks, in album order")}</span></div>
        {#each inOrder as { tk, off }}
          {#if off}
          <div class="row sg-lr off">
            <span class="n tn">{off.number || ""}</span>
            <div class="what">
              <span class="sg-name t">{off.title}</span>
              <span class="small meta">{t("not available on Spotify in your country")}{off.duration_ms ? ` · ${time(off.duration_ms)}` : ""}</span>
            </div>
          </div>
          {:else if tk}
          <div class="row sg-lr" class:banned={tk.banned}>
            <span class="n tn">{tk.number || ""}</span>
            <div class="what">
              <span class="sg-name t">{tk.title}</span>
              <span class="small meta"><span class:top={tk.card_top || tk.liked}>{t(tk.banned ? "never again" : tk.card_top ? "top" : tk.liked ? "liked" : "long tail")}</span> · {plays(tk.plays)}{tk.duration_ms ? ` · ${time(tk.duration_ms)}` : ""}</span>
            </div>
            <div class="acts">
              <button class="sg-ico sg-ico-s note" class:on={tk.card_top} aria-pressed={!!tk.card_top} title={t(tk.card_top ? "a top track — click to remove" : "make it a top track")} onclick={() => toggleTop(tk)}>♪</button>
              <button class="sg-ico sg-ico-s heart" class:liked={tk.liked} aria-pressed={tk.liked} title={t(tk.liked ? "liked — click to remove" : "more often")} onclick={() => track(tk, "Like")}><Icon name="heart" size={18} /></button>
              <button class="sg-ico sg-ico-s danger" title={t("never again")} aria-label={t("never again: never play this track")} onclick={() => track(tk, "Ban")}><Icon name="never" size={18} /></button>
              {@render acts(tk, { slug, artist: album.artist }, () => startTrack(tk))}
            </div>
          </div>
          {/if}
        {/each}
      </div>
      <div class="panel others">
        <div class="head"><h2 class="sg-title">{t("more from {name}", { name: album.artist })}</h2><span class="small meta">{plural(album.others.length, "{n} release, newest first", "{n} releases, newest first")}</span></div>
        <div class="tiles">{#each album.others as release}<ReleaseTile {slug} {release} />{/each}</div>
        <UnmatchedReleases {slug} unmatched={album.unmatched} onchange={load} />
      </div>
    </section>
  </main>
{:else}
  <p class="pad meta">…</p>
{/if}

<style>
  main { display: flex; flex-direction: column; padding: 0 48px 48px; }
  .pad { padding: 24px 48px; margin: 0; }
  .meta { color: var(--ink-quiet); }
  .back { padding: 0 0 10px; line-height: 1; }
  .back button { font-size: var(--size-meta); color: var(--ink-quiet); }
  .back button:hover { color: var(--ink); }
  /* the record, big, its title beside, what the engine draws on glass */
  .hero { display: flex; flex-wrap: wrap; align-items: flex-end; gap: 24px 32px; padding: 8px 0 36px; }
  .titles { flex: 1 1 380px; display: flex; flex-direction: column; gap: 10px; min-width: 0; }
  .artist { align-self: flex-start; font-family: var(--font-display); font-weight: 600; font-size: 20px; text-align: left; color: var(--role-catalog); }
  .artist:hover { text-decoration: underline; text-underline-offset: 4px; }
  .plain { color: var(--ink); }
  .row-acts { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; padding-top: 8px; }
  .draws { flex: 0 1 400px; display: flex; flex-direction: column; gap: 10px; padding: 22px; border-radius: var(--radius-l);
    background: var(--veil-1); border: 1px solid var(--line); font-size: 14px; color: var(--ink-quiet); }
  .draws h3 { margin: 0 0 2px; font-family: var(--font-display); font-weight: 600; font-size: var(--size-text); color: var(--ink); }
  .draws > span { display: flex; align-items: baseline; gap: 10px; }
  .draws i { flex: none; width: 8px; height: 8px; border-radius: 50%; background: var(--ink-faint); }
  .draws i.on { background: var(--role-playing); }
  .draws b { font-weight: 600; color: var(--ink); }
  /* the tracks and the artist's other records, side by side on glass */
  .rest { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 20px; align-items: start; }
  .panel { padding: 28px; border-radius: var(--radius-l); background: var(--veil-1); border: 1px solid var(--line); min-width: 0; }
  .head { display: flex; flex-wrap: wrap; align-items: baseline; gap: 6px 14px; padding-bottom: 14px; }
  h2 { margin: 0; }
  .row { grid-template-columns: 28px minmax(0, 1fr) auto; }
  .row.banned .t { text-decoration: line-through; color: var(--ink-faint); }
  .row.off .t, .row.off .n, .row.off .meta { color: var(--ink-faint); }
  .row.asked { background: var(--role-playing-tint); }
  .row.asked .t { color: var(--role-playing); }
  .n { text-align: right; font-size: var(--size-label); color: var(--ink-quiet); }
  .what { display: flex; flex-direction: column; min-width: 0; }
  .what > * { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .t { color: var(--ink); }
  .top { color: var(--role-playing); font-weight: 600; }
  .acts { display: flex; align-items: center; gap: 2px; }
  .acts :global(.sg-ico) { color: var(--ink-quiet); }
  .acts :global(.sg-ico:hover) { color: var(--ink); }
  .acts :global(.go), .acts :global(.go:hover) { color: var(--role-branch); }
  .note { font-size: 16px; }
  .note.on, .acts .note.on { color: var(--role-playing); }
  .heart.liked, .acts .heart.liked { color: var(--role-playing); }
  .heart.liked :global(svg path) { fill: currentColor; }
  .acts .danger:hover { color: var(--role-danger); background: var(--role-danger-tint); }
  .tiles { display: grid; grid-template-columns: repeat(auto-fill, minmax(120px, 1fr)); gap: 22px 18px; }
  @media (max-width: 1100px) {
    main { padding: 0 24px 24px; }
    .rest { grid-template-columns: minmax(0, 1fr); }
  }
</style>

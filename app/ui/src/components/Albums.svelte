<script lang="ts" module>
  // what was asked of the list outlives a visit to an album and back
  const kept = { query: "", only: "" as Only, sort: "last listened" as Sort, desc: true };
  type Only = "" | "not heard this month" | "often listened";
  type Sort = "album" | "artist" | "year" | "listened whole" | "last listened";
</script>

<script lang="ts">
  // My albums (0063), the header's entry: the liked albums as a list
  // (mockup "Albums-List", Joel, 2026-12-12) — each starts a journey by
  // album, the record whole and three more shown from its start. With no
  // album liked, the records already heard whole, else the artists heard
  // the most and their records (mockup "Albums-Empty", the two ideas Joel
  // kept the same day).
  import { onMount } from "svelte";
  import { ask, send } from "../lib/frontier";
  import { go } from "../lib/route.svelte";
  import type { Albums } from "../lib/bindings/Albums";
  import type { AlbumRow } from "../lib/bindings/AlbumRow";
  import Cover from "./Cover.svelte";
  import SortHead from "./SortHead.svelte";
  import Icon from "./Icon.svelte";
  import { t, plural } from "../lib/i18n/index.svelte";

  let page = $state<Albums | null>(null);
  /** Opened with no album liked: the suggestions stay until we leave,
   * the hearts given there filling in place. */
  let empty = $state(false);
  let query = $state(kept.query);
  let only = $state<Only>(kept.only);
  let sort = $state<Sort>(kept.sort);
  let desc = $state(kept.desc);
  let picked = $state<string | null>(null);
  $effect(() => { kept.query = query; kept.only = only; kept.sort = sort; kept.desc = desc; });

  onMount(() => ask("Albums").then((r) => {
    if (typeof r === "object" && "Albums" in r) {
      page = r.Albums;
      empty = r.Albums.liked.length === 0;
    }
  }));

  const key = (a: AlbumRow) => `${a.slug}\n${a.title}`;
  const fold = (s: string) => s.normalize("NFD").replace(/[̀-ͯ]/g, "").toLowerCase();
  /** Every row on show, wherever it is, by album: a heart flips them all. */
  const every = $derived(page ? [...page.liked, ...page.heard, ...page.artists.flatMap((g) => g.albums)] : []);
  const likedCount = $derived(new Set(every.filter((a) => a.liked).map(key)).size);

  async function toggle(a: AlbumRow) {
    const like = !a.liked;
    await send({ LikeAlbum: { slug: a.slug, title: a.title, like } });
    for (const row of every) if (key(row) === key(a)) row.liked = like;
  }
  async function listen(a: AlbumRow) {
    if (!a.tracks.length) return open(a);
    await send({ StartAlbum: { slug: a.slug, name: a.artist, tracks: a.tracks, album: a.title } });
    go({ name: "listening" });
  }
  const open = (a: AlbumRow) => go({ name: "album", slug: a.slug, title: a.title });

  const never = Number.MAX_SAFE_INTEGER;
  // each column's order, and the way a first click sorts it (Joel,
  // 2026-12-12): titles and artists from a, an artist's records by year,
  // the newest, the most heard and the last heard first
  const orders: Record<Sort, (x: AlbumRow, y: AlbumRow) => number> = {
    "album": (x, y) => x.title.localeCompare(y.title),
    "artist": (x, y) => x.artist.localeCompare(y.artist) || (x.year ?? 0) - (y.year ?? 0),
    "year": (x, y) => (x.year ?? 0) - (y.year ?? 0),
    "listened whole": (x, y) => x.whole - y.whole,
    "last listened": (x, y) => (y.days ?? never) - (x.days ?? never),
  };
  const firstDesc: Record<Sort, boolean> = { "album": false, "artist": false, "year": true, "listened whole": true, "last listened": true };
  const sortBy = (o: Sort) => { if (sort === o) desc = !desc; else { sort = o; desc = firstDesc[o]; } };
  const keeps: Record<Only, (a: AlbumRow) => boolean> = {
    "": () => true,
    "not heard this month": (a) => a.days === null || a.days > 30,
    "often listened": (a) => a.whole >= 5,
  };
  const shown = $derived.by(() => {
    if (!page) return [];
    const q = fold(query.trim());
    return page.liked
      .filter((a) => !q || fold(a.title).includes(q) || fold(a.artist).includes(q))
      .filter(keeps[only])
      .sort((x, y) => (desc ? -1 : 1) * orders[sort](x, y));
  });
  const most = $derived(Math.max(1, ...(page?.liked ?? []).map((a) => a.whole)));

  /** "let forkstify pick one": a draw by weight — the comfort dial on how
   * familiar each album is, stepped back when heard lately (0063). */
  function pick() {
    const pool = (page?.liked ?? []).filter((a) => a.liked && a.tracks.length);
    if (!pool.length) return;
    let r = Math.random() * pool.reduce((s, a) => s + Math.max(a.weight, 1e-4), 0);
    const a = pool.find((x) => (r -= Math.max(x.weight, 1e-4)) <= 0) ?? pool[pool.length - 1];
    picked = key(a);
    if (!shown.some((x) => key(x) === picked)) { query = ""; only = ""; }
    requestAnimationFrame(() => document.getElementById(`al-${picked}`)?.scrollIntoView({ block: "center", behavior: "smooth" }));
  }

  function ago(days: number | null): string {
    if (days === null) return t("never");
    if (days < 1) return t("today");
    if (days < 7) return t("{n}d ago", { n: days });
    if (days < 60) return t("{n}w ago", { n: Math.round(days / 7) });
    return t("{n}mo ago", { n: Math.round(days / 30) });
  }
  const wholeLine = (a: AlbumRow) => (a.whole ? t("played whole {n}×", { n: a.whole }) : t("never played whole"));
</script>

{#snippet heart(a: AlbumRow)}
  <button class="ico heart" class:liked={a.liked} aria-pressed={a.liked}
    aria-label={a.liked ? t("liked: take {title} out of my albums", { title: a.title }) : t("like {title}: keep it in my albums", { title: a.title })}
    title={a.liked ? t("album liked") : t("like this album")} onclick={() => toggle(a)}><Icon name="heart" size={22} /></button>
{/snippet}

{#snippet tile(a: AlbumRow, why: string)}
  <div class="tile">
    <button class="pic" tabindex="-1" aria-hidden="true" onclick={() => open(a)}><Cover url={a.cover} size={160} /></button>
    <div class="under">
      <div class="who">
        <button class="mono name" onclick={() => open(a)}>{a.title}</button>
        <span class="mono">{a.artist}</span>
      </div>
      {@render heart(a)}
    </div>
    <span class="small meta">{why}</span>
  </div>
{/snippet}

<main>
  <section class="top" aria-label={t("my albums")}>
    <div class="title">
      <div class="grow words">
        <h1 class="mono">{t("my albums")}</h1>
        <span class="meta">{!page ? t("reading your albums…") : likedCount ? plural(likedCount, "{n} album liked", "{n} albums liked") : t("none yet")}{#if page && !empty} · {t("start one: it plays whole, and three more show from the start — forkstify picks if you don't")}{/if}</span>
      </div>
      {#if page && !empty}
        <button class="btn pick" onclick={pick}><span aria-hidden="true" class="branch">↻</span> {t(picked ? "pick again" : "let forkstify pick one")}</button>
      {/if}
    </div>
    {#if page && !empty}
      <div class="tools">
        <label for="aq" class="hidden">{t("filter my albums")}</label>
        <input id="aq" class="in" type="search" placeholder={t("an album or an artist")} bind:value={query} />
        <div class="group" role="group" aria-label={t("only")}><span class="small meta">{t("only:")}</span>
          {#each ["not heard this month", "often listened"] as const as o}
            <button class="btn s" class:on={only === o} aria-pressed={only === o} onclick={() => (only = only === o ? "" : o)}>{t(o)}</button>
          {/each}
        </div>
      </div>
    {/if}
  </section>

  {#if page && !empty}
    <section class="list" aria-label={t("the albums")}>
      <div class="row head small meta"><span></span>{#each ["album", "artist", "year", "listened whole", "last listened"] as const as o}<SortHead label={t(o)} on={sort === o} {desc} onclick={() => sortBy(o)} />{/each}<span></span></div>
      {#each shown as a (key(a))}
        {@const here = picked === key(a)}
        <div class="row" class:pick={here} class:gone={!a.liked} id="al-{key(a)}">
          <button class="pic" tabindex="-1" aria-hidden="true" onclick={() => open(a)}><Cover url={a.cover} size={40} /></button>
          <div class="who"><button class="mono name" onclick={() => open(a)}>{a.title}</button></div>
          <div class="who"><button class="artist" onclick={() => go({ name: "artist", slug: a.slug })}>{a.artist}</button></div>
          <span class="small meta mono">{a.year ?? ""}</span>
          <span class="whole" title={wholeLine(a)}>
            <span class="segs" role="img" aria-label={wholeLine(a)}>
              {#each [1, 2, 3, 4, 5] as i}<span class="s" class:on={a.whole > 0 && i <= Math.max(1, Math.round((a.whole / most) * 5))}></span>{/each}
            </span>
            <span class="small mono">{a.whole}×</span>
          </span>
          <span class="small meta mono">{ago(a.days)}</span>
          <div class="marks">
            {#if here}<span class="small picked">{t("picked")}</span>{/if}
            {@render heart(a)}
            <button class="play" aria-label={t("listen to {title}, {artist}, whole", { title: a.title, artist: a.artist })}
              title={a.tracks.length ? t("listen to the album, then more albums") : t("open the album")} onclick={() => listen(a)}><Icon name="play" size={16} /></button>
          </div>
        </div>
      {/each}
      {#if !shown.length}<p class="meta pad">{t("No album matches this filter.")}</p>{/if}
    </section>
  {:else if page}
    <section class="list empty" aria-label={t("albums to like")}>
      {#if page.heard.length}
        <p class="lead">{t("No album liked yet. These are the records you already play from start to finish: a heart keeps one here, ready to play whole.")}</p>
        <div class="sub"><h2>{t("the albums you already listen to whole")}</h2><span class="small meta">{t("from your listens: most of the record played, twice or more")}</span></div>
        <div class="strip">
          {#each page.heard as a (key(a))}{@render tile(a, `${wholeLine(a)} · ${ago(a.days)}`)}{/each}
        </div>
      {:else if page.artists.length}
        <p class="lead">{t("No album liked yet, and none heard whole so far. The artists you listen to the most, and their records: a heart keeps the ones you come back to.")}</p>
        {#each page.artists as g (g.slug)}
          <div class="group-artist">
            <div class="sub"><h2 class="mono"><button onclick={() => go({ name: "artist", slug: g.slug })}>{g.artist}</button></h2><span class="small meta">{plural(g.albums.length, "{n} album", "{n} albums")}</span></div>
            <div class="strip">
              {#each g.albums as a (key(a))}{@render tile(a, wholeLine(a))}{/each}
            </div>
          </div>
        {/each}
      {:else}
        <p class="lead">{t("No album liked yet. Open an album and press the heart beside its title: it joins your albums, and each of them starts a journey by album — the record whole, then three more.")}</p>
      {/if}
    </section>
  {/if}
</main>

<style>
  main { flex-grow: 1; display: flex; flex-direction: column; }
  .top { display: flex; flex-direction: column; gap: var(--space-8); padding: var(--space-9); }
  .title { display: flex; flex-wrap: wrap; align-items: flex-end; gap: var(--space-8) var(--space-9); }
  .words { display: flex; flex-direction: column; gap: var(--space-3); min-width: 0; }
  h1 { margin: 0; font-size: var(--text-2xl); line-height: var(--leading-tight); color: var(--text-bright); }
  h2 { margin: 0; font-size: var(--text-lg); color: var(--text-bright); }
  h2 button:hover { opacity: .5; }
  .grow { flex: 1 1 520px; }
  .pad { padding: var(--space-6) 0; margin: 0; }
  .pick { border: 2px solid var(--role-branch); font-weight: 700; color: var(--text-bright); }
  .branch { color: var(--role-branch); }
  .tools { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-6) var(--space-9); }
  .hidden { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  .in { width: 220px; height: 32px; box-sizing: border-box; padding: 0 var(--space-5);
    background: var(--surface-panel); color: var(--text-bright); border: 1px solid var(--text-dim); border-radius: 6px; font: inherit; }
  .group { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-3); }
  .btn.s { min-height: 32px; padding: 0 var(--space-5); font-size: var(--text-term); }
  .btn.on { border-color: var(--role-branch); background: var(--surface-raised); font-weight: 700; }
  .list { flex-grow: 1; box-sizing: border-box; padding: var(--space-9); border-top: var(--border-panel); background: var(--surface-panel);
    display: flex; flex-direction: column; }
  .row { display: grid; grid-template-columns: 40px minmax(0, 2fr) minmax(0, 1fr) 64px 150px 120px 150px; align-items: center; justify-items: start;
    gap: 0 var(--space-9); padding: 10px 0; border-bottom: 1px solid var(--rule-color); }
  .row > * { min-width: 0; }
  .row.head { padding-top: 0; }
  .row.pick { box-shadow: inset 3px 0 0 var(--role-branch); }
  .row.pick .pic { margin-left: var(--space-5); }
  .row.gone { opacity: .4; }
  .pic:hover, .name:hover, .artist:hover { opacity: .5; }
  .who { display: flex; flex-direction: column; min-width: 0; }
  .who > * { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; max-width: 100%; text-align: left; }
  .name { font-weight: 700; color: var(--text-bright); }
  .whole { display: flex; align-items: center; gap: var(--space-5); }
  .segs { display: inline-flex; gap: 2px; }
  .segs .s { display: block; width: 5px; height: 10px; border-radius: 1px; background: var(--text-dim); }
  .segs .on { background: var(--role-playing); }
  .marks { display: flex; align-items: center; justify-content: flex-end; gap: var(--space-3); justify-self: stretch; white-space: nowrap; }
  .picked { font-weight: 700; color: var(--role-branch); }
  .ico { width: 44px; height: 44px; border-radius: 6px; display: inline-flex; align-items: center; justify-content: center; flex: none; }
  .ico:hover { background: var(--surface-raised); }
  .heart { color: var(--role-playing); }
  .heart.liked :global(svg path) { fill: currentColor; }
  .play { flex: none; width: 36px; height: 36px; border-radius: 50%; background: var(--role-playing); color: var(--text-on-accent);
    display: inline-flex; align-items: center; justify-content: center; padding-left: 2px; box-sizing: border-box; }
  .play:hover { opacity: .6; }
  .play :global(svg path) { fill: currentColor; }
  .empty { gap: var(--space-9); }
  .lead { margin: 0; max-width: 62ch; font-size: var(--text-lg); line-height: 1.5; color: var(--text-bright); }
  .sub { display: flex; flex-wrap: wrap; align-items: baseline; justify-content: space-between; gap: 0 var(--space-6); }
  .group-artist { display: flex; flex-direction: column; gap: var(--space-6); }
  .group-artist .sub { justify-content: flex-start; }
  .strip { display: grid; grid-template-columns: repeat(auto-fill, 160px); gap: var(--space-8); }
  .tile { display: flex; flex-direction: column; gap: var(--space-2); min-width: 0; }
  .under { margin-top: var(--space-3); display: flex; align-items: flex-start; justify-content: space-between; gap: var(--space-3); }
  .under .ico { margin: -8px -8px 0 0; }
</style>

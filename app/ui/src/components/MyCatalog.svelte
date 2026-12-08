<script lang="ts" module>
  // what was asked of the list outlives a visit to a card and back
  const kept = { query: "", state: "added" as Standing, only: [] as Only[], sort: "a–z" as Sort };
  type Standing = "added" | "to discover" | "excluded";
  type Only = "liked" | "never played" | "changed by me";
  type Sort = "a–z" | "familiarity" | "last played";
</script>

<script lang="ts">
  // My catalog, as a list (mockup "My catalog A · list", Joel,
  // 2026-12-04): every card, who it is, how well you know them, what ties
  // them to the rest — your connections ringed apart from the card's
  // links — when they last played, and what you changed. The catalog's
  // gestures (diff, propose, update) come with their own screens.
  import { onMount } from "svelte";
  import { ask, send } from "../lib/frontier";
  import { go } from "../lib/route.svelte";
  import { label } from "../lib/wording";
  import type { CatalogRow } from "../lib/bindings/CatalogRow";
  import Cover from "./Cover.svelte";
  import Icon from "./Icon.svelte";

  let rows = $state<CatalogRow[] | null>(null);
  let query = $state(kept.query);
  let standing = $state<Standing>(kept.state);
  let only = $state<Only[]>(kept.only);
  let sort = $state<Sort>(kept.sort);
  $effect(() => { kept.query = query; kept.state = standing; kept.only = only; kept.sort = sort; });

  const load = () => ask("Catalog").then((r) => { if (typeof r === "object" && "Catalog" in r) rows = r.Catalog; });
  onMount(load);
  // the row's gestures: the artist changes state, the list reads again
  async function gesture(a: CatalogRow, g: "Add" | "Exclude" | "Include") {
    await send({ Artist: { aim: { Card: { slug: a.slug, name: a.name } }, gesture: g } });
    load();
  }
  // "new": brought by the last update of the catalog, still undecided
  const isNew = (a: CatalogRow) => a.arrived !== null && standingOf(a) === "to discover";
  const news = $derived((rows ?? []).filter(isNew));

  // "rosalia" finds ROSALÍA, as the core's search does
  const fold = (t: string) => t.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
  // an artist's state (0053) picks the list, one at a time; the narrower
  // filters add up inside it — "liked" only means something once added
  const standingOf = (a: CatalogRow): Standing => (a.excluded ? "excluded" : a.added ? "added" : "to discover");
  const narrow: Record<Only, (a: CatalogRow) => boolean> = {
    "liked": (a) => a.liked,
    "never played": (a) => a.days === null,
    "changed by me": (a) => a.changed !== null,
  };
  const usable = (o: Only) => o !== "liked" || standing === "added";
  const toggle = (o: Only) => { if (usable(o)) only = only.includes(o) ? only.filter((x) => x !== o) : [...only, o]; };
  const counts = $derived.by(() => {
    const n: Record<Standing, number> = { "added": 0, "to discover": 0, "excluded": 0 };
    for (const a of rows ?? []) n[standingOf(a)]++;
    return n;
  });
  const standings: { s: Standing; tip: string }[] = [
    { s: "added", tip: "in your forkstify: your library, what you liked, the cards you made, what you added" },
    { s: "to discover", tip: "the catalog's cards you have not decided on yet — they come up in your branches now and then" },
    { s: "excluded", tip: "out of your forkstify: never played nor proposed, off the map and the search" },
  ];
  const never = Number.MAX_SAFE_INTEGER;
  const order: Record<Sort, (x: CatalogRow, y: CatalogRow) => number> = {
    "a–z": () => 0,
    "familiarity": (x, y) => y.familiarity - x.familiarity,
    "last played": (x, y) => (x.days ?? never) - (y.days ?? never),
  };
  const shown = $derived.by(() => {
    if (!rows) return [];
    const q = fold(query.trim());
    const found = rows.filter((a) => standingOf(a) === standing && only.every((o) => !usable(o) || narrow[o](a)) && (!q || fold(a.name).includes(q) || a.tags.some((t) => fold(t).includes(q))));
    // the core sends them by name: a stable sort keeps that order on ties
    found.sort(order[sort]);
    // the newcomers first, in the list of the undecided
    return standing === "to discover" ? found.sort((x, y) => Number(isNew(y)) - Number(isNew(x))) : found;
  });

  function ago(days: number | null): string {
    if (days === null) return "never played";
    if (days < 1) return "today";
    if (days < 7) return `${days}d`;
    if (days < 60) return `${Math.round(days / 7)}w`;
    if (days < 365) return `${Math.round(days / 30)}mo`;
    return `${Math.round(days / 365)}y`;
  }
  const tieWord = (a: CatalogRow) =>
    `${a.tied} link${a.tied === 1 ? "" : "s"} and connections: ${a.ties.map((t) => t.name).join(", ")}${a.tied > a.ties.length ? ` and ${a.tied - a.ties.length} more` : ""}`;
  // "add an artist": the home's search makes the card of whoever it finds
  function add() {
    go({ name: "home" });
    setTimeout(() => document.getElementById("q")?.focus(), 50);
  }
</script>

<main>
  <section class="top" aria-label="my catalog">
    <div class="title">
      <h1 class="mono">my catalog</h1>
      <span class="meta grow">{rows ? (standing === "added" ? `${shown.length} artists in your forkstify` : standing === "to discover" ? `${shown.length} cards you have not decided on` : `${shown.length} artists out of your forkstify`) : "reading the cards…"}</span>
      <button class="btn" onclick={add}><Icon name="plus" size={16} /> add an artist</button>
    </div>
    <div class="tools">
      <label for="cq" class="hidden">search my catalog</label>
      <input id="cq" class="in" type="search" placeholder="an artist or a tag" bind:value={query} />
      <div class="seg" role="group" aria-label="which artists">
        {#each standings as { s, tip }}
          <button class:on={standing === s} class={s === "added" ? "st-added" : s === "to discover" ? "st-disc" : "st-excl"} aria-pressed={standing === s} title={tip}
            onclick={() => (standing = s)}><span class="dot" aria-hidden="true"></span>{s} <span class="n mono">{rows ? counts[s] : ""}</span></button>
        {/each}
      </div>
      {#if standing === "to discover" && news.length}
        <p class="news meta"><b>{news.length} new</b> since the update of the catalog on {news[0].arrived} — add the ones you want in your forkstify,
          exclude the others; until then they come up in your branches now and then.</p>
      {/if}
      <div class="group" role="group" aria-label="only"><span class="small meta">only:</span>
        {#each ["liked", "never played", "changed by me"] as const as o}
          <button class="btn s" class:on={usable(o) && only.includes(o)} class:off={!usable(o)} aria-pressed={usable(o) && only.includes(o)} aria-disabled={!usable(o)}
            title={usable(o) ? "" : "only an artist you added can be liked"} onclick={() => toggle(o)}>{o}</button>
        {/each}
      </div>
      <div class="group" role="group" aria-label="sort">
        <span class="small meta">sorted:</span>
        {#each ["a–z", "familiarity", "last played"] as const as o}
          <button class="btn s" class:on={sort === o} aria-pressed={sort === o} onclick={() => (sort = o)}>{o}</button>
        {/each}
      </div>
    </div>
  </section>

  <section class="list" aria-label="artists">
    <div class="row head small meta" aria-hidden="true"><span></span><span>artist</span><span>familiarity</span><span>links · connections</span><span>last played</span><span></span></div>
    {#each shown as a (a.slug)}
      <div class="row" class:disc={standingOf(a) === "to discover"} class:excl={a.excluded}>
        <button class="pic" tabindex="-1" aria-hidden="true" onclick={() => go({ name: "artist", slug: a.slug })}><Cover url={a.cover} size={40} /></button>
        <div class="who">
          <button class="mono name" onclick={() => go({ name: "artist", slug: a.slug })}>{a.name}{#if isNew(a)}<span class="new">new</span>{/if}</button>
          <span class="small meta">{a.tags.slice(0, 3).join(" · ")}</span>
        </div>
        <span class="fam" role="img" aria-label="familiarity {a.familiarity} of 5" title="familiarity {a.familiarity} of 5">
          {#each [1, 2, 3, 4, 5] as i}<span class="s" class:on={i <= a.familiarity}></span>{/each}
        </span>
        <span class="ties" role="img" aria-label={a.tied ? tieWord(a) : "no link yet"}>
          {#each a.ties as t}
            <button class="tie" class:mine={t.mine} title="{t.name} · {t.mine ? 'my connection' : `link, ${label(t.kind)}`}"
              onclick={() => go({ name: "artist", slug: t.slug })}>
              {#if t.cover}<img src={t.cover} alt="" loading="lazy" />{:else}<span class="mono">{t.name.slice(0, 1)}</span>{/if}
            </button>
          {/each}
          {#if a.tied > a.ties.length}<span class="mono small meta more">+{a.tied - a.ties.length}</span>{/if}
          {#if !a.tied}<span class="small dim">—</span>{/if}
        </span>
        <span class="mono small meta">{ago(a.days)}</span>
        <span class="marks">
          {#if standingOf(a) === "to discover"}
            <button class="btn s add" aria-label="add {a.name} to my forkstify" onclick={() => gesture(a, "Add")}>add</button>
            <button class="btn s quiet" aria-label="exclude {a.name}" onclick={() => gesture(a, "Exclude")}>exclude</button>
          {:else if a.excluded}
            <button class="btn s" aria-label="include {a.name} again" onclick={() => gesture(a, "Include")}>include again</button>
          {/if}
          {#if a.changed}<span class="small edit">{a.changed} by you</span>{/if}
          {#if a.liked}<span class="heart" role="img" aria-label="liked"><Icon name="heart" size={16} /></span>{/if}
        </span>
      </div>
    {:else}
      {#if rows}<p class="meta pad">no artist here{query.trim() ? ` for “${query.trim()}”` : ""}</p>{/if}
    {/each}
  </section>
</main>

<style>
  main { flex-grow: 1; display: flex; flex-direction: column; }
  .top { display: flex; flex-direction: column; gap: var(--space-8); padding: var(--space-9); }
  .title { display: flex; flex-wrap: wrap; align-items: baseline; gap: var(--space-5) var(--space-8); }
  h1 { margin: 0; font-size: var(--text-2xl); line-height: var(--leading-tight); color: var(--text-bright); }
  .grow { flex-grow: 1; }
  .meta { color: var(--text-meta); }
  .dim { color: var(--text-dim); }
  .pad { padding: var(--space-6) 0; }
  .tools { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-6) var(--space-9); }
  .hidden { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  .in { flex: 1 1 260px; max-width: 380px; min-width: 0; height: 44px; box-sizing: border-box; padding: 0 var(--space-6);
    background: var(--surface-panel); color: var(--text-bright); border: 1px solid var(--text-dim); border-radius: 6px; font: inherit; }
  .group { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-3); }
  .btn.s { min-height: 32px; padding: 0 var(--space-5); font-size: var(--text-term); }
  .btn.on { border-color: var(--role-branch); background: var(--surface-raised); font-weight: 700; }
  .btn.off { opacity: .4; cursor: not-allowed; }
  .seg { display: inline-flex; border: 1px solid var(--text-dim); border-radius: 6px; overflow: hidden; }
  .seg button { min-height: 44px; padding: 0 var(--space-7); display: inline-flex; align-items: center; gap: var(--space-4);
    border-left: 1px solid var(--text-dim); color: var(--text-meta); }
  .seg button:first-child { border-left: 0; }
  .seg button:hover { background: var(--surface-raised); }
  .seg button.on { background: var(--surface-raised); color: var(--text-bright); font-weight: 700; box-shadow: inset 0 -3px 0 var(--seg); }
  .seg .dot { display: block; width: 10px; height: 10px; border-radius: 50%; background: var(--seg); }
  .seg .st-disc .dot { background: none; border: 2px dashed var(--seg); box-sizing: border-box; }
  .seg .n { font-size: var(--text-term); font-weight: 400; color: var(--text-meta); }
  .st-added { --seg: var(--role-catalog); }
  .news { flex-basis: 100%; margin: 0; }
  .news b { color: var(--role-vector); }
  .new { display: inline-block; margin-left: var(--space-3); padding: 0 6px; border: 1px solid var(--role-vector); border-radius: 4px;
    font-size: var(--text-term); font-weight: 400; line-height: 18px; color: var(--role-vector); }
  .row.disc .pic { outline: 2px dashed var(--role-vector); outline-offset: 2px; border-radius: 6px; }
  .row.excl .pic { filter: grayscale(1); opacity: .5; }
  .row.excl .name { color: var(--text-meta); }
  .btn.add { border-color: var(--role-vector); color: var(--role-vector); }
  .btn.quiet { color: var(--text-meta); }
  .st-disc { --seg: var(--role-vector); }
  .st-excl { --seg: var(--text-dim); }
  .list { flex-grow: 1; box-sizing: border-box; padding: var(--space-9); border-top: var(--border-panel); background: var(--surface-panel);
    display: flex; flex-direction: column; }
  .row { display: grid; grid-template-columns: 40px minmax(0, 1fr) 96px 150px 110px 220px; align-items: center; justify-items: start;
    gap: 0 var(--space-9); padding: 10px 0; border-bottom: 1px solid var(--rule-color); }
  .row > * { min-width: 0; }
  .row.head { padding-top: 0; }
  .pic:hover, .name:hover, .tie:hover { opacity: .5; }
  .who { display: flex; flex-direction: column; }
  .who > * { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; max-width: 100%; text-align: left; }
  .name { font-weight: 700; color: var(--text-bright); }
  .fam { display: inline-flex; gap: 2px; }
  .fam .s { display: block; width: 5px; height: 10px; border-radius: 1px; background: var(--text-dim); }
  .fam .on { background: var(--role-catalog); }
  .ties { display: flex; align-items: center; padding-left: 2px; }
  .tie { flex: none; display: flex; align-items: center; justify-content: center; width: 28px; height: 28px; margin-left: -7px;
    box-sizing: border-box; border-radius: 50%; border: 2px solid var(--role-catalog); box-shadow: 0 0 0 2px var(--surface-panel);
    overflow: hidden; background: var(--surface-raised); color: var(--text-bright); font-size: var(--text-term); padding: 0; }
  .tie:first-child { margin-left: 0; }
  .tie.mine { border-color: var(--role-edit); }
  .tie img { display: block; width: 100%; height: 100%; object-fit: cover; }
  .more { margin-left: var(--space-3); }
  .marks { display: flex; align-items: center; justify-content: flex-end; gap: var(--space-3); justify-self: stretch; white-space: nowrap; }
  .edit { font-weight: 700; color: var(--role-edit); }
  .heart { display: flex; color: var(--role-playing); }
  .heart :global(svg path) { fill: currentColor; }
</style>

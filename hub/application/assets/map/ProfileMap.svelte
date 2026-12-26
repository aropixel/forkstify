<script lang="ts">
  // A profile's map on the hub (0079, 2): the app's drawing — a dotted
  // ground, the artists as discs sized by familiarity, the links as
  // lines, blue the shared catalog's, yellow the owner's, thicker the
  // closer — and its layout (layout.ts, copied from the app). Read only:
  // drag to move, ctrl + wheel, a pinch or the buttons to zoom, click an
  // artist.
  import { onMount } from "svelte";
  import { layout, type Point } from "./layout";

  type Artist = { slug: string; name: string; tags: string[]; of5?: number };
  type Link = { a: string; b: string; strength: number; mine?: boolean; why?: string[] };
  type Data = { artists: Artist[]; links: Link[]; familiar: boolean; mine: boolean; name: string };
  type Words = Record<string, string> & { familiar: string[] };

  let { data, words }: { data: Data; words: Words } = $props();

  const bySlug = $derived(new Map(data.artists.map((a) => [a.slug, a])));
  // placed once: the page's data does not change
  const pos: Map<string, Point> = $derived(layout(data.artists.map((a) => a.slug), data.links.map((l) => [l.a, l.b]), new Map()));

  let box: HTMLDivElement | undefined = $state();
  let width = $state(0), height = $state(0);
  let view = $state({ k: 1, x: 0, y: 0 });
  let sel: string | null = $state(null);
  let onlyMine = $state(false);
  let find = $state("");
  let missed = $state(false);

  const links = $derived(onlyMine ? data.links.filter((l) => l.mine) : data.links);
  const near = $derived(new Set(sel ? links.filter((l) => l.a === sel || l.b === sel).flatMap((l) => [l.a, l.b]) : []));
  const ties = $derived(sel ? links.filter((l) => l.a === sel || l.b === sel)
    .map((l) => ({ slug: l.a === sel ? l.b : l.a, link: l }))
    .sort((x, y) => Number(!!y.link.mine) - Number(!!x.link.mine) || y.link.strength - x.link.strength) : []);

  /** Five sizes, as the app draws them; one size when familiarity is not shown. */
  const SIZES = [28, 28, 38, 48, 64, 88];
  const LEAST = 24;
  function look(a: Artist): { w: number; dot: boolean } {
    const fam = a.of5 ?? 2;
    const w = data.familiar ? SIZES[Math.max(0, Math.min(5, fam))] : 38;
    if (w * view.k >= LEAST) return { w, dot: false };
    if (a.slug === sel || near.has(a.slug) || fam >= 4) return { w: LEAST / view.k, dot: false };
    return { w: Math.min(w, Math.max(w * 0.35, 7 / view.k)), dot: true };
  }
  /** Far away, only the most familiar are named — then the one picked and its ties. */
  const FEW = 10;
  const famous = $derived(new Set([...data.artists].sort((x, y) => (y.of5 ?? 0) - (x.of5 ?? 0) || x.name.localeCompare(y.name)).slice(0, FEW).map((a) => a.slug)));
  /** Of those, the ones whose name does not cover another's, the most familiar first. */
  const clear = $derived.by(() => {
    const kept: { x0: number; x1: number; y0: number; y1: number }[] = [];
    const out = new Set<string>();
    const order = [...data.artists].sort((x, y) => (y.of5 ?? 0) - (x.of5 ?? 0) || x.name.localeCompare(y.name));
    for (const a of order) {
      if (view.k < 0.9 && !famous.has(a.slug)) continue;
      const p = pos.get(a.slug);
      if (!p) continue;
      const disc = look(a);
      if (disc.dot) continue;
      const x = p.x * view.k, y = p.y * view.k + (disc.w * view.k) / 2 + 16, w = a.name.length * 7.5 + 10;
      const box = { x0: x - w / 2, x1: x + w / 2, y0: y - 10, y1: y + 10 };
      if (kept.some((b) => box.x0 < b.x1 && box.x1 > b.x0 && box.y0 < b.y1 && box.y1 > b.y0)) continue;
      kept.push(box);
      out.add(a.slug);
    }
    return out;
  });
  const named = (a: Artist, dot: boolean) => !dot && (sel !== null ? a.slug === sel || near.has(a.slug) : clear.has(a.slug));
  const initials = (name: string) => name.split(/[\s-]+/).filter(Boolean).map((w) => w[0]).join("").slice(0, 2).toUpperCase();
  const fold = (t: string) => t.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();

  function fit() { fitTo([...pos.keys()], 2); }
  /** Frame these artists; `most`: how close it may come. */
  function fitTo(slugs: string[], most: number) {
    const ps = slugs.map((s) => pos.get(s)).filter((p): p is Point => !!p);
    if (!ps.length || !width || !height) return;
    const xs = ps.map((p) => p.x), ys = ps.map((p) => p.y);
    const [x0, x1, y0, y1] = [Math.min(...xs) - 80, Math.max(...xs) + 80, Math.min(...ys) - 80, Math.max(...ys) + 80];
    const k = Math.min(most, width / (x1 - x0), height / (y1 - y0));
    view = { k, x: (width - (x1 + x0) * k) / 2, y: (height - (y1 + y0) * k) / 2 };
  }
  /** The one picked and its ties, framed once the panel has taken its place. */
  function frame(slug: string) {
    requestAnimationFrame(() => fitTo([slug, ...links.filter((l) => l.a === slug || l.b === slug).map((l) => (l.a === slug ? l.b : l.a))], 1.6));
  }
  function zoomAt(sx: number, sy: number, f: number) {
    const k = Math.max(0.05, Math.min(4, view.k * f));
    view = { k, x: sx - ((sx - view.x) / view.k) * k, y: sy - ((sy - view.y) / view.k) * k };
  }
  function pick(slug: string | null) {
    sel = sel === slug ? null : slug;
    if (sel) frame(sel);
  }
  function findIt(e: SubmitEvent) {
    e.preventDefault();
    const q = fold(find.trim());
    if (!q) return;
    const hit = data.artists.find((a) => fold(a.name) === q) ?? data.artists.find((a) => fold(a.name).includes(q));
    missed = !hit;
    if (hit) { sel = hit.slug; frame(hit.slug); }
  }

  // the ground moves with the pointer; a short press on an artist picks it;
  // two fingers pinch to zoom (Joel, 2026-12-26: no way to zoom on a phone)
  let press: { x: number; y: number; vx: number; vy: number; moved: boolean } | null = null;
  const fingers = new Map<number, { x: number; y: number }>();
  let pinch: { d: number } | null = null;
  const spread = () => { const [a, b] = [...fingers.values()]; return Math.hypot(a.x - b.x, a.y - b.y); };
  function down(e: PointerEvent) {
    // the zoom buttons take their own clicks: a capture would swallow them
    if (e.button !== 0 || (e.target as HTMLElement).closest(".pm-zoom")) return;
    fingers.set(e.pointerId, { x: e.clientX, y: e.clientY });
    box?.setPointerCapture(e.pointerId);
    if (fingers.size === 2) {
      pinch = { d: spread() };
      press = null;
      return;
    }
    press = { x: e.clientX, y: e.clientY, vx: view.x, vy: view.y, moved: false };
  }
  function move(e: PointerEvent) {
    if (fingers.has(e.pointerId)) fingers.set(e.pointerId, { x: e.clientX, y: e.clientY });
    if (pinch && fingers.size === 2) {
      const d = spread();
      const [a, b] = [...fingers.values()];
      const r = box!.getBoundingClientRect();
      if (pinch.d > 0) zoomAt((a.x + b.x) / 2 - r.left, (a.y + b.y) / 2 - r.top, d / pinch.d);
      pinch.d = d;
      return;
    }
    if (!press) return;
    const dx = e.clientX - press.x, dy = e.clientY - press.y;
    if (Math.abs(dx) + Math.abs(dy) > 4) press.moved = true;
    if (press.moved) view = { ...view, x: press.vx + dx, y: press.vy + dy };
  }
  function up(e: PointerEvent) {
    fingers.delete(e.pointerId);
    if (pinch) {
      if (fingers.size < 2) pinch = null;
      return;
    }
    if (press && !press.moved) {
      const slug = (document.elementFromPoint(e.clientX, e.clientY) as HTMLElement | null)?.closest<HTMLElement>("[data-slug]")?.dataset.slug ?? null;
      pick(slug);
    }
    press = null;
  }
  function cancel(e: PointerEvent) {
    fingers.delete(e.pointerId);
    pinch = null;
    press = null;
  }
  // the wheel alone scrolls the page: a moment's word says how to zoom
  let told = $state(false);
  let telling: ReturnType<typeof setTimeout> | undefined;
  function wheel(e: WheelEvent) {
    if (!e.ctrlKey && !e.metaKey) {
      told = true;
      clearTimeout(telling);
      telling = setTimeout(() => (told = false), 1500);
      return;
    }
    e.preventDefault();
    told = false;
    const r = box!.getBoundingClientRect();
    zoomAt(e.clientX - r.left, e.clientY - r.top, Math.exp(-e.deltaY * 0.0015));
  }

  onMount(() => requestAnimationFrame(fit));
  const WIDTHS = [1, 1.75, 2.5, 3.5, 5];
</script>

<div class="pm">
  <div class="pm-bar">
    <form class="pm-find" onsubmit={findIt} role="search">
      <input type="search" bind:value={find} placeholder={words.find} aria-label={words.find} oninput={() => (missed = false)} />
    </form>
    {#if data.mine}
      <span class="sg-seg" role="group">
        <button type="button" class:on={!onlyMine} aria-pressed={!onlyMine} onclick={() => (onlyMine = false)}>{words.all}</button>
        <button type="button" class:on={onlyMine} aria-pressed={onlyMine} onclick={() => (onlyMine = true)}>{words.only}</button>
      </span>
    {/if}
    {#if missed}<span class="pm-missed" role="status">{words.nothing}</span>{/if}
  </div>

  <div class="pm-body" class:open={sel !== null}>
    <div class="pm-map" class:deep={sel !== null} bind:this={box} bind:clientWidth={width} bind:clientHeight={height}
      onpointerdown={down} onpointermove={move} onpointerup={up} onpointercancel={cancel} onwheel={wheel} role="application" aria-label={words.hint}>
      <div class="pm-world" style="transform: translate({view.x}px, {view.y}px) scale({view.k})">
        <svg class="pm-edges" viewBox="-20000 -20000 40000 40000" aria-hidden="true">
          {#each links as l}
            {@const a = pos.get(l.a)}{@const b = pos.get(l.b)}
            {#if a && b}
              <line class:mine={l.mine} class:on={sel !== null && (l.a === sel || l.b === sel)} class:dim={sel !== null && l.a !== sel && l.b !== sel}
                style="stroke-width:{WIDTHS[Math.max(1, Math.min(5, l.strength)) - 1]}" x1={a.x} y1={a.y} x2={b.x} y2={b.y} />
            {/if}
          {/each}
        </svg>
        {#each data.artists as a (a.slug)}
          {@const p = pos.get(a.slug)}
          {#if p}
            {@const l = look(a)}
            <button type="button" class="pm-node" class:named={named(a, l.dot)} class:dot={l.dot} class:sel={a.slug === sel} class:dim={sel !== null && !near.has(a.slug) && a.slug !== sel}
              data-slug={a.slug} style="left:{p.x}px; top:{p.y}px; width:{l.w}px; height:{l.w}px" aria-pressed={a.slug === sel} aria-label={a.name}
              onkeydown={(e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); pick(a.slug); } }}>
              {#if l.dot}<span class="pip"></span>{:else}<span class="initial" style="font-size:{Math.max(10, Math.round(l.w * 0.3))}px">{initials(a.name)}</span>{/if}
              {#if named(a, l.dot)}<span class="label" style="font-size:{12 / view.k}px; margin-top:{7 / view.k}px">{a.name}</span>{/if}
            </button>
          {/if}
        {/each}
      </div>
      {#if told}<p class="pm-told" role="status">{words.wheel}</p>{/if}
      <div class="pm-zoom">
        <button type="button" class="sg-btn sg-btn-s" aria-label={words.closer} onclick={() => zoomAt(width / 2, height / 2, 1.4)}>+</button>
        <button type="button" class="sg-btn sg-btn-s" aria-label={words.farther} onclick={() => zoomAt(width / 2, height / 2, 1 / 1.4)}>−</button>
        <button type="button" class="sg-btn sg-btn-s" onclick={fit}>{words.whole}</button>
      </div>
    </div>

    {#if sel && bySlug.get(sel)}
      {@const a = bySlug.get(sel)!}
      <aside class="pm-panel card" aria-live="polite">
        <button type="button" class="pm-close" aria-label={words.close} onclick={() => (sel = null)}>×</button>
        <h3>{a.name}</h3>
        {#if a.tags.length}<p class="dim small">{a.tags.join(" · ")}</p>{/if}
        {#if data.familiar && a.of5 !== undefined}<p class="small pm-fam">{words.familiar[a.of5]}</p>{/if}
        {#if ties.length}
          <p class="kick">{words.tiedTo}</p>
          <ul>
            {#each ties as t}
              <li><button type="button" class:mine={t.link.mine} onclick={() => { sel = t.slug; frame(t.slug); }}>{bySlug.get(t.slug)?.name}</button>
                {#if t.link.why?.length}<span class="dim small">{t.link.why.join(" · ")}</span>{/if}</li>
            {/each}
          </ul>
        {/if}
      </aside>
    {/if}
  </div>

  <p class="pm-legend dim small">
    <span><svg viewBox="0 0 26 10" aria-hidden="true"><path d="M2 5H24" class="shared" /></svg>{words.shared}</span>
    {#if data.mine}<span><svg viewBox="0 0 26 10" aria-hidden="true"><path d="M2 5H24" class="mine" /></svg>{words.tied}</span>{/if}
    <span>{words.hint}</span>
  </p>
</div>

<style>
  .pm-bar { display: flex; flex-wrap: wrap; align-items: center; gap: 12px; margin-bottom: 12px; }
  .pm-find input { width: 22rem; max-width: 100%; height: 40px; padding: 0 16px; border-radius: var(--radius-pill); border: 1px solid var(--line-strong);
    background: var(--veil-1); color: var(--ink); font: inherit; }
  .pm-find input:focus { outline: none; border-color: var(--role-branch); box-shadow: 0 0 0 4px var(--role-branch-tint); }
  .pm-missed { color: var(--ink-quiet); font-size: var(--size-meta); }
  .pm-body { display: grid; grid-template-columns: minmax(0, 1fr); gap: 20px; align-items: start; }
  .pm-body.open { grid-template-columns: minmax(0, 1fr) 300px; }
  /* the map: a dotted ground in a rounded frame (Signal), as in the app */
  .pm-map { position: relative; min-width: 0; height: 560px; overflow: hidden; border-radius: var(--radius-l); border: 1px solid var(--line);
    cursor: grab; touch-action: none; user-select: none;
    background: radial-gradient(circle, rgba(255, 255, 255, .07) 1px, transparent 1.5px) 0 0 / 28px 28px,
      radial-gradient(600px 320px at 50% 50%, rgba(61, 242, 176, .07), transparent 70%), rgba(8, 10, 18, .6); }
  .pm-world { position: absolute; left: 0; top: 0; transform-origin: 0 0; }
  .pm-edges { position: absolute; left: -20000px; top: -20000px; width: 40000px; height: 40000px; overflow: visible; pointer-events: none; }
  .pm-edges line { stroke: var(--role-catalog); stroke-linecap: round; opacity: .6; vector-effect: non-scaling-stroke; transition: opacity var(--dur) ease; }
  .pm-edges line.mine { stroke: var(--role-yours); }
  .pm-edges line.on { opacity: 1; filter: drop-shadow(0 0 6px currentColor); }
  .pm-edges line.dim { opacity: .08; }
  .pm-node { position: absolute; z-index: 1; transform: translate(-50%, -50%); padding: 0; border: 0; border-radius: 50%; background: none;
    color: var(--ink); cursor: pointer; transition: opacity var(--dur) ease; }
  .initial { display: flex; align-items: center; justify-content: center; width: 100%; height: 100%; border-radius: 50%;
    border: 2.5px solid var(--role-catalog); box-shadow: 0 0 0 4px var(--bg); background: linear-gradient(135deg, #232846, #3B2F74);
    pointer-events: none; font-family: var(--font-display); font-weight: 700; color: var(--ink-quiet); transition: transform var(--dur) ease, box-shadow var(--dur) ease; }
  .pm-node:hover .initial { transform: scale(1.1); box-shadow: 0 0 0 4px var(--bg), 0 0 0 9px var(--veil-3); }
  .pm-node.sel .initial { box-shadow: 0 0 0 4px var(--bg), 0 0 0 6.5px var(--ink), 0 8px 26px rgba(238, 241, 255, .25); }
  .pm-node:focus-visible { outline: none; }
  .pm-node:focus-visible .initial { box-shadow: 0 0 0 4px var(--bg), 0 0 0 6px var(--role-branch), 0 0 0 10px var(--role-branch-tint); }
  .pm-node.dim { opacity: .14; }
  .pm-node.dot .pip { display: block; width: 100%; height: 100%; border-radius: 50%; background: var(--ink-faint); pointer-events: none; }
  .label { position: absolute; top: 100%; left: 50%; transform: translateX(-50%); white-space: nowrap; font-family: var(--font-display);
    font-weight: 600; line-height: 1.3; color: var(--ink); text-shadow: 0 1px 6px var(--bg), 0 0 2px var(--bg), 0 0 2px var(--bg); pointer-events: none; }
  .pm-node.sel .label { font-weight: 700; }
  /* a name over the discs around it */
  .pm-node.named, .pm-node.sel { z-index: 2; }
  .pm-told { position: absolute; left: 50%; top: 50%; transform: translate(-50%, -50%); margin: 0; padding: 10px 18px; border-radius: var(--radius-pill);
    background: rgba(8, 10, 18, .8); backdrop-filter: blur(6px); color: var(--ink); pointer-events: none; }
  .pm-zoom { position: absolute; right: 14px; bottom: 14px; display: flex; gap: 6px; }
  .pm-zoom button { background: rgba(8, 10, 18, .7); backdrop-filter: blur(6px); }
  .pm-panel { position: relative; padding: 22px; }
  .pm-panel h3 { margin: 0 24px 6px 0; font-family: var(--font-display); font-size: var(--size-name); }
  .pm-panel ul { margin: 0; padding: 0; list-style: none; }
  .pm-panel li { padding: 6px 0; border-top: 1px solid var(--line); }
  .pm-panel li button { padding: 0; border: 0; background: none; color: var(--ink); font: inherit; font-weight: 600; cursor: pointer;
    border-bottom: 2px solid var(--role-catalog); }
  .pm-panel li button.mine { border-bottom-color: var(--role-yours); }
  .pm-panel li .dim { display: block; }
  .pm-fam { color: var(--role-playing); }
  .pm-close { position: absolute; top: 12px; right: 14px; border: 0; background: none; color: var(--ink-quiet); font-size: 22px; cursor: pointer; }
  .pm-legend { display: flex; flex-wrap: wrap; gap: 8px 22px; margin: 12px 0 0; align-items: center; }
  .pm-legend span { display: inline-flex; align-items: center; gap: 8px; }
  .pm-legend svg { width: 26px; height: 10px; }
  .pm-legend path { stroke-width: 2.5; stroke-linecap: round; }
  .pm-legend path.shared { stroke: var(--role-catalog); }
  .pm-legend path.mine { stroke: var(--role-yours); }
  @media (max-width: 900px) { .pm-body.open { grid-template-columns: minmax(0, 1fr); } .pm-map { height: 440px; } }
</style>

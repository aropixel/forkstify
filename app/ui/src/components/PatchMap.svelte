<script lang="ts">
  // A patch's links as a map (mockup "App-Patch-Inside"): its artists as
  // discs — green the new ones, blue the ones already mine —, its links
  // drawn by what they do to my catalog: added, a proximity changed,
  // removed, mine that stays. One picked lights its own links and dims
  // the rest; the list beside follows it.
  import { label } from "../lib/wording";
  import type { InsideArtist } from "../lib/bindings/InsideArtist";
  import type { InsideLink } from "../lib/bindings/InsideLink";
  import type { Standing } from "../lib/bindings/Standing";
  import { t } from "../lib/i18n/index.svelte";

  let { artists, links, picked, onpick }: {
    artists: InsideArtist[];
    links: InsideLink[];
    picked: string | null;
    onpick: (slug: string | null) => void;
  } = $props();

  const W = 800, H = 520, PAD_X = 105, PAD_Y = 50;

  /** Where each artist stands: a small force layout — the linked pulled
   * together, closer the stronger, everyone pushed apart, a pull to the
   * centre so the loose ones stay in frame. Deterministic: the same patch
   * draws the same map. */
  const layout = $derived.by(() => {
    const n = artists.length;
    const index = new Map(artists.map((a, i) => [a.slug, i]));
    // on a circle first, in the list's order
    const p = artists.map((_, i) => {
      const a = (2 * Math.PI * i) / Math.max(n, 1);
      return { x: Math.cos(a) * 200, y: Math.sin(a) * 140 };
    });
    const edges = links
      .map((l) => ({ a: index.get(l.from), b: index.get(l.to), s: l.strength ?? 3 }))
      .filter((e): e is { a: number; b: number; s: number } => e.a !== undefined && e.b !== undefined);
    for (let step = 0; step < 400; step++) {
      const heat = 1 - step / 400;
      const f = p.map(() => ({ x: 0, y: 0 }));
      for (let i = 0; i < n; i++) {
        for (let j = i + 1; j < n; j++) {
          let dx = p[i].x - p[j].x, dy = (p[i].y - p[j].y) * 1.4;
          const d2 = Math.max(dx * dx + dy * dy, 100);
          const push = 9000 / d2;
          const d = Math.sqrt(d2);
          dx /= d; dy /= d;
          f[i].x += dx * push; f[i].y += dy * push;
          f[j].x -= dx * push; f[j].y -= dy * push;
        }
      }
      for (const e of edges) {
        const dx = p[e.b].x - p[e.a].x, dy = p[e.b].y - p[e.a].y;
        const d = Math.max(Math.hypot(dx, dy), 1);
        const rest = 150 - e.s * 16;
        const pull = (d - rest) * 0.04;
        f[e.a].x += (dx / d) * pull; f[e.a].y += (dy / d) * pull;
        f[e.b].x -= (dx / d) * pull; f[e.b].y -= (dy / d) * pull;
      }
      for (let i = 0; i < n; i++) {
        f[i].x -= p[i].x * 0.012; f[i].y -= p[i].y * 0.02;
        const m = Math.hypot(f[i].x, f[i].y), cap = 20 * heat + 0.5;
        const k = m > cap ? cap / m : 1;
        p[i].x += f[i].x * k; p[i].y += f[i].y * k;
      }
    }
    // into the frame, keeping its proportions
    const xs = p.map((q) => q.x), ys = p.map((q) => q.y);
    const [x0, x1, y0, y1] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
    const sx = (W - 2 * PAD_X) / Math.max(x1 - x0, 1), sy = (H - 2 * PAD_Y - 20) / Math.max(y1 - y0, 1);
    const s = Math.min(sx, sy);
    const ox = (W - (x1 - x0) * s) / 2, oy = (H - 20 - (y1 - y0) * s) / 2;
    return new Map(artists.map((a, i) => [a.slug, { x: ox + (p[i].x - x0) * s, y: oy + (p[i].y - y0) * s }]));
  });

  const kindOf = (l: InsideLink) => (typeof l.change === "string" ? l.change : "Strength");
  const near = $derived(new Set(links.filter((l) => l.from === picked || l.to === picked).flatMap((l) => [l.from, l.to])));
  const touches = (l: InsideLink) => l.from === picked || l.to === picked;
  // the crowd decides the discs' size
  const size = $derived(artists.length > 24 ? 40 : artists.length > 14 ? 46 : 52);
  const initials = (name: string) => name.split(/\s+/).filter(Boolean).slice(0, 2).map((w) => w[0]).join("").toUpperCase();
  const standingWord: Record<Standing, string> = { Added: "already yours", ToDiscover: "to discover", Excluded: "excluded by you", NoCard: "no card here" };
  const edgeTitle = (l: InsideLink) => `${l.how ? label(l.how) : t("linked")} · ${l.from_name} → ${l.to_name}`;
  const present = $derived(new Set(links.map(kindOf)));
</script>

<div class="map" style="--disc: {size}px">
  <svg viewBox="0 0 {W} {H}" aria-hidden="true" preserveAspectRatio="none">
    {#each links as l (l.from + "→" + l.to)}
      {@const a = layout.get(l.from)}
      {@const b = layout.get(l.to)}
      {#if a && b}
        <line class="e {kindOf(l)}" class:on={picked && touches(l)} class:dim={picked && !touches(l)}
          style="stroke-width: {1 + (l.strength ?? 3) * 0.5}px" x1={a.x} y1={a.y} x2={b.x} y2={b.y}><title>{edgeTitle(l)}</title></line>
      {/if}
    {/each}
  </svg>
  {#each artists as a (a.slug)}
    {@const at = layout.get(a.slug)}
    {#if at}
      <button class="n {a.standing}" class:sel={picked === a.slug} class:dim={picked && picked !== a.slug && !near.has(a.slug)}
        style="left: {(at.x / W) * 100}%; top: {(at.y / H) * 100}%"
        aria-pressed={picked === a.slug} aria-label="{a.name}, {t(standingWord[a.standing])}"
        onclick={() => onpick(picked === a.slug ? null : a.slug)}>
        <span class="pic">{#if a.cover}<img src={a.cover} alt="" />{:else}<span class="mono ini">{initials(a.name)}</span>{/if}</span>
        <span class="l mono" aria-hidden="true">{a.name}</span>
      </button>
    {/if}
  {/each}
</div>
<div class="legend small meta" aria-hidden="true">
  {#if present.has("Added")}<span><i class="sw Added"></i>{t("link added")}</span>{/if}
  {#if present.has("Strength")}<span><i class="sw Strength"></i>{t("proximity changed")}</span>{/if}
  {#if present.has("Removed")}<span><i class="sw Removed"></i>{t("would be removed")}</span>{/if}
  {#if present.has("YoursStays")}<span><i class="sw YoursStays"></i>{t("yours stays")}</span>{/if}
  {#if present.has("Same")}<span><i class="sw Same"></i>{t("already in your catalog")}</span>{/if}
  <span><i class="dot ToDiscover"></i>{t("to discover")}</span>
  <span><i class="dot Added"></i>{t("already yours")}</span>
  {#if artists.some((a) => a.standing === "NoCard")}<span><i class="dot NoCard"></i>{t("no card here")}</span>{/if}
</div>

<style>
  .map { position: relative; width: 100%; aspect-ratio: 800 / 520; }
  svg { position: absolute; inset: 0; width: 100%; height: 100%; }
  .e { vector-effect: non-scaling-stroke; stroke: var(--role-catalog); opacity: .9; transition: opacity var(--dur-fast) linear; }
  .e.Added { stroke: var(--role-playing); }
  .e.Strength { stroke: var(--role-edit); }
  .e.Removed { stroke: var(--role-danger); stroke-dasharray: 5 5; }
  .e.YoursStays { stroke: var(--role-branch); stroke-dasharray: 2 4; }
  .e.Same { stroke: var(--text-dim); }
  .e.Aside { stroke: var(--text-dim); stroke-dasharray: 2 4; opacity: .5; }
  .e.on { stroke-width: 4px !important; opacity: 1; }
  .e.dim { opacity: .15; }
  .n { position: absolute; width: var(--disc); height: var(--disc); transform: translate(-50%, -50%); border-radius: 50%; }
  .pic { display: flex; align-items: center; justify-content: center; width: 100%; height: 100%; border-radius: 50%; overflow: hidden;
    border: 2px solid var(--role-catalog); box-shadow: 0 0 0 3px var(--surface-panel); background: var(--surface-raised); }
  .pic img { display: block; width: 100%; height: 100%; object-fit: cover; }
  .ini { font-size: 12px; font-weight: 700; color: var(--text-meta); }
  .ToDiscover .pic { border-color: var(--role-playing); }
  .Added .pic img { opacity: .6; }
  .Excluded .pic { border-color: var(--text-dim); opacity: .5; }
  .NoCard .pic { border-color: var(--role-danger); border-style: dashed; }
  .l { position: absolute; top: 100%; left: 50%; transform: translateX(-50%); margin-top: 4px; padding: 0 4px; border-radius: 3px;
    background: var(--surface-panel); white-space: nowrap; font-size: 12px; line-height: 1.3; }
  .n:hover .pic, .n.sel .pic { box-shadow: 0 0 0 3px var(--surface-panel), 0 0 0 6px var(--text-bright); }
  .n:hover, .n.sel { z-index: 2; }
  .n.sel .l { font-weight: 700; color: var(--text-bright); }
  .n.dim { opacity: .3; }
  .legend { display: flex; flex-wrap: wrap; gap: var(--space-3) var(--space-8); margin-top: var(--space-6); }
  .legend span { display: inline-flex; align-items: center; gap: var(--space-3); }
  .sw { display: inline-block; width: 22px; height: 0; border-top: 2px solid var(--role-catalog); }
  .sw.Added { border-color: var(--role-playing); }
  .sw.Strength { border-color: var(--role-edit); }
  .sw.Removed { border-top-style: dashed; border-color: var(--role-danger); }
  .sw.YoursStays { border-top-style: dotted; border-color: var(--role-branch); }
  .sw.Same { border-color: var(--text-dim); }
  .dot { display: inline-block; width: 12px; height: 12px; border-radius: 50%; border: 2px solid var(--role-catalog); }
  .dot.ToDiscover { border-color: var(--role-playing); }
  .dot.NoCard { border-color: var(--role-danger); border-style: dashed; }
</style>

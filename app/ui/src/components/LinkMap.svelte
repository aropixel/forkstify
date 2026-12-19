<script lang="ts">
  // An artist's links as a small map, the detail on demand (mockup
  // "Artist card · links as a small map", Joel, 2026-12-17): the artist
  // in the centre, everyone it is tied to around it — closer the stronger
  // the link —, drawn by where the link comes from: the shared catalog,
  // mine, the same listeners to confirm, or guessed and not linked yet.
  // One picked shows why it is there, and what can be done with it. The
  // artists have no portrait: a cover of theirs stands in (artist_cover).
  import { go } from "../lib/route.svelte";
  import { label } from "../lib/wording";
  import type { ArtistCard } from "../lib/bindings/ArtistCard";
  import type { LinkRow } from "../lib/bindings/LinkRow";
  import type { Guess } from "../lib/bindings/Guess";
  import type { Proposed } from "../lib/bindings/Proposed";
  import Gauge from "./Gauge.svelte";
  import { t } from "../lib/i18n/index.svelte";

  let { card, onedit, onremove, onreset, onkeepguess, onkeepproposed, ondismiss }: {
    card: ArtistCard;
    onedit: (l: LinkRow) => void;
    onremove: (l: LinkRow) => void;
    onreset: (l: LinkRow) => void;
    onkeepguess: (g: Guess) => void;
    onkeepproposed: (p: Proposed) => void;
    ondismiss: (slug: string) => void;
  } = $props();

  type Mark = "link" | "mine" | "maybe" | "sug";
  type Node = { slug: string; name: string; cover: string | null; mark: Mark; strength: number;
    link?: LinkRow; guess?: Guess; proposed?: Proposed; x: number; y: number; side: "l" | "r" | "b" };

  // the map's frame, as the mockup's: the centre a little above the middle,
  // so the labels under the lowest ones fit
  const W = 800, H = 520, CX = 400, CY = 245, RX = 370, RY = 225;
  // how far a strength stands from the centre, as a share of the ellipse
  const REACH = [0, 1, 0.88, 0.75, 0.6, 0.45];

  const markOf = (l: LinkRow): Mark => (l.mine ? "mine" : l.kind === "audience" ? "maybe" : "link");
  const strengthOf = (g: Guess) => Math.max(1, Math.min(5, Math.round(g.closeness * 5)));

  let nodes = $derived.by(() => {
    const all: Omit<Node, "x" | "y" | "side">[] = [
      ...card.links.map((l) => ({ slug: l.to, name: l.name, cover: l.cover, mark: markOf(l), strength: l.proximity, link: l })),
      ...card.proposed.map((p) => ({ slug: p.slug, name: p.name, cover: p.cover, mark: "sug" as Mark, strength: p.proximity, proposed: p })),
      ...card.guessed.map((g) => ({ slug: g.slug, name: g.name, cover: g.cover, mark: "sug" as Mark, strength: strengthOf(g), guess: g })),
    ];
    // strongest first, then dealt in turn from the two halves, so a near
    // one and a far one alternate around the ring and the labels breathe
    all.sort((a, b) => b.strength - a.strength || a.name.localeCompare(b.name));
    const half = Math.ceil(all.length / 2);
    const dealt = all.flatMap((_, i) => (i % 2 === 0 ? [all[i / 2]] : [all[half + (i - 1) / 2]])).filter(Boolean);
    const n = dealt.length;
    return dealt.map((node, i) => {
      // from the top, clockwise, a half-step off so none sits straight above
      const a = -Math.PI / 2 + (2 * Math.PI * (i + 0.5)) / n;
      const r = REACH[node.strength] ?? REACH[3];
      // on the flanks the name goes beside the disc, out of its
      // neighbours' way; elsewhere under it
      const side: Node["side"] = Math.cos(a) > 0.6 ? "r" : Math.cos(a) < -0.6 ? "l" : "b";
      return { ...node, x: CX + Math.cos(a) * RX * r, y: CY + Math.sin(a) * RY * r, side };
    });
  });

  let picked = $state<string | null>(null);
  let hover = $state<string | null>(null);
  // another card: nothing picked
  $effect(() => { card.slug; picked = null; });
  let sel = $derived(nodes.find((n) => n.slug === picked) ?? null);

  const count = (m: Mark) => nodes.filter((n) => n.mark === m).length;
  // smaller discs when the ring is crowded
  let size = $derived(nodes.length > 24 ? 40 : nodes.length > 16 ? 46 : 52);
  const centre = $derived(card.tops.find((t) => t.cover)?.cover ?? null);
  const initials = (name: string) => name.split(/\s+/).filter(Boolean).slice(0, 2).map((w) => w[0]).join("").toUpperCase();
  const gaugeOf = (m: Mark) => (m === "mine" ? "mine" : m === "maybe" ? "aud" : m === "sug" ? "vec" : "cat");

  function typeOf(n: Node) {
    if (n.link) return n.link.mine && n.link.kind === "mine" ? t("your link") : label(n.link.kind);
    if (n.proposed) return `claude · ${label(n.proposed.kind)}`;
    return t("guessed");
  }
  function noteOf(n: Node) {
    if (n.link) {
      if (n.link.note) return n.link.note;
      if (n.mark === "maybe") return t("people who play one often play the other: not confirmed by anyone yet");
      return n.link.why.length ? "" : t("no note yet");
    }
    if (n.proposed) return n.proposed.reason;
    const g = n.guess!;
    return t("close in the vectors ({n}%)", { n: Math.round(g.closeness * 100) }) + (g.shared.length ? ` · ${t("shares {tags}", { tags: g.shared.join(", ") })}` : "");
  }
  const pick = (slug: string) => (picked = picked === slug ? null : slug);
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && picked && (picked = null)} />

<div class="map" class:picking={!!picked} style="--node:{size}px">
  <svg viewBox="0 0 {W} {H}" aria-hidden="true">
    {#each nodes as n (n.slug)}
      <line class="edge {n.mark} w{Math.max(1, Math.min(5, n.strength))}" class:on={n.slug === picked || n.slug === hover} x1={CX} y1={CY} x2={n.x} y2={n.y} />
    {/each}
  </svg>
  <span class="node centre" style="left:{(CX / W) * 100}%;top:{(CY / H) * 100}%">
    <span class="pic">{#if centre}<img src={centre} alt="" />{:else}<span class="ini">{initials(card.name)}</span>{/if}</span>
    <span class="name">{card.name}</span>
  </span>
  {#each nodes as n (n.slug)}
    <button class="node {n.mark} side-{n.side}" class:sel={n.slug === picked} class:dim={!!picked && n.slug !== picked} style="left:{(n.x / W) * 100}%;top:{(n.y / H) * 100}%"
      aria-pressed={n.slug === picked} aria-label="{n.name}, {typeOf(n)}" title={n.name}
      onclick={() => pick(n.slug)} onmouseenter={() => (hover = n.slug)} onmouseleave={() => (hover = null)}>
      <span class="pic">{#if n.cover}<img src={n.cover} alt="" loading="lazy" />{:else}<span class="ini">{initials(n.name)}</span>{/if}</span>
      <span class="name" aria-hidden="true">{n.name}</span>
    </button>
  {/each}
</div>

<div class="legend small meta">
  <span><span class="lg link"></span>{t("link, from the shared catalog")}</span>
  <span><span class="lg mine"></span>{t("yours, never proposed")}</span>
  <span><span class="lg maybe"></span>{t("same listeners, to confirm")}</span>
  <span><span class="lg sug"></span>{t("suggested, not linked yet")}</span>
</div>

{#if sel}
  {@const n = sel}
  <div class="detail {n.mark}" role="status">
    <div class="what">
      <span class="line">
        <span class="type">{typeOf(n)}</span>
        <span class="accent">→</span>
        <button class="to" class:dim-name={n.link && !n.link.carded} title={n.link && !n.link.carded ? t("no card yet: look at it before keeping it") : null}
          onclick={() => go({ name: "artist", slug: n.slug })}>{n.name}</button>
        {#if n.link?.mine}<span class="sg-chip sg-chip-yours mark" title={t("drawn or changed by you — never proposed")}>{t("yours")}</span>{/if}
      </span>
      {#if n.link?.why.length}<div class="whys">{#each n.link.why as w}<span class="sg-chip sg-chip-yours">{w}</span>{/each}</div>{/if}
      {#if noteOf(n)}<span class="note">{noteOf(n)}</span>{/if}
    </div>
    <Gauge value={n.strength} kind={gaugeOf(n.mark)} />
    <div class="acts">
      {#if n.link}
        {@const l = n.link}
        <button class="sg-btn sg-btn-s go-b" onclick={() => onedit(l)}>{n.mark === "maybe" ? t("confirm") : t("edit")}</button>
        {#if l.replaced}<button class="sg-btn sg-btn-s" title={t("forget your change: the shared catalog's link again")} onclick={() => onreset(l)}>{t("shared catalog's")}</button>{/if}
        <button class="sg-btn sg-btn-s" title={t("remove, for you")} onclick={() => onremove(l)}>{t("remove")}</button>
      {:else if n.proposed}
        {@const p = n.proposed}
        <button class="sg-btn sg-btn-s go-b" onclick={() => onkeepproposed(p)}>{t("keep")}</button>
        <button class="sg-btn sg-btn-s" title={t("it will not be proposed again")} onclick={() => ondismiss(p.slug)}>{t("dismiss")}</button>
      {:else if n.guess}
        {@const g = n.guess}
        <button class="sg-btn sg-btn-s go-b" onclick={() => onkeepguess(g)}>{t("keep")}</button>
        <button class="sg-btn sg-btn-s" title={t("it will not be guessed again")} onclick={() => ondismiss(g.slug)}>{t("dismiss")}</button>
      {/if}
    </div>
  </div>
{:else}
  <p class="detail none meta">{nodes.length
    ? t("Pick an artist around {name} to see why it is there, and to edit, confirm, keep or dismiss it.", { name: card.name })
    : t("no link yet")}</p>
{/if}

<style>
  /* the artist's links as a small map, on the big map's rules (Signal):
     a dotted ground, round artists ringed by who says so, the stroke
     too, its thickness the strength */
  .map { position: relative; width: 100%; aspect-ratio: 800 / 520; border-radius: var(--radius-l); border: 1px solid var(--line);
    background: radial-gradient(circle, rgba(255, 255, 255, .07) 1px, transparent 1.5px) 0 0 / 28px 28px,
      radial-gradient(600px 320px at 50% 50%, rgba(61, 242, 176, .07), transparent 70%), rgba(8, 10, 18, .6); }
  svg { position: absolute; inset: 0; width: 100%; height: 100%; overflow: visible; }
  .edge { stroke: var(--role-catalog); stroke-linecap: round; opacity: .7; vector-effect: non-scaling-stroke; transition: opacity var(--dur) ease; }
  .edge.w1 { stroke-width: 1; } .edge.w2 { stroke-width: 1.75; } .edge.w3 { stroke-width: 2.5; } .edge.w4 { stroke-width: 3.5; } .edge.w5 { stroke-width: 5; }
  .edge.mine { stroke: var(--role-yours); }
  .edge.maybe { stroke: var(--ink-quiet); stroke-dasharray: 5 5; }
  .edge.sug { stroke: var(--role-branch); stroke-dasharray: 1 6; }
  .map.picking .edge { opacity: .18; }
  .edge.on, .map.picking .edge.on { opacity: 1; filter: drop-shadow(0 0 6px currentColor); }

  .node { position: absolute; width: var(--node); height: var(--node); transform: translate(-50%, -50%); padding: 0;
    border-radius: 50%; color: var(--ink); transition: opacity var(--dur) ease; }
  .pic { display: flex; align-items: center; justify-content: center; width: 100%; height: 100%;
    border-radius: 50%; overflow: hidden; border: 2.5px solid var(--role-catalog); background: linear-gradient(135deg, #232846, #3B2F74);
    box-shadow: 0 0 0 4px var(--bg); transition: transform var(--dur) ease, box-shadow var(--dur) ease; }
  .pic img { display: block; width: 100%; height: 100%; object-fit: cover; }
  .ini { font-family: var(--font-display); font-size: 12px; font-weight: 700; color: var(--ink-quiet); }
  .mine .pic { border-color: var(--role-yours); }
  .maybe .pic { border-color: var(--ink-quiet); border-style: dashed; }
  .sug .pic { border-color: var(--role-branch); border-style: dotted; }
  .sug .pic img, .sug .ini { opacity: .6; }
  .name { position: absolute; top: 100%; left: 50%; transform: translateX(-50%); margin-top: 8px; max-width: 150px;
    overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-family: var(--font-display); font-weight: 600; font-size: 13px;
    line-height: 1.3; color: var(--ink); text-shadow: 0 1px 6px var(--bg), 0 0 2px var(--bg), 0 0 2px var(--bg); }
  .side-r .name, .side-l .name { top: 50%; margin-top: 0; transform: translateY(-50%); }
  .side-r .name { left: 100%; margin-left: 10px; }
  .side-l .name { left: auto; right: 100%; margin-right: 10px; }
  button.node:hover .pic { transform: scale(1.1); box-shadow: 0 0 0 4px var(--bg), 0 0 0 9px var(--veil-3); }
  .node.sel .pic { box-shadow: 0 0 0 4px var(--bg), 0 0 0 6.5px var(--ink), 0 8px 26px rgba(238, 241, 255, .25); }
  .node.dim { opacity: .4; }
  .node.dim:hover { opacity: 1; }
  button.node:hover { z-index: 3; }
  .node.sel { z-index: 2; }
  .node.sel .name { font-weight: 700; }
  button.node:focus-visible { outline: none; box-shadow: none; }
  button.node:focus-visible .pic { box-shadow: 0 0 0 4px var(--bg), 0 0 0 6px var(--role-branch), 0 0 0 10px var(--role-branch-tint); }
  /* the artist of the card, at the centre, in the playing colour's halo */
  .centre { width: 64px; height: 64px; z-index: 1; }
  .centre .pic { border-color: var(--role-playing); box-shadow: 0 0 0 4px var(--bg), 0 0 0 12px rgba(61, 242, 176, .16), 0 10px 34px rgba(61, 242, 176, .45); }
  .centre .ini { font-size: 18px; }
  .centre .name { margin-top: 18px; font-size: var(--size-text); font-weight: 700; max-width: 220px; }

  .legend { display: flex; flex-wrap: wrap; gap: 8px 18px; padding: 16px 0 10px; color: var(--ink-quiet); }
  .legend > span { display: inline-flex; align-items: center; gap: 10px; }
  .lg { flex: none; width: 30px; height: 0; border-top: 2.5px solid var(--role-catalog); }
  .lg.mine { border-top-color: var(--role-yours); }
  .lg.maybe { border-top: 2px dashed var(--ink-quiet); }
  .lg.sug { border-top: 2.5px dotted var(--role-branch); }

  /* the one picked: what ties it, and what can be done, on a soft card */
  .detail { display: flex; flex-wrap: wrap; align-items: center; gap: 12px 18px; min-height: 76px; margin: 0;
    padding: 14px 18px; border-radius: var(--radius); background: var(--veil-2); border-left: 3px solid var(--role-catalog); }
  .detail.none { background: none; border-left-color: transparent; padding-left: 0; font-size: var(--size-meta); }
  .detail.mine { border-left-color: var(--role-yours); }
  .detail.maybe { border-left: 3px dashed var(--ink-quiet); }
  .detail.sug { border-left: 3px dashed var(--role-branch); }
  .meta { color: var(--ink-quiet); }
  .what { flex: 1 1 260px; min-width: 0; display: flex; flex-direction: column; gap: 6px; }
  .line { display: flex; flex-wrap: wrap; align-items: center; gap: 0 10px; }
  .type { font-size: var(--size-label); font-weight: 600; color: var(--role-catalog); }
  .mine .type { color: var(--role-yours); }
  .maybe .type { color: var(--ink-quiet); }
  .sug .type { color: var(--role-branch); }
  .accent { color: var(--role-branch); }
  .to { font-family: var(--font-display); font-weight: 600; color: var(--ink); }
  .to:hover { color: var(--role-catalog); }
  .dim-name { color: var(--ink-quiet); font-weight: 400; }
  .mark { height: 22px; padding: 0 8px; font-size: 11px; }
  .whys { display: flex; flex-wrap: wrap; gap: 6px; }
  .note { font-size: var(--size-meta); color: var(--ink-quiet); }
  .acts { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .go-b { border-color: var(--role-yours); color: var(--role-yours); }
</style>

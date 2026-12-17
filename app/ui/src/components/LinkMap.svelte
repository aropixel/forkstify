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

<div class="map" style="--node:{size}px">
  <svg viewBox="0 0 {W} {H}" aria-hidden="true">
    {#each nodes as n (n.slug)}
      <line class="edge {n.mark}" class:on={n.slug === picked || n.slug === hover} x1={CX} y1={CY} x2={n.x} y2={n.y} />
    {/each}
  </svg>
  <span class="node centre" style="left:{(CX / W) * 100}%;top:{(CY / H) * 100}%">
    <span class="pic">{#if centre}<img src={centre} alt="" />{:else}<span class="ini">{initials(card.name)}</span>{/if}</span>
    <span class="name mono">{card.name}</span>
  </span>
  {#each nodes as n (n.slug)}
    <button class="node {n.mark} side-{n.side}" class:sel={n.slug === picked} style="left:{(n.x / W) * 100}%;top:{(n.y / H) * 100}%"
      aria-pressed={n.slug === picked} aria-label="{n.name}, {typeOf(n)}" title={n.name}
      onclick={() => pick(n.slug)} onmouseenter={() => (hover = n.slug)} onmouseleave={() => (hover = null)}>
      <span class="pic">{#if n.cover}<img src={n.cover} alt="" loading="lazy" />{:else}<span class="ini">{initials(n.name)}</span>{/if}</span>
      <span class="name mono" aria-hidden="true">{n.name}</span>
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
      <span class="mono line">
        <span class="type">{typeOf(n)}</span>
        <span class="accent">→</span>
        <button class="to" class:dim-name={n.link && !n.link.carded} title={n.link && !n.link.carded ? t("no card yet: look at it before keeping it") : null}
          onclick={() => go({ name: "artist", slug: n.slug })}>{n.name}</button>
        {#if n.link?.mine}<span class="mark small" title={t("drawn or changed by you — never proposed")}>{t("yours")}</span>{/if}
      </span>
      {#if n.link?.why.length}<div class="whys">{#each n.link.why as w}<span class="why small">{w}</span>{/each}</div>{/if}
      {#if noteOf(n)}<span class="note">{noteOf(n)}</span>{/if}
    </div>
    <Gauge value={n.strength} kind={gaugeOf(n.mark)} />
    <div class="acts">
      {#if n.link}
        {@const l = n.link}
        <button class="btn b go-b" onclick={() => onedit(l)}>{n.mark === "maybe" ? t("confirm") : t("edit")}</button>
        {#if l.replaced}<button class="btn b" title={t("forget your change: the shared catalog's link again")} onclick={() => onreset(l)}>{t("shared catalog's")}</button>{/if}
        <button class="btn b" title={t("remove, for you")} onclick={() => onremove(l)}>{t("remove")}</button>
      {:else if n.proposed}
        {@const p = n.proposed}
        <button class="btn b go-b" onclick={() => onkeepproposed(p)}>{t("keep")}</button>
        <button class="btn b" title={t("it will not be proposed again")} onclick={() => ondismiss(p.slug)}>{t("dismiss")}</button>
      {:else if n.guess}
        {@const g = n.guess}
        <button class="btn b go-b" onclick={() => onkeepguess(g)}>{t("keep")}</button>
        <button class="btn b" title={t("it will not be guessed again")} onclick={() => ondismiss(g.slug)}>{t("dismiss")}</button>
      {/if}
    </div>
  </div>
{:else}
  <p class="detail none meta">{nodes.length
    ? t("Pick an artist around {name} to see why it is there, and to edit, confirm, keep or dismiss it.", { name: card.name })
    : t("no link yet")}</p>
{/if}

<style>
  .map { position: relative; width: 100%; aspect-ratio: 800 / 520; }
  svg { position: absolute; inset: 0; width: 100%; height: 100%; overflow: visible; }
  .edge { stroke: var(--role-catalog); stroke-width: 1.5; opacity: .6; vector-effect: non-scaling-stroke; }
  .edge.mine { stroke: var(--role-edit); }
  .edge.maybe { stroke: var(--text-meta); stroke-dasharray: 5 4; }
  .edge.sug { stroke: var(--role-vector); stroke-dasharray: 2 5; opacity: .5; }
  .edge.on { opacity: 1; stroke-width: 3; }

  .node { position: absolute; width: var(--node); height: var(--node); transform: translate(-50%, -50%); padding: 0;
    border-radius: 50%; color: var(--text-primary); }
  .node.sug { width: calc(var(--node) - 8px); height: calc(var(--node) - 8px); }
  .pic { display: flex; align-items: center; justify-content: center; width: 100%; height: 100%; box-sizing: border-box;
    border-radius: 50%; overflow: hidden; border: 2px solid var(--role-catalog); background: var(--surface-raised);
    box-shadow: 0 0 0 3px var(--surface-panel); }
  .pic img { display: block; width: 100%; height: 100%; object-fit: cover; }
  .ini { font-size: 13px; font-weight: 700; color: var(--text-meta); }
  .mine .pic { border-color: var(--role-edit); }
  .maybe .pic { border-color: var(--text-meta); border-style: dashed; }
  .sug .pic { border-color: var(--role-vector); border-style: dashed; }
  .sug .pic img, .sug .ini { opacity: .55; }
  .name { position: absolute; top: 100%; left: 50%; transform: translateX(-50%); margin-top: 6px; padding: 0 4px;
    max-width: 150px; overflow: hidden; text-overflow: ellipsis; border-radius: 3px; background: var(--surface-panel);
    white-space: nowrap; font-size: 12px; line-height: 1.3; }
  .side-r .name, .side-l .name { top: 50%; max-width: 150px; margin-top: 0; transform: translateY(-50%); }
  .side-r .name { left: 100%; margin-left: 8px; }
  .side-l .name { left: auto; right: 100%; margin-right: 8px; }
  button.node:hover .pic, .node.sel .pic { box-shadow: 0 0 0 3px var(--surface-panel), 0 0 0 6px var(--text-bright); }
  button.node:hover { z-index: 3; }
  .node.sel { z-index: 2; }
  .node.sel .name { font-weight: 700; color: var(--text-bright); }
  button.node:focus-visible { outline: 2px solid var(--text-bright); outline-offset: 6px; }
  .centre { width: 88px; height: 88px; z-index: 1; }
  .centre .pic { border: 3px solid var(--text-bright); }
  .centre .ini { font-size: 22px; }
  .centre .name { font-size: var(--text-cell); font-weight: 700; color: var(--text-bright); max-width: 220px; }

  .legend { display: flex; flex-wrap: wrap; gap: var(--space-2) var(--space-8); }
  .legend > span { display: inline-flex; align-items: center; gap: var(--space-3); }
  .lg { flex: none; width: 22px; border-top: 2px solid var(--role-catalog); }
  .lg.mine { border-top-color: var(--role-edit); }
  .lg.maybe { border-top: 2px dashed var(--text-meta); }
  .lg.sug { border-top: 2px dotted var(--role-vector); }

  .detail { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-5) var(--space-8); min-height: 76px;
    box-sizing: border-box; margin: 0; padding: var(--space-5) 0 var(--space-5) var(--space-6); border-left: 2px solid var(--role-catalog); }
  .detail.none { border-left-color: transparent; padding-left: 0; }
  .detail.mine { border-left-color: var(--role-edit); }
  .detail.maybe { border-left-color: var(--text-meta); }
  .detail.sug { border-left-color: var(--role-vector); }
  .what { flex: 1 1 320px; min-width: 0; display: flex; flex-direction: column; gap: var(--space-2); }
  .line { display: flex; flex-wrap: wrap; align-items: center; gap: 0 var(--space-5); }
  .type { color: var(--role-catalog); }
  .mine .type { color: var(--role-edit); }
  .maybe .type { color: var(--text-meta); }
  .sug .type { color: var(--role-vector); }
  .accent { color: var(--role-branch); font-weight: 700; }
  .to { color: var(--text-bright); font-weight: 700; }
  .to:hover { opacity: .5; }
  .dim-name { color: var(--text-meta); font-weight: 400; }
  .mark { padding: 0 var(--space-2); border: 1px solid var(--role-edit); border-radius: 4px; color: var(--role-edit); }
  .whys { display: flex; flex-wrap: wrap; gap: var(--space-2); }
  .why { padding: 0 var(--space-4); border-radius: 999px; background: color-mix(in oklab, var(--role-edit) 16%, transparent); }
  .note { font-size: var(--text-term); }
  .acts { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-3); }
  .b { min-height: 32px; padding: 0 var(--space-5); font-size: var(--text-term); }
  .go-b { border-color: var(--role-edit); color: var(--role-edit); font-weight: 700; }
</style>

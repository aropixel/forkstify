<script lang="ts">
  // My connections, as a map (mockup "My catalog · connections map",
  // Joel, 2026-12-04): every card a disc, bigger the more familiar, ringed
  // when liked; every link drawn alike, one kind of link (Joel,
  // 2026-12-09 — yours are told apart in the panel and counted in the header; no
  // "show: mine" filter since 2026-12-11). Pick one to see what it is tied to. Beyond the mockup (Joel,
  // the same day): the artists can be moved — where they stand is kept on
  // this machine, per profile —, the map zooms, and a link is written on
  // it, dragged from one artist to another with shift held or with
  // "connect to another artist" then a click on the other one; ctrl (cmd
  // on a Mac) moves an artist with everyone it is tied to. Made readable
  // for a large catalog (Joel, 2026-12-06): an artist picked keeps only
  // what lies within 1, 2 or 3 steps, hovering one lights it and its
  // ties, far away the artists are dots but the most familiar, the
  // artists with no link are off the map, and the map can
  // keep only those known at least so well. Then (the same day): the
  // hover follows the steps, what a click leaves out nearly vanishes,
  // and "few links" filters the map down to the artists with at most so
  // many links — those with none come onto the map then, the others stay
  // as ghosts to link them to. And the
  // artist picked shows what is proposed for it — guessed in the vectors
  // or by Claude, on demand — to keep or dismiss, as on its card.
  // The home shows the same map (0061) with `home` set: the map alone,
  // the artists faded by their weight in a draw at this comfort, the one
  // picked bound to the home's panel, no link written from it.
  import { onMount, untrack } from "svelte";
  import { ask, onNotice, profileName, send } from "../lib/frontier";
  import type { Proposals } from "../lib/bindings/Proposals";
  import { go } from "../lib/route.svelte";
  import { label } from "../lib/wording";
  import { t, plural } from "../lib/i18n/index.svelte";
  import { layout, type Point } from "../lib/layout";
  import type { CatalogRow } from "../lib/bindings/CatalogRow";
  import type { Edge } from "../lib/bindings/Edge";
  import type { Kind } from "../lib/bindings/Kind";
  import Cover from "./Cover.svelte";
  import Gauge from "./Gauge.svelte";
  import Icon from "./Icon.svelte";
  import LinkEditor, { type Written } from "./LinkEditor.svelte";


  /** The home's map: each artist's weight in a draw, and the one the
   * wheel is passing over. */
  type HomeMap = { weights: Record<string, number>; spin: string | null };
  let { home = null, sel = $bindable(null) }: { home?: HomeMap | null; sel?: string | null } = $props();

  let rows = $state<CatalogRow[] | null>(null);
  let edges = $state<Edge[]>([]);
  let kinds = $state<Kind[]>([]);
  /** The tokens of why already used (0055), for the link editor. */
  let words = $state<string[]>([]);
  let pos = $state<Record<string, Point>>({});
  let view = $state({ x: 0, y: 0, k: 1 });
  let box = $state<HTMLDivElement | null>(null);
  let width = $state(0);
  let height = $state(0);
  /** "connect to another artist": the next artist clicked is the other end. */
  let linking = $state(false);
  /** A link being dragged out with shift: from whom, to where the pointer is. */
  let band = $state<{ from: string; at: Point } | null>(null);
  /** A link to write; `initial` when it comes from a proposal. */
  let editing = $state<{ from: string; to: string; initial?: { strength: number; how: string | null; why: string[] }; name?: string } | null>(null);
  /** What is guessed and proposed for the artist picked. */
  let card = $state<Proposals | null>(null);
  /** A line clicked: the tie it draws, told in the side panel. */
  let tie = $state<Edge | null>(null);
  let find = $state("");
  let sure = $state(false);
  let key = "";
  /** How many steps around the artist picked stay in sight. */
  let steps = $state(1);
  /** Only the artists at least this familiar are on the map. */
  let least = $state(0);
  /** The artist under the pointer: it and its ties are lit. */
  let hov = $state<string | null>(null);
  /** "few links": the map stands out the artists with at most this many links. */
  let fewest = $state<number | null>(null);
  /** Which of an artist's three states (0053) are on the map: the added
   * ones by default; to discover and excluded (0052) on demand. */
  type Standing = "added" | "to discover" | "excluded";
  let standings = $state<Record<Standing, boolean>>({ "added": true, "to discover": false, "excluded": false });
  const standingOf = (r: CatalogRow): Standing => (r.excluded ? "excluded" : r.added ? "added" : "to discover");

  // `audience` is what a service reports, not a similarity (0026): the
  // map leaves it out, as the vectors do
  // and the excluded artists are out of it, their ties with them, unless asked
  const out = $derived(new Set(standings["excluded"] ? [] : (rows ?? []).filter((r) => r.excluded).map((r) => r.slug)));
  // the states asked for; the one picked always; and while connecting,
  // the artists to discover too, to be tied to
  const kept = $derived((rows ?? []).filter((r) => !out.has(r.slug)
    && (standings[standingOf(r)] || r.slug === sel || (linking && standingOf(r) === "to discover"))));
  const counts = $derived.by(() => {
    const n: Record<Standing, number> = { "added": 0, "to discover": 0, "excluded": 0 };
    for (const r of rows ?? []) n[standingOf(r)]++;
    return n;
  });
  const STANDINGS: { k: Standing; c: string; tip: string }[] = [
    { k: "added", c: "st-added", tip: "in your forkstify: your library, a like, a card you made, or added" },
    { k: "to discover", c: "st-disc", tip: "the catalog's cards you have not decided on yet" },
    { k: "excluded", c: "st-excl", tip: "out of your forkstify — off the map unless this is on" },
  ];
  const showStanding = (k: Standing) => { standings = { ...standings, [k]: true }; keepFilters(); };
  // every link, mine or not: one of the shared catalog plays as much as
  // one I drew, so the map hides none (Joel, 2026-12-11); mine stay told
  // in the header's count and the panel
  const drawn = $derived(edges.filter((e) => e.kind !== "audience" && !out.has(e.from) && !out.has(e.to)));
  const bySlug = $derived(new Map((rows ?? []).map((r) => [r.slug, r])));
  /** How many artists each one is tied to (links and connections, `audience` aside). */
  const degree = $derived.by(() => {
    const m = new Map<string, Set<string>>();
    for (const e of drawn) { (m.get(e.from) ?? m.set(e.from, new Set()).get(e.from)!).add(e.to); (m.get(e.to) ?? m.set(e.to, new Set()).get(e.to)!).add(e.from); }
    return new Map([...m].map(([k, v]) => [k, v.size]));
  });
  /** Who has a tie at all: the others are on the map only to be found by "few links". */
  const tiedAtAll = $derived(new Set(degree.keys()));
  const ties = (slug: string) => degree.get(slug) ?? 0;
  const countAt = (n: number) => kept.filter((r) => ties(r.slug) <= n && (r.familiarity >= least || r.slug === sel)).length;
  /** An artist "few links" stands out. */
  const thin = (slug: string) => fewest !== null && ties(slug) <= fewest;
  const onMap = $derived(new Set(kept.filter((r) => (tiedAtAll.has(r.slug) || fewest !== null) && (r.familiarity >= least || r.slug === sel)).map((r) => r.slug)));
  /** The lines drawn: between two artists on the map. */
  const lines = $derived(drawn.filter((e) => onMap.has(e.from) && onMap.has(e.to)));
  const adj = $derived.by(() => {
    const m = new Map<string, string[]>();
    for (const e of lines) { (m.get(e.from) ?? m.set(e.from, []).get(e.from)!).push(e.to); (m.get(e.to) ?? m.set(e.to, []).get(e.to)!).push(e.from); }
    return m;
  });
  /** Whom the map is about: the artist hovered, else the one picked. */
  const focus = $derived(hov ?? (sel && onMap.has(sel) ? sel : null));
  /** How many steps each artist around the focus is, hovered or picked. */
  const dist = $derived.by(() => {
    const d = new Map<string, number>();
    if (!focus) return d;
    const depth = steps;
    d.set(focus, 0);
    let ring = [focus];
    for (let n = 1; n <= depth && ring.length; n++) {
      const next: string[] = [];
      for (const s of ring) for (const o of adj.get(s) ?? []) if (!d.has(o)) { d.set(o, n); next.push(o); }
      ring = next;
    }
    return d;
  });
  const picked = $derived(sel ? bySlug.get(sel) ?? null : null);
  const pickedTies = $derived(drawn.filter((e) => e.from === sel || e.to === sel)
    .map((e) => ({ slug: e.from === sel ? e.to : e.from, edge: e }))
    .sort((a, b) => Number(b.edge.mine) - Number(a.edge.mine) || b.edge.proximity - a.edge.proximity));

  const size = (fam: number) => 38 + fam * 6;
  /** Far away, an artist is a dot; the most familiar, the one picked and
   * those around it keep their cover, never smaller than this on screen. */
  const LEAST = 24;
  function look(r: CatalogRow): { w: number; dot: boolean } {
    const w = size(r.familiarity);
    if (w * view.k >= LEAST) return { w, dot: false };
    if (r.slug === sel || dist.has(r.slug) || r.familiarity >= 4 || thin(r.slug)) return { w: LEAST / view.k, dot: false };
    return { w: Math.min(w, Math.max(w * 0.35, 7 / view.k)), dot: true };
  }
  const save = () => localStorage.setItem(key, JSON.stringify(Object.fromEntries(Object.entries(pos).map(([s, p]) => [s, [Math.round(p.x), Math.round(p.y)]]))));

  async function load(placeAll = false) {
    const [catalog, ties] = await Promise.all([ask("Catalog"), ask("Connections")]);
    if (typeof catalog !== "object" || !("Catalog" in catalog) || typeof ties !== "object" || !("Connections" in ties)) return;
    edges = ties.Connections.edges;
    kinds = ties.Connections.kinds;
    words = ties.Connections.words;
    const known = new Map<string, Point>();
    const tied = new Set(edges.filter((e) => e.kind !== "audience").flatMap((e) => [e.from, e.to]));
    if (!placeAll) {
      const saved: Record<string, [number, number]> = JSON.parse(localStorage.getItem(key) ?? "{}");
      for (const r of catalog.Catalog) {
        const p = pos[r.slug] ?? (saved[r.slug] ? { x: saved[r.slug][0], y: saved[r.slug][1] } : null);
        // one with no tie is placed afresh, beside the first it gets
        if (p && tied.has(r.slug)) known.set(r.slug, p);
      }
    }
    const fresh = known.size === 0;
    const placed = layout(catalog.Catalog.map((r) => r.slug), drawn.map((e) => [e.from, e.to]), known);
    pos = Object.fromEntries(placed);
    rows = catalog.Catalog;
    save();
    if (fresh) requestAnimationFrame(fit);
  }

  // what is proposed for the artist picked, read again when it changes
  async function readCard(slug: string | null) {
    if (!slug) { card = null; return; }
    const r = await ask({ Proposals: { slug } });
    if (sel === slug) card = typeof r === "object" && "Proposals" in r ? r.Proposals : null;
  }
  $effect(() => { readCard(sel); });
  // on demand only: each call costs the listener's tokens (Joel, 2026-12-02)
  async function askClaude() {
    const slug = sel!;
    await send({ Suggest: { slug } });
    readCard(slug);
  }
  async function dismiss(to: string) {
    await send({ Decline: { from: sel!, to } });
    readCard(sel);
  }
  // excluded from the map: the artist leaves it, and the rest of my forkstify (0052)
  async function exclude(r: CatalogRow) {
    await send({ Artist: { aim: { Card: { slug: r.slug, name: r.name } }, gesture: r.excluded ? "Include" : "Exclude" } });
    if (!r.excluded && !standings["excluded"]) sel = null;
    load();
  }
  async function add(r: CatalogRow) {
    await send({ Artist: { aim: { Card: { slug: r.slug, name: r.name } }, gesture: "Add" } });
    load();
  }
  const why = (g: { closeness: number; shared: string[] }) =>
    `${t("close in the vectors ({n}%)", { n: Math.round(g.closeness * 100) })}${g.shared.length ? ` · ${t("shares {tags}", { tags: g.shared.join(", ") })}` : ""}`;

  // the map's filters are kept on this machine, per profile, as the places
  const keepFilters = () => localStorage.setItem(`${key}.filters`, JSON.stringify({ steps, least, fewest, standings }));
  onMount(() => {
    profileName().then((p) => {
      key = `forkstify.map.${p}`;
      // the home's map keeps the places, not the map screen's filters
      if (home) { load(); return; }
      const f = JSON.parse(localStorage.getItem(`${key}.filters`) ?? "{}");
      if ([1, 2, 3].includes(f.steps)) steps = f.steps;
      if (typeof f.least === "number" && f.least >= 0 && f.least <= 5) least = f.least;
      if (typeof f.fewest === "number" && f.fewest >= 0 && f.fewest <= 5) fewest = f.fewest;
      if (f.standings && typeof f.standings === "object")
        for (const k of ["added", "to discover", "excluded"] as const) if (typeof f.standings[k] === "boolean") standings[k] = f.standings[k];
      // the filters saved before the three boxes
      if (f.showExcluded === true) standings["excluded"] = true;
      if (f.everyone === true) standings["to discover"] = true;
      load();
    });
    const esc = (e: KeyboardEvent) => { if (e.key === "Escape" && !editing) { linking = false; band = null; } };
    window.addEventListener("keydown", esc);
    // Claude answered: what it proposes shows
    const off = onNotice((n) => { if (typeof n === "object" && "Suggested" in n) readCard(sel); });
    return () => { window.removeEventListener("keydown", esc); off.then((u) => u()); };
  });

  // --- the view: zoom about a point, fit, centre on one
  function zoomAt(mx: number, my: number, factor: number) {
    const k = Math.min(4, Math.max(0.08, view.k * factor));
    view = { k, x: mx - (mx - view.x) * (k / view.k), y: my - (my - view.y) * (k / view.k) };
  }
  function fit() {
    const ps = Object.entries(pos).filter(([s]) => onMap.has(s)).map(([, p]) => p);
    if (!ps.length || !width || !height) return;
    const xs = ps.map((p) => p.x), ys = ps.map((p) => p.y);
    const [x0, x1, y0, y1] = [Math.min(...xs) - 60, Math.max(...xs) + 60, Math.min(...ys) - 60, Math.max(...ys) + 60];
    const k = Math.min(4, Math.min(width / (x1 - x0), height / (y1 - y0)));
    view = { k, x: (width - (x1 + x0) * k) / 2, y: (height - (y1 + y0) * k) / 2 };
  }
  function centre(slug: string) {
    const p = pos[slug];
    if (!p) return;
    const k = Math.max(view.k, 1);
    view = { k, x: width / 2 - p.x * k, y: height / 2 - p.y * k };
  }
  function pick(slug: string | null) {
    sel = slug;
    tie = null;
    if (slug && onMap.has(slug) && !visible(slug)) centre(slug);
  }
  const visible = (slug: string) => {
    const p = pos[slug];
    if (!p) return false;
    const sx = p.x * view.k + view.x, sy = p.y * view.k + view.y;
    return sx > 0 && sy > 0 && sx < width && sy < height;
  };
  function onWheel(e: WheelEvent) {
    // the home's map zooms by its buttons only: the wheel and the
    // trackpad scroll the page; a pinch (ctrl + wheel) zooms nothing
    if (home) { if (e.ctrlKey) e.preventDefault(); return; }
    e.preventDefault();
    const r = box!.getBoundingClientRect();
    zoomAt(e.clientX - r.left, e.clientY - r.top, Math.exp(-e.deltaY * 0.0015));
  }
  function findIt(e: SubmitEvent) {
    e.preventDefault();
    const q = fold(find.trim());
    if (!q || !rows) return;
    const hit = rows.find((r) => fold(r.name) === q) ?? rows.find((r) => fold(r.name).includes(q));
    if (hit) { sel = hit.slug; tie = null; if (!standings[standingOf(hit)]) showStanding(standingOf(hit)); if (!onMap.has(hit.slug) && !tiedAtAll.has(hit.slug)) { fewest = 0; keepFilters(); } requestAnimationFrame(() => centre(hit.slug)); }
  }
  const fold = (t: string) => t.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();

  // --- the pointer: an artist moved, linked, or picked; the map panned
  /** `group`: what moves with the artist held — itself, and with ctrl
   * (cmd on a Mac) everyone it is tied to on the map. */
  type Press = { slug: string | null; edge: Edge | null; group: { slug: string; ox: number; oy: number }[]; sx: number; sy: number; ox: number; oy: number; moved: boolean; link: boolean };
  let press: Press | null = null;
  const world = (e: PointerEvent): Point => {
    const r = box!.getBoundingClientRect();
    return { x: (e.clientX - r.left - view.x) / view.k, y: (e.clientY - r.top - view.y) / view.k };
  };
  const under = (e: PointerEvent) => (document.elementFromPoint(e.clientX, e.clientY)?.closest("[data-slug]") as HTMLElement | null)?.dataset.slug ?? null;

  function down(e: PointerEvent) {
    if (e.button !== 0) return;
    // the buttons laid over the map keep their click: a capture would take
    // it from them, and the map would read a click in the void
    if ((e.target as Element).closest(".zoom")) return;
    const slug = (e.target as HTMLElement).closest("[data-slug]")?.getAttribute("data-slug") ?? null;
    const line = (e.target as Element).closest("[data-edge]")?.getAttribute("data-edge");
    const edge = !slug && line !== undefined && line !== null ? lines[Number(line)] ?? null : null;
    const p = slug ? pos[slug] : null;
    const tied = slug && (e.ctrlKey || e.metaKey)
      ? [...new Set(lines.flatMap((t) => (t.from === slug ? [t.to] : t.to === slug ? [t.from] : [])))].filter((o) => o !== slug && pos[o])
      : [];
    const group = slug ? [slug, ...tied].map((s) => ({ slug: s, ox: pos[s].x, oy: pos[s].y })) : [];
    hov = null;
    press = { slug, edge, group, sx: e.clientX, sy: e.clientY, ox: p ? p.x : view.x, oy: p ? p.y : view.y, moved: false, link: !!slug && e.shiftKey && !home };
    if (press.link) band = { from: slug!, at: world(e) };
    box!.setPointerCapture(e.pointerId);
  }
  function move(e: PointerEvent) {
    if (!press) return;
    const ddx = e.clientX - press.sx, ddy = e.clientY - press.sy;
    if (!press.moved && Math.hypot(ddx, ddy) < 4) return;
    // the group held shows as the picked artist and its ties
    if (!press.moved && press.group.length > 1) { sel = press.slug; tie = null; }
    press.moved = true;
    if (press.link) band = { from: press.slug!, at: world(e) };
    else if (press.slug) for (const g of press.group) pos[g.slug] = { x: g.ox + ddx / view.k, y: g.oy + ddy / view.k };
    else view = { ...view, x: press.ox + ddx, y: press.oy + ddy };
  }
  function up(e: PointerEvent) {
    const p = press;
    press = null;
    if (!p) return;
    if (p.link) {
      band = null;
      const to = under(e);
      if (to && to !== p.slug) { sel = p.slug; editing = { from: p.slug!, to }; }
    } else if (p.slug && p.moved) {
      save();
    } else if (p.slug) {
      if (linking && sel && p.slug !== sel) { linking = false; editing = { from: sel, to: p.slug }; }
      else { linking = false; tie = null; sel = sel === p.slug ? null : p.slug; }
    } else if (!p.moved && p.edge) {
      linking = false;
      tie = p.edge;
    } else if (!p.moved) {
      linking = false;
      sel = null;
      tie = null;
    }
  }

  // --- a link of mine written on the map (0055): in the learned layer,
  // never in a card
  const between = (a: string, b: string) =>
    edges.filter((e) => (e.from === a && e.to === b) || (e.from === b && e.to === a)).sort((x, y) => Number(y.mine) - Number(x.mine))[0];
  const howOf = (e: Edge) => (e.kind === "mine" || e.kind === "audience" ? null : e.kind);
  async function written(w: Written) {
    const from = editing!.from;
    editing = null;
    tie = null;
    await send({ Link: { from, to: w.to, strength: w.strength, how: w.how, why: w.why } });
    load();
    readCard(sel);
  }
  async function untie(e: Edge) {
    tie = null;
    await send({ Unlink: { from: e.from, to: e.to } });
    load();
  }
  async function backToShared(e: Edge) {
    tie = null;
    await send({ LinkReset: { from: e.from, to: e.to } });
    load();
  }
  const same = (a: Edge | null, b: Edge) => !!a && a.from === b.from && a.to === b.to && a.kind === b.kind;
  async function start(slug: string) {
    await send({ Start: { seed: { Artist: slug } } });
    go({ name: "listening" });
  }
  function ago(days: number | null): string {
    if (days === null) return t("never played");
    if (days < 1) return t("played today");
    if (days < 7) return t("played {n}d ago", { n: days });
    if (days < 60) return t("played {n}w ago", { n: Math.round(days / 7) });
    if (days < 365) return t("played {n}mo ago", { n: Math.round(days / 30) });
    return t("played {n}y ago", { n: Math.round(days / 365) });
  }
  // a name shows when there is room for it, or when it matters
  const named = (r: CatalogRow, dot: boolean) => !dot && (r.slug === sel || r.slug === home?.spin || dist.get(r.slug) === 0 || dist.get(r.slug) === 1
    || size(r.familiarity) * view.k >= 60 || (!focus && r.familiarity >= 5) || (!focus && fewNamed && thin(r.slug)));
  /** The artists "few links" stands out are named, while they are not too many. */
  const fewNamed = $derived(fewest !== null && countAt(fewest) <= 60);
  /** The label keeps a readable size when the map is far. */
  const far = $derived(1 / Math.min(1, view.k));

  // hovering lights an artist and its ties, after a short pause so that
  // crossing the map does not flicker
  let hovTimer: ReturnType<typeof setTimeout> | undefined;
  function over(e: PointerEvent) {
    if (press) return;
    const slug = (e.target as Element).closest("[data-slug]")?.getAttribute("data-slug") ?? null;
    clearTimeout(hovTimer);
    if (slug === hov) return;
    if (slug) hovTimer = setTimeout(() => { if (!press) hov = slug; }, 120);
    else hov = null;
  }
  const leave = () => { clearTimeout(hovTimer); hov = null; };

  // the home's map follows the wheel: it glides to each artist the wheel
  // passes over, close enough to see it, and stays on the one drawn
  let gliding = $state(false);
  let glideTimer: ReturnType<typeof setTimeout> | undefined;
  $effect(() => {
    const s = home?.spin ?? null;
    if (!s || !onMap.has(s)) return;
    gliding = !matchMedia("(prefers-reduced-motion: reduce)").matches;
    // the view is read and written here: untracked, or it would loop
    untrack(() => centre(s));
    clearTimeout(glideTimer);
    glideTimer = setTimeout(() => (gliding = false), 400);
  });

  // the map opens on the whole map, once it has a size and its artists:
  // the places are kept, the view is not
  let fitted = false;
  $effect(() => {
    if (rows && width && height && !fitted) { fitted = true; requestAnimationFrame(fit); }
  });

  // the zoom buttons stay in sight: when the map's foot is below the
  // window, they rise to the window's foot, never above the map's top
  let lift = $state(0);
  $effect(() => {
    if (!box) return;
    const place = () => {
      const r = box!.getBoundingClientRect();
      lift = Math.max(0, Math.min(r.bottom - window.innerHeight, r.height - 80));
    };
    place();
    window.addEventListener("scroll", place, { capture: true, passive: true });
    window.addEventListener("resize", place);
    return () => { window.removeEventListener("scroll", place, { capture: true }); window.removeEventListener("resize", place); };
  });

  /** At this comfort, how likely the artist is to come up: fainter, less. */
  const weightClass = (slug: string) => {
    if (!home || home.spin || focus !== null) return "";
    const w = home.weights[slug] ?? 1;
    return w < 0.6 ? "w1" : w < 0.95 ? "w2" : "";
  };
</script>

<main class:home={!!home}>
  {#if !home}
  <section class="top" aria-label={t("the map")}>
    <div class="title">
      <h1 class="mono">{t("the map")}</h1>
      <span class="meta grow">{rows ? `${plural(kept.length, "{n} artist", "{n} artists")} · ${plural(drawn.length, "{n} link between them", "{n} links between them")}, ${t("{n} of them yours", { n: drawn.filter((e) => e.mine).length })}` : t("reading the cards…")}</span>
      <div class="acts">
        <form class="group" onsubmit={findIt}>
          <label for="mq" class="hidden">{t("find an artist on the map")}</label>
          <input id="mq" class="in" type="search" placeholder={t("find an artist")} bind:value={find} />
        </form>
        <button class="btn add" onclick={() => document.getElementById("q")?.focus()}><Icon name="plus" size={16} /> {t("add an artist")}</button>
      </div>
    </div>
    <div class="tools">
      <div class="group" role="group" aria-label={t("which artists")}><span class="small meta">{t("artists:")}</span>
        {#each STANDINGS as o}
          <button class="chk {o.c}" class:on={standings[o.k]} role="checkbox" aria-checked={standings[o.k]} title={t(o.tip)}
            onclick={() => { standings = { ...standings, [o.k]: !standings[o.k] }; keepFilters(); }}><span class="box" aria-hidden="true"></span>{t(o.k)} <span class="mono meta">{rows ? counts[o.k] : ""}</span></button>
        {/each}
      </div>
      <div class="group" role="group" aria-label={t("around the artist picked")}><span class="small meta">{t("around:")}</span>
        {#each [1, 2, 3] as n}
          <button class="btn s" class:on={steps === n} aria-pressed={steps === n} onclick={() => { steps = n; keepFilters(); }}>{plural(n, "{n} step", "{n} steps")}</button>
        {/each}
      </div>
      <div class="group" role="group" aria-label={t("familiarity at least")}><span class="small meta">{t("known at least:")}</span>
        {#each [0, 1, 2, 3, 4, 5] as n}
          <button class="btn s" class:on={least === n} aria-pressed={least === n} aria-label={n ? t("familiarity {n} or more", { n }) : t("any familiarity")}
            onclick={() => { least = n; keepFilters(); }}>{n || t("any")}</button>
        {/each}
      </div>
      <div class="group" role="group" aria-label={t("few links")}><span class="small meta">{t("few links:")}</span>
        {#each [null, 0, 1, 2, 3, 5] as n}
          <button class="btn s" class:on={fewest === n} aria-pressed={fewest === n}
            title={n === null ? t("every artist alike") : n === 0 ? t("the artists with no link, brought onto the map") : plural(n, "the artists with {n} link or fewer", "the artists with {n} links or fewer")}
            onclick={() => { fewest = n; keepFilters(); }}>{n === null ? t("off") : n === 0 ? t("none") : `≤ ${n}`}{n === null ? "" : ` (${countAt(n)})`}</button>
        {/each}
      </div>
      <div class="legend small meta">
        <span><span class="line cat" aria-hidden="true"></span>{t("link")}</span>
        <span><span class="ring" aria-hidden="true"></span>{t("liked")}</span>
        {#if standings["to discover"] || linking}<span><span class="ring disc" aria-hidden="true"></span>{t("to discover")}</span>{/if}
        {#if standings["excluded"]}<span><span class="ring excl" aria-hidden="true"></span>{t("excluded")}</span>{/if}
        <span>{t("bigger = more familiar")}</span>
        <span>{t("far away: dots, but the most familiar")}</span>
      </div>
    </div>
  </section>
  {/if}

  <section class="panel" aria-label={t("connections map")}>
    <div class="map" class:linking class:deep={!hov && focus !== null} bind:this={box} bind:clientWidth={width} bind:clientHeight={height}
      onwheel={onWheel} onpointerdown={down} onpointermove={move} onpointerup={up} onpointercancel={() => { press = null; band = null; }}
      onpointerover={over} onpointerleave={leave}
      role="application" aria-label={t("the map: drag to move, ctrl-drag to move an artist with its ties, wheel to zoom, shift-drag from one artist to another to link them")}>
      <div class="world" class:glide={gliding} style="transform: translate({view.x}px, {view.y}px) scale({view.k})">
        <!-- a box wide enough for any place, so a line can be clicked
             wherever it lies; the box itself lets clicks through -->
        <svg class="edges" viewBox="-20000 -20000 40000 40000" aria-hidden="true">
          {#each lines as e, i}
            {@const a = pos[e.from]}{@const b = pos[e.to]}
            {#if a && b}
              <line class:on={same(tie, e) || (focus !== null && (e.from === focus || e.to === focus))}
                class:picked={same(tie, e)} class:dim={(tie !== null && !same(tie, e)) || (tie === null && focus !== null && !(dist.has(e.from) && dist.has(e.to)))
                  || (tie === null && focus === null && fewest !== null && !thin(e.from) && !thin(e.to))}
                x1={a.x} y1={a.y} x2={b.x} y2={b.y} />
              <line class="hit" data-edge={i} x1={a.x} y1={a.y} x2={b.x} y2={b.y}><title>{bySlug.get(e.from)?.name} → {bySlug.get(e.to)?.name}</title></line>
            {/if}
          {/each}
          {#if band && pos[band.from]}<line class="band" x1={pos[band.from].x} y1={pos[band.from].y} x2={band.at.x} y2={band.at.y} />{/if}
        </svg>
        {#each rows ?? [] as r (r.slug)}
          {@const p = pos[r.slug]}
          {#if p && onMap.has(r.slug)}
            {@const l = look(r)}
            <button class="node {weightClass(r.slug)}" class:spin={home?.spin === r.slug} class:wait={!!home?.spin && home.spin !== r.slug} class:dot={l.dot} class:few={thin(r.slug) && focus === null} class:liked={r.liked} class:excluded={r.excluded} class:disc={!r.added && !r.excluded} class:sel={r.slug === sel}
              class:dim={focus !== null ? !dist.has(r.slug) : fewest !== null && !thin(r.slug)}
              data-slug={r.slug} style="left:{p.x}px; top:{p.y}px; width:{l.w}px; height:{l.w}px{thin(r.slug) && focus === null ? `; outline-width:${2 * far}px; outline-offset:${3 * far}px` : ""}"
              aria-pressed={r.slug === sel} aria-label={t("{name}, familiarity {n} of 5", { name: r.name, n: r.familiarity }) + (r.liked ? `, ${t("liked")}` : "")}
              onkeydown={(e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); e.stopPropagation(); pick(sel === r.slug ? null : r.slug); } }}>
              {#if l.dot}<span class="pip"></span>
              {:else if r.cover}<img src={r.cover} alt="" loading="lazy" draggable="false" />{:else}<span class="mono initial">{r.name.slice(0, 1)}</span>{/if}
              {#if named(r, l.dot)}<span class="label mono" aria-hidden="true" style="font-size:{12 * far}px; margin-top:{7 * far}px">{r.name}</span>{/if}
            </button>
          {/if}
        {/each}
      </div>
      <div class="zoom" role="group" aria-label={t("zoom")} style="bottom: calc(var(--space-5) + {lift}px)">
        <button class="btn s" aria-label={t("zoom in")} onclick={() => zoomAt(width / 2, height / 2, 1.4)}>+</button>
        <button class="btn s" aria-label={t("zoom out")} onclick={() => zoomAt(width / 2, height / 2, 1 / 1.4)}>−</button>
        <button class="btn s" onclick={fit}>{t("whole map")}</button>
        {#if sure}
          <button class="btn s warn" onclick={() => { sure = false; load(true); }}>{t("rearrange: lose your placements")}</button>
          <button class="btn s" onclick={() => (sure = false)}>{t("keep them")}</button>
        {:else}
          <button class="btn s" title={t("place every artist again, by their ties")} onclick={() => (sure = true)}>{t("rearrange")}</button>
        {/if}
      </div>
      {#if linking && picked}<p class="hint small">{t("click the artist to tie {name} to — esc to cancel", { name: picked.name })}</p>{/if}
    </div>

    {#if !home}
    <aside aria-label={t("selected artist")} aria-live="polite">
      {#if tie}
        {@const tl = tie}
        {@const a = bySlug.get(tl.from)}
        {@const b = bySlug.get(tl.to)}
        <div class="col">
          <span class="small meta">{tl.mine ? t("your link — drawn or changed by you, never proposed") : t("a link of the shared catalog")}</span>
          <h2 class="mono"><button class="name" onclick={() => pick(tl.from)}>{a?.name ?? tl.from}</button>
            <span class="accent" aria-hidden="true">→</span> <button class="name" onclick={() => pick(tl.to)}>{b?.name ?? tl.to}</button></h2>
        </div>
        <div class="col facts">
          <span class="near"><span class="small meta">{t("how strong")}</span> <Gauge value={tl.proximity} kind={tl.mine ? "mine" : tl.kind === "audience" ? "aud" : "cat"} /> <span class="mono small">{t("{n} of 5", { n: tl.proximity })}</span></span>
          {#if howOf(tl)}<span><span class="small meta">{t("how")}</span> <b class="bright">{label(tl.kind)}</b></span>{/if}
          {#if tl.why.length}<span class="whys"><span class="small meta">{t("why")}</span> {#each tl.why as w}<span class="why small">{w}</span>{/each}</span>
          {:else if tl.note}<span><span class="small meta">{t("why")}</span> <span class="bright">{tl.note}</span></span>{/if}
          {#if tl.kind === "audience"}<span class="small meta">{t("what a service reports, not a similarity")}</span>{/if}
        </div>
        <div class="row">
          <button class="btn" onclick={() => { editing = { from: tl.from, to: tl.to }; }}>{tl.kind === "audience" ? t("confirm it") : t("change it")}</button>
          {#if tl.replaced}<button class="btn" title={t("forget your change")} onclick={() => backToShared(tl)}>{t("back to the shared catalog's")}</button>{/if}
          <button class="btn danger" title={t("for you only")} onclick={() => untie(tl)}>{t("remove it")}</button>
        </div>
        <div class="row">
          <button class="btn s" onclick={() => go({ name: "artist", slug: tl.from })}>{t("open {name}", { name: a?.name ?? tl.from })}</button>
          <button class="btn s" onclick={() => go({ name: "artist", slug: tl.to })}>{t("open {name}", { name: b?.name ?? tl.to })}</button>
        </div>
      {:else if !picked}
        <p class="meta">{t("pick an artist to see what it is tied to.")}</p>
      {:else}
        <div class="who">
          <Cover url={picked.cover} size={88} />
          <div class="col">
            <h2 class="mono">{picked.name}</h2>
            <span class="small meta">{picked.tags.slice(0, 3).join(" · ")}</span>
            <span class="small meta fam">
              <span class="segs" role="img" aria-label={t("familiarity {n} of 5", { n: picked.familiarity })}>{#each [1, 2, 3, 4, 5] as i}<span class="s" class:on={i <= picked.familiarity}></span>{/each}</span>
              {ago(picked.days)}</span>
          </div>
        </div>
        <div class="row">
          <button class="btn play" onclick={() => start(picked.slug)}>{t("start a journey")}</button>
          <button class="btn" onclick={() => go({ name: "artist", slug: picked.slug })}>{t("open the card")}</button>
          {#if !picked.added && !picked.excluded}
            <button class="btn s" title={t("to discover: add it to your forkstify")} onclick={() => add(picked)}>{t("add")}</button>
          {/if}
          <button class="btn s" class:danger={!picked.excluded} title={picked.excluded ? t("back in your forkstify: played, proposed, on the map") : t("out of your forkstify: never played nor proposed, off the map, the catalog and the search")}
            onclick={() => exclude(picked)}>{picked.excluded ? t("include again") : t("exclude")}</button>
        </div>
        <div class="col ties">
          <h3>{t("links")}</h3>
          {#each pickedTies as pt}
            <button class="nb" onclick={() => (tie = pt.edge)}>
              <span class="mono bright">{bySlug.get(pt.slug)?.name ?? pt.slug}{#if pt.edge.mine} <span class="yours small">{t("yours")}</span>{/if}</span>
              <span class="small meta">{t("strength {n}", { n: pt.edge.proximity })}{howOf(pt.edge) ? ` · ${label(pt.edge.kind)}` : ""}{pt.edge.why.length ? ` — ${pt.edge.why.join(" · ")}` : pt.edge.note ? ` — ${pt.edge.note}` : ""}</span>
            </button>
          {:else}
            <span class="small meta">{t("none inside your catalog yet")}</span>
          {/each}
        </div>
        {#if card && card.slug === picked.slug}
          {@const c = card}
          <div class="col ties">
            <h3 class="vec">{t("proposed")}</h3>
            <span class="small meta">{c.agent ? t("near in the vectors, or proposed by Claude, linked by nothing yet") : t("near in the vectors, linked by nothing yet")}</span>
            {#each c.proposed as p (p.slug)}
              <div class="prop">
                <button class="nb" onclick={() => (editing = { from: c.slug, to: p.slug, name: p.name, initial: { strength: p.proximity, how: p.kind, why: p.reason ? [p.reason] : [] } })}>
                  <span class="mono bright"><span class="ai small">claude</span> {p.name}</span>
                  <span class="small meta">{label(p.kind)} — {p.reason}</span>
                </button>
                <button class="lnk small" title={t("it will not be proposed again")} onclick={() => dismiss(p.slug)}>{t("dismiss")}</button>
              </div>
            {/each}
            {#each c.guessed as g (g.slug)}
              <div class="prop">
                <button class="nb" onclick={() => (editing = { from: c.slug, to: g.slug, name: g.name })}>
                  <span class="mono bright">{g.name}</span>
                  <span class="small meta">{why(g)}</span>
                </button>
                <button class="lnk small" title={t("it will not be guessed again")} onclick={() => dismiss(g.slug)}>{t("dismiss")}</button>
              </div>
            {:else}
              {#if !c.proposed.length}<span class="small meta">{t("nothing near that is not linked already")}</span>{/if}
            {/each}
            {#if c.asking}<span class="small meta asking">{t("Claude is looking for links — playback goes on")}</span>
            {:else if c.agent}<button class="btn s start" title={t("Claude Code reads your liked artists and proposes links — it uses your Claude account")} onclick={askClaude}>{c.proposed.length ? t("ask Claude again") : t("ask Claude")}</button>{/if}
            <span class="small meta">{t("click one to link it")}</span>
          </div>
        {/if}
        <button class="btn start" class:on={linking} aria-pressed={linking} onclick={() => (linking = !linking)}>
          <Icon name="plus" size={16} /> {linking ? t("now click the other artist") : t("link to another artist")}</button>
      {/if}
      <!-- always in sight (Joel, 2026-12-04): the gestures the map hides -->
      <div class="col gestures" aria-label={t("on the map")}>
        <h3 class="how">{t("on the map")}</h3>
        <dl>
          <dt>{t("drag")}</dt><dd>{t("move an artist, or the map")}</dd>
          <dt><kbd class="mono">ctrl</kbd> + {t("drag")}</dt><dd>{t("move an artist with everyone it is tied to")}{navigator.platform.startsWith("Mac") ? ` ${t("(cmd on a Mac)")}` : ""}</dd>
          <dt><kbd class="mono">shift</kbd> + {t("drag")}</dt><dd>{t("from one artist to another: link them")}</dd>
          <dt>{t("hover")}</dt><dd>{t("an artist and its ties, lit")}</dd>
          <dt>{t("click a line")}</dt><dd>{t("what ties the two")}</dd>
          <dt>{t("wheel")}</dt><dd>{t("zoom")}</dd>
          <dt><kbd class="mono">esc</kbd></dt><dd>{t("stop linking")}</dd>
        </dl>
      </div>
    </aside>
    {/if}
  </section>

  {#if editing}
    {@const from = bySlug.get(editing.from)!}
    {@const to = bySlug.get(editing.to) ?? { slug: editing.to, name: editing.name ?? editing.to }}
    {@const was = between(editing.from, editing.to)}
    <LinkEditor from={from.slug} fromName={from.name} {kinds} {words} target={{ slug: to.slug, name: to.name }}
      initial={editing.initial ?? (was ? { strength: was.proximity, how: howOf(was), why: was.why } : null)}
      onsubmit={written} oncancel={() => (editing = null)} />
  {/if}
</main>

<style>
  main { flex-grow: 1; display: flex; flex-direction: column; }
  .top { display: flex; flex-direction: column; gap: var(--space-8); padding: var(--space-9); }
  .title { display: flex; flex-wrap: wrap; align-items: baseline; gap: var(--space-5) var(--space-8); }
  h1 { margin: 0; font-size: var(--text-2xl); line-height: var(--leading-tight); color: var(--text-bright); }
  .grow { flex-grow: 1; }
  .acts { align-self: center; display: flex; align-items: center; gap: var(--space-8); }
  .btn.add { min-height: 32px; height: 32px; box-sizing: border-box; }
  .meta { color: var(--text-meta); }
  .bright { color: var(--text-bright); font-weight: 700; }
  .hidden { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  .tools { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-6) var(--space-8); }
  .group { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-3); }
  .in { width: 180px; height: 32px; box-sizing: border-box; padding: 0 var(--space-5); background: var(--surface-panel);
    color: var(--text-bright); border: 1px solid var(--text-dim); border-radius: 6px; font: inherit; }
  .btn.s { min-height: 32px; padding: 0 var(--space-5); font-size: var(--text-term); }
  .btn.on { border-color: var(--role-branch); background: var(--surface-raised); font-weight: 700; }
  .chk { display: inline-flex; align-items: center; gap: var(--space-3); min-height: 32px; padding: 0 var(--space-5); border: 1px solid var(--text-dim);
    border-radius: 6px; font-size: var(--text-term); color: var(--text-meta); }
  .chk:hover { background: var(--surface-raised); }
  .chk.on { color: var(--text-bright); border-color: var(--seg); background: var(--surface-raised); }
  .chk .box { width: 14px; height: 14px; box-sizing: border-box; border: 2px solid var(--seg); border-radius: 3px; }
  .chk.on .box { background: var(--seg); }
  .st-added { --seg: var(--role-catalog); }
  .st-disc { --seg: var(--role-vector); }
  .st-excl { --seg: var(--text-dim); }
  .btn.warn { border-color: var(--role-danger); color: var(--role-danger); }
  .legend { flex: 1 0 100%; display: flex; flex-wrap: wrap; justify-content: flex-end; align-items: center; gap: var(--space-3) var(--space-8); }
  .legend > span { display: inline-flex; align-items: center; gap: var(--space-3); }
  .line { width: 22px; border-top: 2px solid var(--role-catalog); }
  .ring { width: 10px; height: 10px; border-radius: 50%; border: 2px solid var(--role-playing); }
  .ring.disc { border: 2px dashed var(--role-vector); }
  .ring.excl { border: 0; background: var(--text-dim); }
  .panel { flex-grow: 1; box-sizing: border-box; display: flex; align-items: flex-start; gap: var(--space-9); padding: var(--space-9);
    border-top: var(--border-panel); background: var(--surface-panel); }
  .map { position: relative; flex: 1 1 0; min-width: 0; height: calc(100vh - var(--stick, 120px) - 120px); min-height: 480px;
    overflow: hidden; border: 1px solid var(--rule-color); border-radius: 8px; cursor: grab; touch-action: none; user-select: none; }
  .map.linking, .map.linking .node { cursor: crosshair; }
  .world { position: absolute; left: 0; top: 0; transform-origin: 0 0; }
  .edges { position: absolute; left: -20000px; top: -20000px; width: 40000px; height: 40000px; overflow: visible; pointer-events: none; }
  .edges line.hit { stroke: transparent; stroke-width: 12; opacity: 1; pointer-events: stroke; cursor: pointer; }
  .edges line.picked { stroke: var(--role-branch); }
  .edges line { stroke: var(--role-catalog); stroke-width: 1.5; opacity: .55; vector-effect: non-scaling-stroke; }
  .edges line.on { opacity: 1; stroke-width: 3; }
  .edges line.dim { opacity: .12; }
  .edges line.band { stroke: var(--role-branch); stroke-width: 2; stroke-dasharray: 4 3; opacity: 1; }
  .node { position: absolute; transform: translate(-50%, -50%); padding: 0; border: 0; border-radius: 50%; background: none;
    color: var(--text-bright); cursor: pointer; }
  .node img, .initial { display: flex; align-items: center; justify-content: center; width: 100%; height: 100%; border-radius: 50%;
    object-fit: cover; box-shadow: 0 0 0 3px var(--surface-panel); background: var(--surface-raised); pointer-events: none; }
  .node.liked img, .node.liked .initial { box-shadow: 0 0 0 2px var(--surface-panel), 0 0 0 4px var(--role-playing); }
  .node.excluded img, .node.excluded .initial { filter: grayscale(1); opacity: .5; }
  .node:hover img, .node:hover .initial { box-shadow: 0 0 0 2px var(--surface-panel), 0 0 0 4px var(--text-bright); }
  .node.sel img, .node.sel .initial { box-shadow: 0 0 0 2px var(--surface-panel), 0 0 0 6px var(--role-branch); }
  .node:focus-visible { outline: 2px solid var(--text-bright); outline-offset: 6px; }
  .node.dim { opacity: .15; }
  .node.dot .pip { display: block; width: 100%; height: 100%; border-radius: 50%; background: var(--text-meta); pointer-events: none; }
  .node.dot.liked .pip { background: var(--role-playing); }
  .node.dot.sel .pip { background: var(--role-branch); }
  .node.few { outline: 2px dashed var(--role-edit); outline-offset: 3px; border-radius: 50%; }
  .map.deep .node.dim { opacity: .05; }
  .map.deep .edges line.dim { opacity: .03; }
  .node.dim:hover { opacity: 1; }
  .label { position: absolute; top: 100%; left: 50%; transform: translateX(-50%); margin-top: 7px; padding: 0 4px; border-radius: 3px;
    background: var(--surface-panel); white-space: nowrap; font-size: 12px; line-height: 1.3; pointer-events: none; }
  .node.sel .label { font-weight: 700; }
  /* the three states (0053): to discover ringed in dashes, excluded greyed and struck */
  .node.disc:not(.dot)::after { content: ""; position: absolute; inset: -5px; border: 2px dashed var(--role-vector); border-radius: 50%; pointer-events: none; }
  .node.disc img, .node.disc .initial { opacity: .8; }
  .node.disc .label { color: var(--role-vector); }
  .node.dot.disc .pip { background: none; border: 2px dashed var(--role-vector); box-sizing: border-box; }
  .node.excluded .label { color: var(--text-meta); text-decoration: line-through; }
  .zoom { position: absolute; right: var(--space-5); bottom: var(--space-5); display: flex; flex-wrap: wrap; gap: var(--space-2); }
  .zoom .btn { background: var(--surface-panel); }
  .hint { position: absolute; left: var(--space-5); top: var(--space-5); margin: 0; padding: var(--space-2) var(--space-5);
    border-radius: 6px; background: var(--surface-raised); color: var(--text-bright); }
  aside { flex: none; width: 320px; display: flex; flex-direction: column; gap: var(--space-8); }
  aside p { margin: 0; }
  .who { display: flex; align-items: center; gap: var(--space-6); }
  .col { min-width: 0; display: flex; flex-direction: column; gap: var(--space-2); }
  h2 { margin: 0; font-size: var(--text-lg); color: var(--text-bright); }
  h3 { margin: 0; font-size: var(--text-term); font-weight: 700; color: var(--role-catalog); }
  .yours { font-family: inherit; font-weight: 400; padding: 0 var(--space-2); border: 1px solid var(--role-edit); border-radius: 4px; color: var(--role-edit); }
  .whys { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-2); }
  .why { padding: 0 var(--space-4); border-radius: 999px; background: color-mix(in oklab, var(--role-edit) 16%, transparent); color: var(--text-primary); }
  .fam { display: flex; align-items: center; gap: var(--space-5); }
  .segs { display: inline-flex; gap: 2px; }
  .segs .s { display: block; width: 5px; height: 10px; border-radius: 1px; background: var(--text-dim); }
  .segs .on { background: var(--role-catalog); }
  .row { display: flex; flex-wrap: wrap; gap: var(--space-3); }
  .play { border-color: var(--role-playing); color: var(--role-playing); font-weight: 700; }
  .ties { gap: var(--space-3); }
  .nb { display: flex; flex-direction: column; align-items: flex-start; width: 100%; min-height: 44px; justify-content: center;
    padding: var(--space-2) var(--space-5); border-radius: 6px; text-align: left; }
  .nb:hover { background: var(--surface-raised); }
  .start { align-self: flex-start; }
  h3.vec { color: var(--role-vector); }
  .prop { display: flex; align-items: center; gap: var(--space-3); }
  .prop .nb { flex: 1; min-width: 0; }
  .ai { color: var(--role-vector); }
  .asking { font-style: italic; }
  .lnk { color: var(--text-bright); text-decoration: underline; text-underline-offset: 3px; text-decoration-color: var(--text-dim); }
  .gestures { margin-top: var(--space-6); padding-top: var(--space-6); border-top: 1px solid var(--rule-color); }
  h3.how { color: var(--text-bright); }
  dl { margin: 0; display: grid; grid-template-columns: auto 1fr; gap: var(--space-2) var(--space-5); font-size: var(--text-term); }
  dt { white-space: nowrap; color: var(--text-bright); }
  dd { margin: 0; color: var(--text-meta); }
  kbd { padding: 0 var(--space-2); border: 1px solid var(--text-dim); border-radius: 4px; }
  .accent { color: var(--role-branch); }
  .name:hover { opacity: .5; }
  .facts { gap: var(--space-3); }
  .near { display: inline-flex; align-items: center; gap: var(--space-3); }
  .danger { border-color: var(--role-danger); color: var(--role-danger); }
  /* the home's map (0061): the map alone, faded by the draw's weights */
  /* a row's item on the home: it takes the width left beside the panel */
  main.home { flex: 1 1 0; min-width: 0; }
  .home .panel { padding: 0; border: 0; background: none; }
  .home .map { height: 620px; min-height: 0; }
  .node.w1 { opacity: .35; }
  .node.w2 { opacity: .65; }
  .node.w1:hover, .node.w1:focus-visible, .node.w2:hover, .node.w2:focus-visible { opacity: 1; }
  .node.wait { opacity: .55; }
  .world.glide { transition: transform 260ms ease-out; }
  .node.spin { z-index: 2; }
  .node.spin img, .node.spin .initial { box-shadow: 0 0 0 2px var(--surface-panel), 0 0 0 7px var(--text-bright); }
  .node.spin .label { font-weight: 700; }
  @media (prefers-reduced-motion: reduce) { .node.wait { opacity: 1; } }
</style>

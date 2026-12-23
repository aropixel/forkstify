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
  import type { State } from "../lib/bindings/State";
  import type { Kind } from "../lib/bindings/Kind";
  import Cover from "./Cover.svelte";
  import Gauge from "./Gauge.svelte";
  import Icon from "./Icon.svelte";
  import { initials } from "../lib/placeholder";
  import LinkEditor, { type Written } from "./LinkEditor.svelte";


  /** The home's map: each artist's weight in a draw, and the one the
   * wheel is passing over. */
  type HomeMap = { weights: Record<string, number>; spin: string | null; hint?: string };
  /** `playing`: the artist on air, lit as the boards light it (Signal 4). */
  /** `journey`: the session's state, drawn on the map (Signal 4): the
   * artists played, what is queued, the branches on offer. */
  let { home = null, sel = $bindable(null), playing = null, journey = null }:
    { home?: HomeMap | null; sel?: string | null; playing?: string | null; journey?: State | null } = $props();

  let rows = $state<CatalogRow[] | null>(null);
  let edges = $state<Edge[]>([]);
  let kinds = $state<Kind[]>([]);
  let pos = $state<Record<string, Point>>({});
  let view = $state({ x: 0, y: 0, k: 1 });
  /** The zoom alone: what every node reads, so a pan (x, y) re-renders none of them. */
  const zoom = $derived(view.k);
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
  /** The line under the pointer: its kind shows on it. */
  let hovEdge = $state<number | null>(null);
  /** The legend and the gestures, folded behind "?" (Signal 4). */
  let legend = $state(false);
  /** Every link drawn, or only those of the artist under the pointer
   * or picked (the default: a lighter map, Joel 2026-12-19). */
  type Links = "hidden" | "all" | "shared" | "yours" | "patches";
  let links = $state<Links>("hidden");
  /** Which group of the filter bar is unrolled sideways, if any. */
  let unrolled = $state<"links" | "few" | null>(null);
  const LINKS: { k: Links; label: string; tip: string }[] = [
    { k: "hidden", label: "hidden", tip: "none drawn until an artist is clicked" },
    { k: "all", label: "all", tip: "every link drawn" },
    { k: "shared", label: "shared", tip: "the shared catalog's links" },
    { k: "yours", label: "yours", tip: "the links you drew or changed" },
    { k: "patches", label: "patches", tip: "the links of the patches you applied" },
  ];
  const kindOf = (e: Edge): Links => (e.mine ? "yours" : e.patch ? "patches" : "shared");
  /** Whether a line is drawn: always, or tied to what the eye is on. */
  const drawnLine = (e: Edge) => links === "all" || (links !== "hidden" && kindOf(e) === links) || same(tie, e) || (!!sel && (e.from === sel || e.to === sel))
    || (!!linking && !!sel && (e.from === sel || e.to === sel));
  /** The journey drawn on the map: on by default while something plays. */
  let trail = $state(true);

  // --- the journey on the map (Signal 4): a gradient line through the
  // last artists played, then what is queued, then the branches on offer
  // in dotted lines, numbered as on the listening screen
  /** How many artists of the journey's past the line goes back over. */
  const TRAIL = 10;
  /** The artists played, in order, each once in a row, the last TRAIL. */
  const played = $derived.by(() => {
    if (!journey) return [];
    const out: string[] = [];
    for (const stop of [...journey.past, ...(journey.current ? [journey.current] : [])])
      if (stop.slug && out[out.length - 1] !== stop.slug) out.push(stop.slug);
    return out.slice(-TRAIL);
  });
  /** What is queued, from what plays. */
  const queued = $derived.by(() => {
    if (!journey) return [];
    const out: string[] = played.length ? [played[played.length - 1]] : [];
    for (const stop of journey.queue) if (stop.slug && out[out.length - 1] !== stop.slug) out.push(stop.slug);
    return out.length > 1 ? out : [];
  });
  /** Each branch on offer, from the end of what is queued. */
  const offered = $derived.by(() => {
    if (!journey || journey.journey.by_album) return [];
    const from = queued[queued.length - 1] ?? played[played.length - 1];
    if (!from) return [];
    return journey.branches.map((b) => [from, ...b.artists.filter((a, i, all) => a !== from && all.indexOf(a) === i)]);
  });
  /** The journey's artists: never left off the map (nor folded, to come). */
  const inJourney = $derived(new Set(trail ? [...played, ...queued, ...offered.flat()] : []));
  const showTrail = $derived(trail && !home && played.length > 0);
  const MINT = [61, 242, 176], VIOLET = [167, 139, 255];
  const mix = (f: number) => `rgb(${MINT.map((c, i) => Math.round(c + (VIOLET[i] - c) * f)).join(",")})`;
  /** A bent line from a to b, so the journey never reads as a link. */
  const BEND = 0.28;
  const control = (a: Point, b: Point, side: number) => ({ x: (a.x + b.x) / 2 - (b.y - a.y) * BEND * side, y: (a.y + b.y) / 2 + (b.x - a.x) * BEND * side });
  function bend(a: Point, b: Point, side = 1) {
    const c = control(a, b, side);
    return `M${a.x},${a.y} Q${c.x},${c.y} ${b.x},${b.y}`;
  }
  /** Where a branch's number sits: on its first step's curve, halfway. */
  function badge(a: Point, b: Point) {
    const c = control(a, b, -1);
    return { x: (a.x + 2 * c.x + b.x) / 4, y: (a.y + 2 * c.y + b.y) / 4 };
  }
  const takeBranch = (i: number) => send({ Fork: { branch: i + 1, when: "EndOfBranch" } });
  /** "few links": the map stands out the artists with at most this many links. */
  let fewest = $state<number | null>(null);
  /** Which of an artist's three states (0053) are on the map: the added
   * ones by default; to discover and excluded (0052) on demand. */
  type Standing = "added" | "to discover" | "excluded" | "beyond";
  let standings = $state<Record<Standing, boolean>>({ "added": true, "to discover": false, "excluded": false, "beyond": false });
  const standingOf = (r: CatalogRow): Standing => (r.excluded ? "excluded" : r.added ? "added" : r.beyond ? "beyond" : "to discover");

  // `audience` is what a service reports, not a similarity (0026): the
  // map leaves it out, as the vectors do
  // and the excluded artists are out of it, their ties with them, unless asked
  const out = $derived(new Set(standings["excluded"] ? [] : (rows ?? []).filter((r) => r.excluded).map((r) => r.slug)));
  // the states asked for; the one picked always; and while connecting,
  // the artists to discover too, to be tied to
  const kept = $derived((rows ?? []).filter((r) => !out.has(r.slug)
    && (standings[standingOf(r)] || r.slug === sel || inJourney.has(r.slug) || (linking && standingOf(r) === "to discover"))));
  const counts = $derived.by(() => {
    const n: Record<Standing, number> = { "added": 0, "to discover": 0, "excluded": 0, "beyond": 0 };
    for (const r of rows ?? []) n[standingOf(r)]++;
    return n;
  });
  const STANDINGS: { k: Standing; c: string; tip: string }[] = [
    { k: "added", c: "st-added", tip: "in your forkstify: your library, a like, a card you made, or added" },
    { k: "to discover", c: "st-disc", tip: "the catalog's cards you have not decided on yet" },
    { k: "excluded", c: "st-excl", tip: "out of your forkstify — off the map unless this is on" },
  ];
  /** "show everything": every artist of my forkstify on the map again. */
  const hiding = $derived(!standings["to discover"] || least > 0 || fewest !== null);
  function everything() {
    standings = { ...standings, "added": true, "to discover": true };
    least = 0;
    fewest = null;
    keepFilters();
    requestAnimationFrame(fit);
  }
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
  const onMap = $derived(new Set(kept.filter((r) => ((tiedAtAll.has(r.slug) || fewest !== null) && (r.familiarity >= least || r.slug === sel)) || inJourney.has(r.slug)).map((r) => r.slug)));
  /** The lines drawn: between two artists on the map. */
  const lines = $derived(drawn.filter((e) => onMap.has(e.from) && onMap.has(e.to)));
  const adj = $derived.by(() => {
    const m = new Map<string, string[]>();
    for (const e of lines) { (m.get(e.from) ?? m.set(e.from, []).get(e.from)!).push(e.to); (m.get(e.to) ?? m.set(e.to, []).get(e.to)!).push(e.from); }
    return m;
  });
  /** The artists drawn. (The counted bubbles were tried, then dropped: Joel, 2026-12-19.) */
  const shown = $derived(onMap);
  // the artist clicked lights its ties; hovering only names (Joel, 2026-12-19)
  const focus = $derived(sel && onMap.has(sel) ? sel : null);
  /** How many steps each artist around the focus (the artist picked) is. */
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

  /** Five sizes, as the boards draw them (Signal 4): rare, now and
   * then, regular, often, all the time. */
  const SIZES = [28, 28, 38, 48, 64, 88];
  const size = (fam: number) => SIZES[Math.max(0, Math.min(5, fam))];
  /** From 48 up the cover shows; below, the initials. */
  const COVER = 48;
  /** Far away, an artist is a dot; the most familiar, the one picked and
   * those around it keep their cover, never smaller than this on screen. */
  const LEAST = 24;
  /** The home's map, lighter (board "Home, lighter: the map first", Joel,
   * 2026-12-19): a handful of artists drawn and named — the most familiar,
   * the likeliest at this comfort — every other one a dot. */
  const HOME_NAMED = 8;
  const homeNamed = $derived.by(() => {
    if (!home || !rows) return new Set<string>();
    const w = home.weights;
    const best = rows.filter((r) => !r.excluded && w[r.slug] !== undefined)
      .sort((a, b) => b.familiarity - a.familiarity || (w[b.slug] ?? 0) - (w[a.slug] ?? 0) || a.name.localeCompare(b.name))
      .slice(0, HOME_NAMED).map((r) => r.slug);
    return new Set(best);
  });
  /** The home's map, zoomed in: a dot opens into its artist, cover and
   * name, once its nearest neighbour is this far on screen — room for the
   * name —, and closes again when the map zooms out (Joel, 2026-12-22). */
  const ROOM = 110;
  /** Each artist's nearest neighbour on the home's map, in map units. */
  const nearest = $derived.by(() => {
    const m = new Map<string, number>();
    if (!home) return m;
    const ps = [...shown].flatMap((s) => (pos[s] ? [[s, pos[s]] as const] : []));
    for (const [s, p] of ps) {
      let d = Infinity;
      for (const [o, q] of ps) if (o !== s) d = Math.min(d, Math.hypot(p.x - q.x, p.y - q.y));
      m.set(s, d);
    }
    return m;
  });
  function look(r: CatalogRow): { w: number; dot: boolean } {
    if (home) {
      if (homeNamed.has(r.slug) || r.slug === sel || r.slug === home.spin || r.slug === playing) return { w: 48 / zoom, dot: false };
      // the artist clicked names its ties: its lines lead somewhere (Joel, 2026-12-20)
      if (dist.get(r.slug) === 1) return { w: 32 / zoom, dot: false };
      if ((nearest.get(r.slug) ?? Infinity) * zoom >= ROOM) return { w: 32 / zoom, dot: false };
      return { w: (r.familiarity >= 3 ? 11 : 7) / zoom, dot: true };
    }
    const w = size(r.familiarity);
    if (w * zoom >= LEAST) return { w, dot: false };
    if (r.slug === sel || r.slug === playing || (showTrail && inJourney.has(r.slug)) || dist.has(r.slug) || r.familiarity >= 4 || thin(r.slug)) return { w: LEAST / zoom, dot: false };
    return { w: Math.min(w, Math.max(w * 0.35, 7 / zoom)), dot: true };
  }
  const save = () => localStorage.setItem(key, JSON.stringify(Object.fromEntries(Object.entries(pos).map(([s, p]) => [s, [Math.round(p.x), Math.round(p.y)]]))));

  async function load(placeAll = false) {
    const [catalog, ties] = await Promise.all([ask("Catalog"), ask("Connections")]);
    if (typeof catalog !== "object" || !("Catalog" in catalog) || typeof ties !== "object" || !("Connections" in ties)) return;
    edges = ties.Connections.edges;
    kinds = ties.Connections.kinds;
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
  const keepFilters = () => localStorage.setItem(`${key}.filters`, JSON.stringify({ steps, least, fewest, standings, trail, links }));
  onMount(() => {
    profileName().then((p) => {
      key = `forkstify.map.${p}`;
      // the home's map keeps the places, not the map screen's filters
      if (home) { load(); return; }
      const f = JSON.parse(localStorage.getItem(`${key}.filters`) ?? "{}");
      if ([1, 2, 3].includes(f.steps)) steps = f.steps;
      if (typeof f.least === "number" && f.least >= 0 && f.least <= 5) least = f.least;
      if (typeof f.fewest === "number" && f.fewest >= 0 && f.fewest <= 5) fewest = f.fewest;
      if (typeof f.trail === "boolean") trail = f.trail;
      if (LINKS.some((o) => o.k === f.links)) links = f.links;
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
    const k = Math.min(4, Math.max(0.08, zoom * factor));
    view = { k, x: mx - (mx - view.x) * (k / zoom), y: my - (my - view.y) * (k / zoom) };
  }
  function fit() { fitTo([...shown], 2); }
  /** The home's map, opened: centred on the artists it names — not the
   * middle of the whole map, often empty — three zoom steps closer than
   * the whole map (Joel, 2026-12-19). */
  function openHome() {
    const ps = [...homeNamed].map((s) => pos[s]).filter(Boolean);
    if (!ps.length) return;
    const k = Math.min(4, zoom * 1.4 ** 3);
    const cx = ps.reduce((a, p) => a + p.x, 0) / ps.length, cy = ps.reduce((a, p) => a + p.y, 0) / ps.length;
    view = { k, x: width / 2 - cx * k, y: height / 2 - cy * k };
  }
  /** `most`: how close it may come. */
  function fitTo(slugs: string[], most = 4, more: Point[] = []) {
    const ps = [...slugs.filter((s) => pos[s]).map((s) => pos[s]), ...more];
    if (!ps.length || !width || !height) return;
    const xs = ps.map((p) => p.x), ys = ps.map((p) => p.y);
    const [x0, x1, y0, y1] = [Math.min(...xs) - 60, Math.max(...xs) + 60, Math.min(...ys) - 60, Math.max(...ys) + 60];
    // the home's map keeps its search, hint and zoom clear of the artists
    const [px, py] = home ? [40, 70] : [0, 0];
    const k = Math.min(most, Math.min(Math.max(1, width - 2 * px) / (x1 - x0), Math.max(1, height - 2 * py) / (y1 - y0)));
    view = { k, x: (width - (x1 + x0) * k) / 2, y: (height - (y1 + y0) * k) / 2 };
  }
  function centre(slug: string, close = 1) {
    const p = pos[slug];
    if (!p) return;
    const k = Math.max(zoom, close);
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
    const sx = p.x * zoom + view.x, sy = p.y * zoom + view.y;
    return sx > 0 && sy > 0 && sx < width && sy < height;
  };
  function onWheel(e: WheelEvent) {
    // the home's map zooms by its buttons only: the wheel and the
    // trackpad scroll the page; a pinch (ctrl + wheel) zooms nothing
    if (home) { if (e.ctrlKey) e.preventDefault(); return; }
    e.preventDefault();
    const r = box!.getBoundingClientRect();
    wheel.x = e.clientX - r.left;
    wheel.y = e.clientY - r.top;
    wheel.f *= Math.exp(-e.deltaY * 0.0015);
    // a trackpad sends dozens of wheel events a second: one zoom per frame
    if (!wheel.on) {
      wheel.on = true;
      requestAnimationFrame(() => { zoomAt(wheel.x, wheel.y, wheel.f); wheel.f = 1; wheel.on = false; });
    }
  }
  const wheel = { x: 0, y: 0, f: 1, on: false };
  function findIt(e: SubmitEvent) {
    e.preventDefault();
    const q = fold(find.trim());
    if (!q || !rows) return;
    const hit = rows.find((r) => fold(r.name) === q) ?? rows.find((r) => fold(r.name).includes(q));
    if (hit && home) { sel = hit.slug; requestAnimationFrame(() => centre(hit.slug)); return; }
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
    return { x: (e.clientX - r.left - view.x) / zoom, y: (e.clientY - r.top - view.y) / zoom };
  };
  const under = (e: PointerEvent) => (document.elementFromPoint(e.clientX, e.clientY)?.closest("[data-slug]") as HTMLElement | null)?.dataset.slug ?? null;

  function down(e: PointerEvent) {
    if (e.button !== 0) return;
    // the buttons laid over the map keep their click: a capture would take
    // it from them, and the map would read a click in the void
    if ((e.target as Element).closest(".zoom, .find, .help, .tip, .bnum")) return;
    const slug = (e.target as HTMLElement).closest("[data-slug]")?.getAttribute("data-slug") ?? null;
    const line = (e.target as Element).closest("[data-edge]")?.getAttribute("data-edge");
    const edge = !slug && line !== undefined && line !== null ? lines[Number(line)] ?? null : null;
    const p = slug ? pos[slug] : null;
    const tied = slug && (e.ctrlKey || e.metaKey)
      ? [...new Set(lines.flatMap((t) => (t.from === slug ? [t.to] : t.to === slug ? [t.from] : [])))].filter((o) => o !== slug && pos[o])
      : [];
    const group = slug ? [slug, ...tied].map((s) => ({ slug: s, ox: pos[s].x, oy: pos[s].y })) : [];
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
    else if (press.slug) for (const g of press.group) pos[g.slug] = { x: g.ox + ddx / zoom, y: g.oy + ddy / zoom };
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
    return plural(Math.round(days / 365), "played {n} year ago", "played {n} years ago");
  }
  // a name shows when there is room for it, or when it matters
  const named = (r: CatalogRow, dot: boolean) => !dot && (home !== null || r.slug === sel || r.slug === playing || (showTrail && inJourney.has(r.slug)) || dist.has(r.slug)
    || size(r.familiarity) * zoom >= 60 || (!focus && r.familiarity >= 5) || (!focus && fewNamed && thin(r.slug)));
  /** The artists "few links" stands out are named, while they are not too many. */
  const fewNamed = $derived(fewest !== null && countAt(fewest) <= 60);
  /** The label keeps a readable size when the map is far; on the home's
   * map, whose artists keep their size on screen, it keeps its own too. */
  const far = $derived(home ? 1 / zoom : 1 / Math.min(1, zoom));

  // the line under the pointer says its kind; an artist's ties show on a
  // click only, never on hover (Joel, 2026-12-19)
  function over(e: PointerEvent) {
    if (press) return;
    const slug = (e.target as Element).closest("[data-slug]")?.getAttribute("data-slug") ?? null;
    const line = (e.target as Element).closest("[data-edge]")?.getAttribute("data-edge");
    hovEdge = !slug && line != null ? Number(line) : null;
  }
  const leave = () => { hovEdge = null; };
  /** What a line says on itself, under the pointer or picked. */
  const edgeWord = (e: Edge) => (e.patch ? t("via the patch {name}", { name: e.patch }) : e.kind === "mine" ? t("your link") : label(e.kind));
  /** The line whose kind shows on it: the one clicked, else the one hovered. */
  const spoken = $derived(tie ? lines.find((e) => same(tie, e)) ?? null : hovEdge !== null ? lines[hovEdge] ?? null : null);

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
    if (rows && width && height && !fitted) {
      fitted = true;
      // the map opens on what plays, when something does (Signal 4)
      // the home's map opens closer: three steps of the zoom past the
      // whole map (Joel, 2026-12-19); "whole map" still shows it all
      requestAnimationFrame(() => { fit(); if (home) openHome(); else if (playing && onMap.has(playing)) centre(playing); });
    }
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
      <h1>{t("the map|title")}</h1>
      <span class="sub grow">{rows ? `${plural(kept.length, "{n} artist", "{n} artists")} · ${plural(drawn.length, "{n} link between them", "{n} links between them")}, ${t("{n} of them yours", { n: drawn.filter((e) => e.mine).length })}` : t("reading the cards…")}</span>
      <div class="acts">
        <button class="sg-btn" onclick={() => document.getElementById("q")?.focus()}><Icon name="plus" size={16} /> {t("add an artist")}</button>
      </div>
    </div>
    <div class="tools fb">
      <span class="fb-g" role="group" aria-label={t("which artists")}>
        {#each STANDINGS as o}
          <button class="sg-chip fb-c" class:in={standings[o.k]} aria-pressed={standings[o.k]} title={t(o.tip)}
            onclick={() => { standings = { ...standings, [o.k]: !standings[o.k] }; keepFilters(); }}><i class="fb-m {o.c}" aria-hidden="true"></i>{t(o.k)}{#if rows}<span class="fb-n">{counts[o.k]}</span>{/if}</button>
        {/each}
      </span>
      <span class="sep" aria-hidden="true"></span>
      <button class="sg-chip fx" class:set={links !== "hidden"} class:open={unrolled === "links"} aria-expanded={unrolled === "links"} aria-controls="fx-row"
        onclick={() => (unrolled = unrolled === "links" ? null : "links")}>{t("links")} <b>{t(LINKS.find((o) => o.k === links)!.label)}</b><Icon name="down" size={14} /></button>
      <span class="sep" aria-hidden="true"></span>
      <span class="fb-g" role="group" aria-label={t("around the artist picked")}><span class="fb-l">{t("around")}</span>
        <span class="stops">
          {#each [1, 2, 3] as n}
            {#if n > 1}<i aria-hidden="true"></i>{/if}
            <button class:on={steps === n} aria-pressed={steps === n} aria-label={plural(n, "{n} step", "{n} steps")} title={plural(n, "{n} step", "{n} steps")} onclick={() => { steps = n; keepFilters(); }}>{n}</button>
          {/each}
        </span>
      </span>
      <span class="sep" aria-hidden="true"></span>
      <span class="fb-g" role="group" aria-label={t("familiarity at least")}><span class="fb-l">{t("familiarity")}</span>
        <span class="sg-bar fb-bar">
          {#each [1, 2, 3, 4, 5] as n}
            <button class:on={least >= n} aria-pressed={least === n} aria-label={t("familiarity {n} or more", { n })} title={t("familiarity {n} or more", { n })}
              onclick={() => { least = least === n ? 0 : n; keepFilters(); }}></button>
          {/each}
        </span>
        <span class="fb-l">{least ? t("{n} and more", { n: least }) : t("all")}</span>
      </span>
      <span class="sep" aria-hidden="true"></span>
      <button class="sg-chip fx" class:set={fewest !== null} class:open={unrolled === "few"} aria-expanded={unrolled === "few"} aria-controls="fx-row"
        onclick={() => (unrolled = unrolled === "few" ? null : "few")}>{t("few links")} <b>{fewest === null ? t("off") : fewest === 0 ? t("none") : `≤ ${fewest}`}</b><Icon name="down" size={14} /></button>
      {#if journey && (journey.current || journey.past.length)}
        <span class="sep" aria-hidden="true"></span>
        <button class="sg-chip fb-c" class:in={trail} aria-pressed={trail} title={t("the artists played, what is queued and the branches on offer, drawn on the map")}
          onclick={() => { trail = !trail; keepFilters(); }}><span class="tl" aria-hidden="true"></span>{t("the journey")}</button>
      {/if}
      <span class="shown fb-l">{t("{n} of {m} artists shown", { n: shown.size, m: (rows ?? []).filter((r) => !r.excluded || standings["excluded"]).length })}
        {#if hiding}<button class="link" onclick={everything}>{t("show everything")}</button>{/if}</span>
      <!-- a folded group unrolls on a line of its own, under the bar -->
      {#if unrolled}
        <div class="fx-row" id="fx-row" role="group" aria-label={unrolled === "links" ? t("links") : t("few links")}>
          <span class="fx-l">{unrolled === "links" ? t("links") : t("few links")}</span>
          <span class="fx-opts">
            {#if unrolled === "links"}
              {#each LINKS as o}
                <button class="fx-o" class:on={links === o.k} aria-pressed={links === o.k} title={t(o.tip)} onclick={() => { links = o.k; keepFilters(); }}>
                  {#if o.k !== "hidden" && o.k !== "all"}<svg class="stroke {o.k}" viewBox="0 0 26 10" aria-hidden="true"><path d="M2 5H24" /></svg>{/if}{t(o.label)}</button>
              {/each}
            {:else}
              {#each [null, 0, 1, 2, 3, 5] as n}
                <button class="fx-o" class:on={fewest === n} aria-pressed={fewest === n}
                  title={n === null ? t("every artist alike") : n === 0 ? t("the artists with no link, brought onto the map") : plural(n, "the artists with {n} link or fewer", "the artists with {n} links or fewer")}
                  onclick={() => { fewest = n; keepFilters(); }}>{n === null ? t("off") : n === 0 ? t("none") : `≤ ${n}`}{n === null ? "" : ` · ${countAt(n)}`}</button>
              {/each}
            {/if}
          </span>
          <button class="fx-x" aria-label={unrolled === "links" ? t("fold links") : t("fold few links")} onclick={() => (unrolled = null)}><Icon name="close" size={14} /></button>
        </div>
      {/if}
    </div>
  </section>
  {/if}

  <section class="panel" aria-label={t("connections map")}>
    <div class="map" class:linking class:deep={focus !== null} bind:this={box} bind:clientWidth={width} bind:clientHeight={height}
      onwheel={onWheel} onpointerdown={down} onpointermove={move} onpointerup={up} onpointercancel={() => { press = null; band = null; }}
      onpointerover={over} onpointerleave={leave}
      role="application" aria-label={t("the map: drag to move, ctrl-drag to move an artist with its ties, wheel to zoom, shift-drag from one artist to another to link them")}>
      <div class="world" class:glide={gliding} style="transform: translate({view.x}px, {view.y}px) scale({zoom})">
        <!-- a box wide enough for any place, so a line can be clicked
             wherever it lies; the box itself lets clicks through -->
        <svg class="edges" viewBox="-20000 -20000 40000 40000" aria-hidden="true">
          {#each lines as e, i}
            {@const a = pos[e.from]}{@const b = pos[e.to]}
            {#if a && b && shown.has(e.from) && shown.has(e.to) && drawnLine(e)}
              <line class:mine={e.mine} class:patch={!!e.patch && !e.mine} style="stroke-width:{[1, 1.75, 2.5, 3.5, 5][Math.max(1, Math.min(5, e.proximity)) - 1]}" class:on={same(tie, e) || (focus !== null && (e.from === focus || e.to === focus))}
                class:picked={same(tie, e)} class:dim={(tie !== null && !same(tie, e)) || (tie === null && focus !== null && !(dist.has(e.from) && dist.has(e.to)))
                  || (tie === null && focus === null && fewest !== null && !thin(e.from) && !thin(e.to))}
                x1={a.x} y1={a.y} x2={b.x} y2={b.y} />
              <line class="hit" data-edge={i} x1={a.x} y1={a.y} x2={b.x} y2={b.y}><title>{bySlug.get(e.from)?.name} → {bySlug.get(e.to)?.name}</title></line>
            {/if}
          {/each}
          {#if showTrail}
            <!-- the journey: played (fading with age), queued, then the branches -->
            {#each played.slice(1) as slug, i}
              {@const a = pos[played[i]]}{@const b = pos[slug]}
              {#if a && b}
                <defs><linearGradient id="jt{i}" gradientUnits="userSpaceOnUse" x1={a.x} y1={a.y} x2={b.x} y2={b.y}>
                  <stop offset="0" stop-color={mix(i / Math.max(1, played.length - 1))} /><stop offset="1" stop-color={mix((i + 1) / Math.max(1, played.length - 1))} />
                </linearGradient></defs>
                <path class="trail" d={bend(a, b)} stroke="url(#jt{i})" style="opacity:{0.35 + 0.65 * ((i + 1) / Math.max(1, played.length - 1))}" />
              {/if}
            {/each}
            {#each queued.slice(1) as slug, i}
              {@const a = pos[queued[i]]}{@const b = pos[slug]}
              {#if a && b}<path class="trail queued" d={bend(a, b)} />{/if}
            {/each}
            {#each offered as path}
              {#each path.slice(1) as slug, i}
                {@const a = pos[path[i]]}{@const b = pos[slug]}
                {#if a && b}<path class="trail branch" d={bend(a, b, -1)} />{/if}
              {/each}
            {/each}
          {/if}
          {#if band && pos[band.from]}<line class="band" x1={pos[band.from].x} y1={pos[band.from].y} x2={band.at.x} y2={band.at.y} />{/if}
        </svg>
        {#if spoken && pos[spoken.from] && pos[spoken.to]}
          <!-- the line's kind, on it (Signal 4): under the pointer, or picked -->
          <span class="elabel" class:mine={spoken.mine} style="left:{(pos[spoken.from].x + pos[spoken.to].x) / 2}px; top:{(pos[spoken.from].y + pos[spoken.to].y) / 2}px; transform: translate(-50%, -50%) scale({1 / zoom})">{edgeWord(spoken)}</span>
        {/if}
        {#if showTrail}
          {#each offered as path, i}
            {@const a = pos[path[0]]}{@const b = pos[path[1]]}
            {#if a && b}
              {@const at = badge(a, b)}
              <button class="bnum" style="left:{at.x}px; top:{at.y}px; transform: translate(-50%, -50%) scale({1 / zoom})"
                aria-label={t("add branch {n} at the horizon", { n: i + 1 })} title={journey?.branches[i]?.label ?? ""} onclick={() => takeBranch(i)}>{i + 1}</button>
            {/if}
          {/each}
        {/if}
        {#each rows ?? [] as r (r.slug)}
          {@const p = pos[r.slug]}
          {#if p && shown.has(r.slug)}
            {@const l = look(r)}
            <button class="node {weightClass(r.slug)}" class:spin={home?.spin === r.slug} class:wait={!!home?.spin && home.spin !== r.slug} class:dot={l.dot} class:few={thin(r.slug) && focus === null} class:liked={r.liked} class:now={r.slug === playing} class:excluded={r.excluded} class:disc={!r.added && !r.excluded} class:sel={r.slug === sel}
              class:dim={focus !== null ? !dist.has(r.slug) : fewest !== null && !thin(r.slug)}
              data-slug={r.slug} title={home && l.dot ? r.name : undefined} style="left:{p.x}px; top:{p.y}px; width:{l.w}px; height:{l.w}px{thin(r.slug) && focus === null ? `; outline-width:${2 * far}px; outline-offset:${3 * far}px` : ""}"
              aria-pressed={r.slug === sel} aria-label={t("{name}, familiarity {n} of 5", { name: r.name, n: r.familiarity }) + (r.liked ? `, ${t("liked")}` : "")}
              onkeydown={(e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); e.stopPropagation(); pick(sel === r.slug ? null : r.slug); } }}>
              {#if l.dot}<span class="pip"></span>
              {:else if r.cover && (home || size(r.familiarity) >= COVER || r.slug === sel || r.slug === playing)}<img src={r.cover} alt="" loading="lazy" draggable="false" />{:else}<span class="initial" style="font-size:{Math.max(10, Math.round(l.w * 0.3))}px">{initials(r.name).slice(0, 2)}</span>{/if}
              {#if named(r, l.dot)}<span class="label" aria-hidden="true" style="font-size:{12 * far}px; margin-top:{7 * far}px">{r.name}</span>{/if}
            </button>
          {/if}
        {/each}
      </div>
      <div class="zoom" role="group" aria-label={t("zoom")} style="bottom: calc(var(--space-5) + {lift}px)">
        <span class="pm glass">
          <button aria-label={t("zoom in")} onclick={() => zoomAt(width / 2, height / 2, 1.4)}>+</button>
          <button aria-label={t("zoom out")} onclick={() => zoomAt(width / 2, height / 2, 1 / 1.4)}>−</button>
        </span>
        <button class="sg-btn sg-btn-s glass" onclick={fit}>{t("whole map")}</button>
        {#if sure}
          <button class="sg-btn sg-btn-s sg-btn-danger glass" onclick={() => { sure = false; load(true); }}>{t("rearrange: lose your placements")}</button>
          <button class="sg-btn sg-btn-s glass" onclick={() => (sure = false)}>{t("keep them")}</button>
        {:else}
          <button class="sg-btn sg-btn-s glass" title={t("place every artist again, by their ties")} onclick={() => (sure = true)}>{t("rearrange")}</button>
        {/if}
      </div>
      <form class="sg-field sg-field-pill find glass" onsubmit={findIt}>
        <Icon name="search" size={18} stroke={1.8} />
        <label for="mq" class="hidden">{t("find an artist on the map")}</label>
        <input id="mq" type="search" placeholder={t("find an artist on the map")} bind:value={find} />
      </form>
      {#if home?.hint && !sel}<p class="tip small glass" style="bottom: calc(18px + {lift}px)">{home.hint}</p>{/if}
      {#if !home}
        <div class="help">
          <button class="sg-ico glass" aria-expanded={legend} aria-label={t("legend and gestures")} title={t("legend and gestures")} onclick={() => (legend = !legend)}>?</button>
          {#if legend}
            <div class="legend glass small">
              <h3>{t("legend")}</h3>
              <span><span class="line cat" aria-hidden="true"></span>{t("link, from the shared catalog")}</span>
              <span><span class="line mine" aria-hidden="true"></span>{t("yours")}</span>
              <span><span class="line patch" aria-hidden="true"></span>{t("from a patch")}</span>
              <span class="meta">{t("thicker = closer")}</span>
              <span><span class="ring" aria-hidden="true"></span>{t("liked")}</span>
              <span><span class="ring disc" aria-hidden="true"></span>{t("to discover")}</span>
              <span><span class="ring excl" aria-hidden="true"></span>{t("excluded")}</span>
              <span><span class="ring now" aria-hidden="true"></span>{t("playing now")}</span>
              <span><span class="line trailk" aria-hidden="true"></span>{t("the journey you took")}</span>
              <span><span class="line branchk" aria-hidden="true"></span>{t("the branches on offer, numbered")}</span>
              <span class="meta">{t("bigger = more familiar")}</span>
              <h3>{t("on the map")}</h3>
              <dl>
                <dt>{t("drag")}</dt><dd>{t("move an artist, or the map")}</dd>
                <dt><kbd class="sg-key">ctrl</kbd> + {t("drag")}</dt><dd>{t("move an artist with everyone it is tied to")}{navigator.platform.startsWith("Mac") ? ` ${t("(cmd on a Mac)")}` : ""}</dd>
                <dt><kbd class="sg-key">shift</kbd> + {t("drag")}</dt><dd>{t("from one artist to another: link them")}</dd>
                <dt>{t("click an artist")}</dt><dd>{t("its ties, drawn and lit")}</dd>
                <dt>{t("click a line")}</dt><dd>{t("what ties the two")}</dd>
                <dt>{t("wheel")}</dt><dd>{t("zoom")}</dd>
                <dt><kbd class="sg-key">esc</kbd></dt><dd>{t("stop linking")}</dd>
              </dl>
            </div>
          {/if}
        </div>
        {#if !linking}<p class="tip small glass" style="bottom: calc(18px + {lift}px)">{t("drag to move · scroll to zoom · click an artist to see its ties")}</p>{/if}
      {/if}
      {#if linking && picked}<p class="hint small glass">{t("click the artist to tie {name} to — esc to cancel", { name: picked.name })}</p>{/if}
    </div>

    {#if !home}
    <aside class="side" aria-label={t("selected artist")} aria-live="polite">
      {#if tie}
        {@const tl = tie}
        {@const a = bySlug.get(tl.from)}
        {@const b = bySlug.get(tl.to)}
        <div class="col">
          <span class="small meta">{tl.mine ? t("your link — drawn or changed by you, never proposed") : t("a link of the shared catalog")}</span>
          <h2><button class="name" onclick={() => pick(tl.from)}>{a?.name ?? tl.from}</button>
            <span class="accent" aria-hidden="true">→</span> <button class="name" onclick={() => pick(tl.to)}>{b?.name ?? tl.to}</button></h2>
        </div>
        <div class="col facts">
          <span class="near"><span class="small meta">{t("how strong")}</span> <Gauge value={tl.proximity} kind={tl.mine ? "mine" : tl.kind === "audience" ? "aud" : "cat"} /> <span class="small tn">{t("{n} of 5", { n: tl.proximity })}</span></span>
          {#if howOf(tl)}<span><span class="small meta">{t("how")}</span> <b class="bright">{label(tl.kind)}</b></span>{/if}
          {#if tl.why.length}<span class="whys"><span class="small meta">{t("why")}</span> {#each tl.why as w}<span class="sg-chip sg-chip-yours">{w}</span>{/each}</span>
          {:else if tl.note}<span><span class="small meta">{t("why")}</span> <span class="bright">{tl.note}</span></span>{/if}
          {#if tl.kind === "audience"}<span class="small meta">{t("what a service reports, not a similarity")}</span>{/if}
        </div>
        <div class="row">
          <button class="sg-btn sg-btn-s" onclick={() => { editing = { from: tl.from, to: tl.to }; }}>{tl.kind === "audience" ? t("confirm it") : t("change it")}</button>
          {#if tl.replaced}<button class="sg-btn sg-btn-s" title={t("forget your change")} onclick={() => backToShared(tl)}>{t("back to the shared catalog's")}</button>{/if}
          <button class="sg-btn sg-btn-s sg-btn-danger" title={t("for you only")} onclick={() => untie(tl)}>{t("remove it")}</button>
        </div>
        <div class="row">
          <button class="sg-btn sg-btn-s sg-btn-quiet" onclick={() => go({ name: "artist", slug: tl.from })}>{t("open {name}", { name: a?.name ?? tl.from })}</button>
          <button class="sg-btn sg-btn-s sg-btn-quiet" onclick={() => go({ name: "artist", slug: tl.to })}>{t("open {name}", { name: b?.name ?? tl.to })}</button>
        </div>
      {:else if !picked}
        <p class="meta">{t("pick an artist to see what it is tied to.")}</p>
      {:else}
        <div class="who">
          <Cover url={picked.cover} name={picked.name} size={64} round />
          <div class="col">
            <h2>{picked.name}</h2>
            <span class="small meta">{picked.tags.slice(0, 3).join(" · ")}</span>
            <span class="small meta fam">
              <span class="segs" role="img" aria-label={t("familiarity {n} of 5", { n: picked.familiarity })} title={t("familiarity {n} of 5", { n: picked.familiarity })}>{#each [1, 2, 3, 4, 5] as i}<span class="s" class:on={i <= picked.familiarity}></span>{/each}</span>
              {ago(picked.days)}</span>
          </div>
        </div>
        <div class="row">
          <button class="sg-btn sg-btn-s sg-btn-go" onclick={() => start(picked.slug)}>{t("start a journey")}</button>
          <button class="sg-btn sg-btn-s" onclick={() => go({ name: "artist", slug: picked.slug })}>{t("open the card")}</button>
          {#if onMap.has(picked.slug)}<button class="sg-btn sg-btn-s" title={t("bring it to the middle of the map, closer")} onclick={() => centre(picked.slug, 1.5)}>{t("centre here")}</button>{/if}
          {#if !picked.added && !picked.excluded}
            <button class="sg-btn sg-btn-s" title={t("to discover: add it to your forkstify")} onclick={() => add(picked)}>{t("add")}</button>
          {/if}
          <button class="sg-btn sg-btn-s" class:sg-btn-danger={!picked.excluded} title={picked.excluded ? t("back in your forkstify: played, proposed, on the map") : t("out of your forkstify: never played nor proposed, off the map, the catalog and the search")}
            onclick={() => exclude(picked)}>{picked.excluded ? t("include again") : t("exclude")}</button>
        </div>
        <div class="col ties">
          <h3>{t("links")}</h3>
          {#each pickedTies as pt}
            <button class="nb" onclick={() => (tie = pt.edge)}>
              <span class="sg-name nm">{bySlug.get(pt.slug)?.name ?? pt.slug}</span>
              <span class="small meta">{t("strength {n}", { n: pt.edge.proximity })}{howOf(pt.edge) ? ` · ${label(pt.edge.kind)}` : ""}{pt.edge.why.length ? ` — ${pt.edge.why.join(" · ")}` : pt.edge.note ? ` — ${pt.edge.note}` : ""}</span>
              <span class="end">{#if pt.edge.mine}<span class="sg-chip sg-chip-yours">{t("yours")}</span>{:else}<Gauge value={pt.edge.proximity} kind={pt.edge.kind === "audience" ? "aud" : "cat"} />{/if}</span>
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
                  <span class="sg-name nm"><span class="sg-chip sg-chip-branch ai">claude</span> {p.name}</span>
                  <span class="small meta">{label(p.kind)} — {p.reason}</span>
                </button>
                <button class="sg-btn sg-btn-s sg-btn-quiet" title={t("it will not be proposed again")} onclick={() => dismiss(p.slug)}>{t("dismiss")}</button>
              </div>
            {/each}
            {#each c.guessed as g (g.slug)}
              <div class="prop">
                <button class="nb" onclick={() => (editing = { from: c.slug, to: g.slug, name: g.name })}>
                  <span class="sg-name nm">{g.name}</span>
                  <span class="small meta">{why(g)}</span>
                </button>
                <button class="sg-btn sg-btn-s sg-btn-quiet" title={t("it will not be guessed again")} onclick={() => dismiss(g.slug)}>{t("dismiss")}</button>
              </div>
            {:else}
              {#if !c.proposed.length}<span class="small meta">{t("nothing near that is not linked already")}</span>{/if}
            {/each}
            {#if c.asking}<span class="small meta asking">{t("Claude is looking for links — playback goes on")}</span>
            {:else if c.agent}<button class="sg-btn sg-btn-s start" title={t("Claude Code reads your liked artists and proposes links — it uses your Claude account")} onclick={askClaude}>{c.proposed.length ? t("ask Claude again") : t("ask Claude")}</button>{/if}
            <span class="small meta">{t("click one to link it")}</span>
          </div>
        {/if}
        <button class="sg-btn start" class:linking aria-pressed={linking} onclick={() => (linking = !linking)}>
          <Icon name="plus" size={16} /> {linking ? t("now click the other artist") : t("link to another artist")}</button>
      {/if}
    </aside>
    {/if}
  </section>

  {#if editing}
    {@const from = bySlug.get(editing.from)!}
    {@const to = bySlug.get(editing.to) ?? { slug: editing.to, name: editing.name ?? editing.to, cover: null }}
    {@const was = between(editing.from, editing.to)}
    <LinkEditor from={from.slug} fromName={from.name} {kinds} target={{ slug: to.slug, name: to.name, cover: to.cover }}
      origin={was ? (was.mine ? "yours" : was.patch ? "patch" : "shared") : null}
      initial={editing.initial ?? (was ? { strength: was.proximity, how: howOf(was), why: was.why } : null)}
      onsubmit={written} oncancel={() => (editing = null)} />
  {/if}
</main>

<style>
  main { flex-grow: 1; display: flex; flex-direction: column; }
  .top { display: flex; flex-direction: column; gap: 18px; padding: 8px 48px 20px; }
  .title { display: flex; flex-wrap: wrap; align-items: flex-end; gap: 10px 16px; }
  h1 { margin: 0; font-family: var(--font-display); font-weight: 700; font-size: 48px; line-height: 1.05; letter-spacing: var(--track-tight); }
  .sub { color: var(--ink-quiet); padding-bottom: 6px; }
  .grow { flex-grow: 1; }
  .acts { display: flex; align-items: center; gap: 10px; }
  .find input { color: var(--ink); }
  .meta { color: var(--ink-quiet); }
  .bright { color: var(--ink); font-weight: 600; }
  .hidden { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  /* the filters: one glass bar; the bar doubles as a legend */
  .tools { display: flex; flex-wrap: wrap; align-items: center; gap: 10px 14px; padding: 12px 16px; border-radius: var(--radius);
    background: rgba(15, 18, 32, .82); border: 1px solid var(--line-strong); box-shadow: 0 14px 34px rgba(0, 0, 0, .45); }
  .sep { width: 1px; height: 22px; background: var(--line-strong); }
  .stops { display: inline-flex; align-items: center; gap: 4px; }
  .stops i { width: 10px; height: 1px; background: var(--line-strong); }
  .stops button { min-width: 28px; height: 28px; padding: 0 8px; border-radius: var(--radius-pill); border: 1px solid var(--line-strong);
    font-size: var(--size-label); color: var(--ink-quiet); }
  .stops button:hover { color: var(--ink); background: var(--veil-2); }
  .stops button.on { background: var(--ink); border-color: var(--ink); color: var(--bg); font-weight: 700; }
  .line { width: 30px; height: 0; border-top: 2.5px solid var(--role-catalog); border-radius: 2px; }
  .line.mine { border-top-color: var(--role-yours); }
  .ring { width: 10px; height: 10px; border-radius: 50%; border: 2px solid var(--role-playing); }
  .ring.disc { border: 2px dashed var(--role-comfort); }
  .ring.excl { border: 2px dashed var(--ink-faint); }

  .panel { flex-grow: 1; display: grid; grid-template-columns: minmax(0, 1fr) 340px; gap: 20px; align-items: start; padding: 0 48px 48px; }
  /* the map: a dotted ground in a rounded frame (Signal) */
  .map { position: relative; min-width: 0; height: calc(100vh - var(--stick, 120px) - 120px); min-height: 480px;
    overflow: hidden; border-radius: var(--radius-l); border: 1px solid var(--line); cursor: grab; touch-action: none; user-select: none;
    background: radial-gradient(circle, rgba(255, 255, 255, .07) 1px, transparent 1.5px) 0 0 / 28px 28px,
      radial-gradient(600px 320px at 50% 50%, rgba(61, 242, 176, .07), transparent 70%), rgba(8, 10, 18, .6); }
  .map.linking, .map.linking .node { cursor: crosshair; }
  .world { position: absolute; left: 0; top: 0; transform-origin: 0 0; }
  .edges { position: absolute; left: -20000px; top: -20000px; width: 40000px; height: 40000px; overflow: visible; pointer-events: none; }
  /* the stroke says who says so: shared solid blue, yours solid yellow;
     its thickness the closeness */
  .edges line { stroke: var(--role-catalog); stroke-linecap: round; opacity: .6; vector-effect: non-scaling-stroke;
    transition: opacity var(--dur) ease; }
  .edges line.mine { stroke: var(--role-yours); }
  .edges line.hit { stroke: transparent; stroke-width: 12px !important; opacity: 1; pointer-events: stroke; cursor: pointer; }
  .edges line.on { opacity: 1; filter: drop-shadow(0 0 6px currentColor); }
  .edges line.picked { stroke: var(--role-branch); opacity: 1; }
  .edges line.dim { opacity: .14; }
  .edges line.band { stroke: var(--role-branch); stroke-width: 2px; stroke-dasharray: 4 4; opacity: 1; }
  .node { position: absolute; z-index: 1; transform: translate(-50%, -50%); padding: 0; border: 0; border-radius: 50%; background: none;
    color: var(--ink); cursor: pointer; transition: opacity var(--dur) ease; }
  /* an artist: a round disc ringed in blue, kept off the lines by the ground */
  .node img, .initial { display: flex; align-items: center; justify-content: center; width: 100%; height: 100%; border-radius: 50%;
    object-fit: cover; border: 2.5px solid var(--role-catalog); box-shadow: 0 0 0 4px var(--bg);
    background: linear-gradient(135deg, #232846, #3B2F74); pointer-events: none;
    font-family: var(--font-display); font-weight: 700; color: var(--ink-quiet); transition: transform var(--dur) ease, box-shadow var(--dur) ease; }
  .node.liked img, .node.liked .initial { border-color: var(--role-playing); }
  .node.excluded img, .node.excluded .initial { filter: grayscale(1); opacity: .5; border-style: dashed; border-color: var(--ink-faint); }
  .node:hover img, .node:hover .initial { transform: scale(1.1); box-shadow: 0 0 0 4px var(--bg), 0 0 0 9px var(--veil-3); }
  .node.sel img, .node.sel .initial { box-shadow: 0 0 0 4px var(--bg), 0 0 0 6.5px var(--ink), 0 8px 26px rgba(238, 241, 255, .25); }
  .node:focus-visible { outline: none; box-shadow: none; }
  .node:focus-visible img, .node:focus-visible .initial { box-shadow: 0 0 0 4px var(--bg), 0 0 0 6px var(--role-branch), 0 0 0 10px var(--role-branch-tint); }
  .node.dim { opacity: .22; }
  .node.dot .pip { display: block; width: 100%; height: 100%; border-radius: 50%; background: var(--ink-faint); pointer-events: none; }
  .node.dot.liked .pip { background: var(--role-playing); }
  .node.dot.sel .pip { background: var(--ink); box-shadow: 0 0 0 3px var(--bg), 0 0 0 5px var(--ink); }
  .node.few { outline: 2px dashed var(--role-yours); outline-offset: 3px; border-radius: 50%; }
  .map.deep .node.dim { opacity: .06; }
  .map.deep .edges line.dim { opacity: .04; }
  .node.dim:hover { opacity: 1; }
  .label { position: absolute; top: 100%; left: 50%; transform: translateX(-50%); margin-top: 7px; white-space: nowrap;
    font-family: var(--font-display); font-weight: 600; font-size: 13px; line-height: 1.3; color: var(--ink);
    text-shadow: 0 1px 6px var(--bg), 0 0 2px var(--bg), 0 0 2px var(--bg); pointer-events: none; }
  .node.sel .label { font-weight: 700; }
  /* the three states (0053): to discover ringed in dashes, excluded greyed and struck */
  .node.disc img, .node.disc .initial { border-style: dashed; border-color: var(--role-comfort); }
  .node.disc .label { color: var(--role-comfort); }
  .node.dot.disc .pip { background: none; border: 2px dashed var(--role-comfort); }
  .node.excluded .label { color: var(--ink-quiet); text-decoration: line-through; }
  /* everything over the map floats on glass */
  .glass { background: rgba(15, 18, 32, .82); border: 1px solid var(--line-strong); box-shadow: 0 14px 34px rgba(0, 0, 0, .45); }
  .zoom { position: absolute; right: 18px; bottom: 18px; display: flex; flex-wrap: wrap; align-items: center; justify-content: flex-end; gap: 8px; }
  .pm { display: inline-flex; border-radius: 14px; overflow: hidden; }
  .pm button { display: flex; align-items: center; justify-content: center; width: 38px; height: 36px; font-size: 18px; color: var(--ink); }
  .pm button + button { border-left: 1px solid var(--line); }
  .pm button:hover { background: var(--veil-3); }
  .hint { position: absolute; left: 18px; top: 18px; margin: 0; padding: 6px 14px; border-radius: var(--radius-pill); color: var(--ink); }

  /* the artist picked, or the link: a glass panel beside the map */
  .side { display: flex; flex-direction: column; gap: 18px; padding: 22px; border-radius: var(--radius-l);
    background: var(--veil-1); border: 1px solid var(--line); min-width: 0; }
  .side p { margin: 0; }
  .who { display: flex; align-items: flex-start; gap: 14px; }
  .col { min-width: 0; display: flex; flex-direction: column; gap: 4px; }
  h2 { margin: 0; font-family: var(--font-display); font-weight: 700; font-size: 20px; letter-spacing: -.02em; color: var(--ink); }
  h3 { margin: 0; font-family: var(--font-display); font-weight: 600; font-size: var(--size-text); color: var(--ink); }
  .whys { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; }
  .fam { display: flex; align-items: center; gap: 8px; padding-top: 6px; }
  .segs { display: inline-flex; gap: 2px; }
  .segs .s { display: block; width: 5px; height: 12px; border-radius: 2px; background: var(--veil-3); }
  .segs .on { background: var(--role-playing); }
  .row { display: flex; flex-wrap: wrap; gap: 8px; }
  .ties { gap: 0; }
  .ties h3 { padding-bottom: 8px; }
  .nb { display: grid; grid-template-columns: minmax(0, 1fr) auto; grid-template-rows: auto auto; align-items: center; gap: 0 16px;
    width: 100%; padding: 10px 12px; border-radius: 12px; text-align: left; }
  .nb + .nb, .prop + .prop { border-top: 1px solid var(--line); }
  .nb:hover { background: var(--veil-2); border-top-color: transparent; }
  .nb .nm { grid-column: 1; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .nb .small { grid-column: 1; }
  .nb .end { grid-column: 2; grid-row: 1 / span 2; }
  .start { align-self: flex-start; }
  .start.linking { border-color: var(--role-branch); background: var(--role-branch-tint); color: var(--role-branch); }
  .prop { display: flex; align-items: center; gap: 8px; }
  .prop .nb { flex: 1; min-width: 0; }
  .ai { min-height: 20px; padding: 0 8px; margin-right: 4px; font-size: 11px; vertical-align: 1px; }
  .asking { font-style: italic; }
  .gestures { margin-top: 4px; padding-top: 18px; border-top: 1px solid var(--line); gap: 12px; }
  dl { margin: 0; display: grid; grid-template-columns: auto 1fr; gap: 10px 12px; font-size: var(--size-meta); }
  dt { white-space: nowrap; color: var(--ink); }
  dd { margin: 0; color: var(--ink-quiet); }
  .accent { color: var(--role-branch); }
  .name:hover { color: var(--role-catalog); }
  .facts { gap: 8px; }
  .near { display: inline-flex; align-items: center; gap: 8px; }
  /* the home's map (0061): the map alone, faded by the draw's weights,
     in the frame the home gives it */
  main.home { flex: 1 1 0; min-width: 0; }
  .home .panel { display: flex; padding: 0; }
  .home .map { flex: 1 1 0; height: 540px; min-height: 0; border: 0; border-radius: 0; background: none; }
  .node.w1 { opacity: .35; }
  .node.w2 { opacity: .65; }
  .node.w1:hover, .node.w1:focus-visible, .node.w2:hover, .node.w2:focus-visible { opacity: 1; }
  .node.wait { opacity: .55; }
  .world.glide { transition: transform 260ms ease-out; }
  /* the wheel passing over an artist: the journey's light on it */
  .node.spin { z-index: 2; }
  .node.spin img, .node.spin .initial { border-color: transparent; background-image: var(--grad-journey);
    box-shadow: 0 0 0 4px var(--bg), 0 0 0 12px var(--role-branch-tint), 0 10px 34px rgba(61, 242, 176, .4); color: var(--ink-on-light); }
  .node.spin .label { font-weight: 700; }
  @media (prefers-reduced-motion: reduce) { .node.wait { opacity: 1; } }
  @media (max-width: 1100px) {
    .top { padding: 8px 24px 16px; }
    .panel { grid-template-columns: minmax(0, 1fr); padding: 0 24px 24px; }
  }
  /* Signal 4: the playing artist in the journey's gradient, breathing */
  .node.now { z-index: 2; }
  .node.now img, .node.now .initial { border-color: transparent; background-image: var(--grad-journey); color: var(--ink-on-light);
    box-shadow: 0 0 0 4px var(--bg), 0 0 0 12px var(--role-branch-tint), 0 10px 34px rgba(61, 242, 176, .4); animation: breathe 2.4s ease-in-out infinite; }
  .node.now img { padding: 3px; background-clip: border-box; }
  @keyframes breathe { 50% { box-shadow: 0 0 0 4px var(--bg), 0 0 0 16px rgba(167, 139, 255, .08), 0 10px 40px rgba(61, 242, 176, .55); } }
  @media (prefers-reduced-motion: reduce) { .node.now img, .node.now .initial { animation: none; } }
  .edges line.patch { stroke-dasharray: 10 6; }
  /* a line's kind, on it */
  .elabel { position: absolute; z-index: 3; display: inline-flex; align-items: center; height: 24px; padding: 0 10px; border-radius: var(--radius-pill);
    background: #171B31; border: 1px solid var(--line-strong); font-size: 11px; color: var(--ink); white-space: nowrap; pointer-events: none; transform-origin: center; }
  .elabel.mine { border-color: var(--role-yours); color: var(--role-yours); }
  /* over the map, on glass: the search top left, "?" top right, the tip bottom left */
  .find { position: absolute; left: 18px; top: 18px; z-index: 4; width: 260px; height: 40px; color: var(--ink-quiet); }
  .help { position: absolute; right: 18px; top: 18px; z-index: 4; display: flex; flex-direction: column; align-items: flex-end; gap: 8px; }
  .help > .sg-ico { font-family: var(--font-display); font-weight: 700; color: var(--ink); }
  .help .legend { display: flex; flex-direction: column; gap: 8px; width: 320px; max-height: 60vh; overflow-y: auto; padding: 16px 18px; border-radius: var(--radius); color: var(--ink-quiet); cursor: default; background: #12162A; }
  .help .legend h3 { margin: 6px 0 2px; }
  .help .legend > span { display: inline-flex; align-items: center; gap: 10px; }
  .line.patch { border-top-style: dashed; }
  .ring.now { border: 0; background: var(--grad-journey); }
  .tip { position: absolute; left: 18px; bottom: 18px; z-index: 4; margin: 0; padding: 6px 12px; border-radius: var(--radius-pill); color: var(--ink-quiet); }
  .hint { left: 50%; transform: translateX(-50%); z-index: 4; }
  .shown { display: inline-flex; align-items: center; gap: 10px; margin-left: auto; }
  .link { color: var(--role-catalog); text-decoration: underline; text-underline-offset: 3px; }
  .link:hover { color: var(--ink); }
  /* the journey on the map: a bent gradient line, the queue in dashes, the branches dotted */
  .edges path.trail { fill: none; stroke-width: 4px; stroke-linecap: round; vector-effect: non-scaling-stroke; }
  .edges path.trail.queued { stroke: var(--role-playing); stroke-width: 3px; stroke-dasharray: 8 7; opacity: .7; }
  .edges path.trail.branch { stroke: var(--role-branch); stroke-width: 2.5px; stroke-dasharray: 1 7; opacity: .9; }
  .bnum { position: absolute; z-index: 3; display: inline-flex; align-items: center; justify-content: center; width: 28px; height: 28px; border-radius: 50%;
    border: 2px solid var(--role-branch); background: var(--panel); font-family: var(--font-display); font-weight: 700; font-size: 13px; color: var(--role-branch); transform-origin: center; }
  .bnum:hover { background: var(--role-branch); color: #0B0D18; box-shadow: 0 0 0 6px var(--role-branch-tint); }
  .tl { width: 22px; height: 3px; border-radius: 2px; background: var(--grad-journey); }
  .line.trailk { border: 0; height: 3px; background: var(--grad-journey); }
  .line.branchk { border-top: 2.5px dotted var(--role-branch); }
  /* the filter bar, lighter (Signal 4): quiet chips, groups unrolled sideways */
  .fb { flex-wrap: wrap; gap: 10px 12px; padding: 10px 16px; }
  /* a group never shrinks under its content: the next one would ride over it */
  .fb-g { display: inline-flex; flex: none; align-items: center; gap: 6px; }
  .fb > .sg-chip, .fb > .sep, .fb > .shown { flex: none; }
  .fb-l { font-size: 12px; color: var(--ink-quiet); white-space: nowrap; }
  .fb .sg-chip { height: 30px; border-color: transparent; background: none; color: var(--ink-faint); }
  .fb .sg-chip:hover { color: var(--ink); background: var(--veil-1); }
  .fb .fb-c.in { background: var(--veil-2); color: var(--ink); }
  .fb-n { font-size: 11px; color: var(--ink-quiet); font-variant-numeric: tabular-nums; margin-left: 2px; }
  .fb-m { width: 9px; height: 9px; border-radius: 50%; flex: none; box-sizing: border-box; }
  .fb-m.st-added { background: var(--role-playing); }
  .fb-m.st-disc { border: 1.5px dashed var(--role-catalog); }
  .fb-m.st-excl { border: 1.5px solid var(--ink-faint); background: linear-gradient(45deg, transparent 42%, var(--ink-faint) 42%, var(--ink-faint) 58%, transparent 58%); }
  .fb .fb-c:not(.in) .fb-m { opacity: .45; }
  .fb-bar { flex: none; width: 84px; }
  .fb-bar > button { height: 8px; }
  .fb .fx { border-color: var(--line-strong); color: var(--ink-quiet); gap: 6px; padding-right: 8px; }
  .fx b { font-weight: 600; color: var(--ink); }
  .fb .fx.set { border-color: var(--role-branch); color: var(--role-branch); }
  .fx.set b { color: var(--role-branch); }
  .fx :global(svg) { transition: transform var(--dur) ease; }
  .fb .fx.open { border-color: var(--role-branch); background: var(--role-branch-tint); color: var(--role-branch); }
  .fx.open :global(svg) { transform: rotate(180deg); }
  .fx-row { flex: 1 0 100%; display: flex; flex-wrap: wrap; align-items: center; gap: 6px; padding-top: 10px; border-top: 1px solid var(--line); }
  .fx-l { font-size: 12px; color: var(--role-branch); font-weight: 600; padding-right: 8px; white-space: nowrap; }
  .fx-opts { display: flex; flex-wrap: wrap; align-items: center; gap: 4px; flex: 1 1 auto; }
  .fx-o { display: inline-flex; align-items: center; gap: 6px; height: 28px; padding: 0 12px; border: 1px solid var(--line-strong); border-radius: var(--radius-pill); font-size: 12px; color: var(--ink); white-space: nowrap; }
  .fx-o:hover { background: var(--veil-2); }
  .fx-o.on, .fx-o.on:hover { background: var(--ink); border-color: var(--ink); color: var(--bg); font-weight: 600; }
  .fx-x { display: inline-flex; align-items: center; justify-content: center; width: 28px; height: 28px; padding: 0; border-radius: 50%; color: var(--role-branch); }
  .fx-x:hover { background: var(--veil-2); }
  .stroke { width: 26px; height: 10px; flex: none; }
  .stroke path { fill: none; stroke-width: 2.5; stroke-linecap: round; }
  .stroke.shared path { stroke: var(--role-catalog); }
  .stroke.yours path { stroke: var(--role-yours); }
  .stroke.patches path { stroke: var(--role-catalog); stroke-dasharray: 6 4; }
  .fx-o.on .stroke path { stroke: var(--bg); }
</style>

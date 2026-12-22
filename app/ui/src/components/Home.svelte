<script lang="ts">
  // The home (0061, board "Home · both"): the journey to resume, five
  // doors with their reasons — fork zero —, then the map to find one's own
  // way in, faded by the draw's weights at this comfort. The search is in
  // the header. Drawn in Signal (2026-12-19).
  import { onMount } from "svelte";
  import { ask, send } from "../lib/frontier";
  import { go } from "../lib/route.svelte";
  import { onHomeKeys } from "../lib/keys";
  import { COMFORT, door, doorKind } from "../lib/wording";
  import { t, plural } from "../lib/i18n/index.svelte";
  import type { Home } from "../lib/bindings/Home";
  import type { CatalogRow } from "../lib/bindings/CatalogRow";
  import type { Seed } from "../lib/bindings/Seed";
  import Connections from "./Connections.svelte";
  import Cover from "./Cover.svelte";
  import Icon from "./Icon.svelte";

  // something plays: the mini player is above, the resume bar steps aside
  let { comfort, playing = false }: { comfort: number; playing?: boolean } = $props();
  /** The dial alone: `comfort` is read from the whole state, which the core
   * sends again every second; kept apart, what follows it moves only when
   * the dial does — the map's 500 artists were redrawn every second
   * (measured 2026-12-20). */
  const level = $derived(comfort);
  let home = $state<Home | null>(null);
  let rows = $state<Map<string, CatalogRow>>(new Map());
  /** The artist picked on the map, or by the wheel. */
  let sel = $state<string | null>(null);
  /** The wheel: the artist it passes over, and the one it picked last. */
  let spin = $state<string | null>(null);
  let drew = $state<string | null>(null);
  /** The artist shown was picked by the wheel, not clicked on the map. */
  const rolled = $derived(sel !== null && sel === drew);
  let token = 0;

  const read = () => ask("Home").then((r) => { if (typeof r === "object" && "Home" in r) home = r.Home; });
  $effect(() => {
    level; // the doors' order and the map's weights follow the dial
    read();
  });
  onMount(() => {
    ask("Catalog").then((r) => { if (typeof r === "object" && "Catalog" in r) rows = new Map(r.Catalog.map((c) => [c.slug, c])); });
    onHomeKeys({ door: (n) => { const d = home?.doors[n - 1]; if (d) start(d.seed); }, pick: roll, resume });
    return () => { token++; onHomeKeys(null); };
  });

  async function start(seed: Seed) {
    await send({ Start: { seed } });
    go({ name: "listening" });
  }
  async function resume() {
    if (!home?.resume || playing) return;
    await send("Resume");
    go({ name: "listening" });
  }
  async function others() {
    await send("OtherDoors");
    read();
  }
  const slugOf = (seed: Seed) => ("Artist" in seed ? seed.Artist : seed.Track.slug);
  const card = (slug: string) => go({ name: "artist", slug });

  const weights = $derived(Object.fromEntries((home?.pool ?? []).map((w) => [w.slug, w.weight])));
  const map = $derived({ weights, spin, hint: t("the bigger, the more familiar · the palest come out less often at comfort {n}, never not at all", { n: level }) });
  /** How far apart the likeliest and the least likely are, at this comfort. */
  const ratio = $derived.by(() => {
    const ws = (home?.pool ?? []).map((w) => w.weight);
    return ws.length ? Math.round((Math.max(...ws) / Math.min(...ws)) * 10) / 10 : 1;
  });

  /** "Let forkstify pick": a wheel over the map's artists that slows down,
   * the last one drawn by its weight. */
  function roll() {
    const pool = home?.pool ?? [];
    if (!pool.length) return;
    if (spin) { stop(); return; }
    const total = pool.reduce((s, w) => s + w.weight, 0);
    let r = Math.random() * total;
    const final = (pool.find((w) => (r -= w.weight) <= 0) ?? pool[pool.length - 1]).slug;
    const mine = ++token;
    const reduced = matchMedia("(prefers-reduced-motion: reduce)").matches;
    const steps = reduced ? 0 : 14;
    sel = null;
    let i = 0;
    const step = () => {
      if (token !== mine) return;
      if (i >= steps) { spin = null; sel = drew = final; return; }
      let next = pool[Math.floor(Math.random() * pool.length)].slug;
      if (next === spin && pool.length > 1) next = pool[(pool.findIndex((w) => w.slug === next) + 1) % pool.length].slug;
      spin = i === steps - 1 ? final : next;
      i++;
      setTimeout(step, 50 + i * i * 1.6);
    };
    step();
  }
  function stop() {
    token++;
    sel = drew = spin;
    spin = null;
  }

  const picked = $derived(sel ? rows.get(sel) ?? null : null);
  function ago(days: number | null): string {
    if (days === null) return t("never played");
    if (days < 1) return t("played today");
    if (days < 7) return t("played {n}d ago", { n: days });
    if (days < 60) return t("played {n}w ago", { n: Math.round(days / 7) });
    if (days < 365) return t("played {n}mo ago", { n: Math.round(days / 30) });
    return plural(Math.round(days / 365), "played {n} year ago", "played {n} years ago");
  }
  /** "paused 2 days ago", from the moment the journey was kept. */
  function paused(at: number | null): string | null {
    if (at === null) return null;
    const m = Math.max(0, Math.floor((Date.now() / 1000 - at) / 60));
    if (m < 1) return t("paused just now");
    if (m < 60) return t("paused {n} min ago", { n: m });
    if (m < 1440) return t("paused {n} h ago", { n: Math.floor(m / 60) });
    if (m < 2880) return t("paused yesterday");
    return t("paused {n} days ago", { n: Math.floor(m / 1440) });
  }
</script>

{#if home}
  <main>
    {#if home.resume && !playing}
      {@const r = home.resume}
      {@const now = r.stops[0]}
      {@const left = r.total - r.at}
      <section class="resume" aria-label={t("pick up where you left off")}>
        <Cover url={rows.get(now?.slug ?? "")?.cover ?? null} name={r.artist} size={44} />
        <div class="st0 grow">
          <span class="sg-name one">{r.title}</span>
          <span class="small meta one">{[r.artist, paused(r.paused), t("track {at} of {total}", { at: r.at, total: r.total })].filter(Boolean).join(" · ")}</span>
        </div>
        <span class="sg-chip sg-chip-branch">{left ? plural(left, "fork in {n} track", "fork in {n} tracks") : t("fork after this track")}</span>
        <span class="sg-key" aria-hidden="true">r</span>
        <button class="sg-play sg-play-s" aria-label={t("resume at {title}", { title: r.title })} title={t("resume")} onclick={resume}><Icon name="play" size={14} /></button>
        <span class="progress" aria-hidden="true" style="width:{Math.round((r.at / Math.max(1, r.total)) * 100)}%"></span>
      </section>
    {/if}

    <section class="hero">
      <div class="st0 grow">
        <h1>{t("where do we")} <em>{t("start?|where do we start")}</em></h1>
        <span class="meta">{t("every circle is a place to start: click one, type a name, or leave it to chance")}</span>
      </div>
      <button class="or" onclick={() => document.getElementById("q")?.focus()}>{t("type a name")} <span class="sg-key">/</span></button>
      <button class="sg-btn sg-btn-main" onclick={roll} title={ratio > 1
        ? t("every circle can come up · at comfort {n}, {word}, the likeliest is drawn {r}× as often as the least likely", { n: level, word: t(COMFORT[level]), r: ratio })
        : t("every circle can come up, as often as any other")}><Icon name="reroll" size={18} />{spin ? t("stop") : rolled ? t("pick again") : t("let forkstify choose")}</button>
    </section>

    <section class="map" aria-label={t("the map")}>
      <Connections home={map} bind:sel />
      {#if picked && !spin}
        <div class="chosen" role="status">
          <div class="who">
            <Cover url={picked.cover} name={picked.name} size={64} round />
            <div class="st0">
              <span class="sg-name big one">{picked.name}</span>
              <span class="small meta one">{picked.tags.slice(0, 3).join(" · ")}</span>
            </div>
            <button class="sg-ico x" aria-label={t("close")} onclick={() => (sel = null)}><Icon name="close" size={16} /></button>
          </div>
          <span class="small"><b>{rolled ? t("picked:") : t("you chose:")}</b> <span class="meta">{t("familiarity {n} of 5", { n: picked.familiarity })} · {ago(picked.days)}{picked.liked ? ` · ${t("liked")}` : ""}</span></span>
          {#if picked.ties.length}
            <span class="small meta">{t("tied to {names}", { names: picked.ties.slice(0, 4).map((x) => x.name).join(", ") })}{picked.tied > 4 ? ` ${plural(picked.tied - 4, "and {n} more", "and {n} more")}` : ""}</span>
          {/if}
          <div class="row">
            <button class="sg-btn sg-btn-go sg-btn-s" title={t("start from {name}", { name: picked.name })} onclick={() => start({ Artist: picked.slug })}><span class="one">{t("start from {name}", { name: picked.name })}</span></button>
            <button class="sg-btn sg-btn-s" onclick={() => card(picked.slug)}>{t("open the card")}</button>
          </div>
        </div>
      {/if}
    </section>

    <section class="doors-in" aria-label={t("five doors")}>
      <div class="head">
        <h2 class="sg-title">{t("or take a door")}</h2>
        <span class="small meta grow">{t("five doors forkstify opens for you today, each with its reason")}</span>
        <button class="sg-btn sg-btn-quiet sg-btn-s" onclick={others}>{t("other doors")}</button>
      </div>
      <div class="doors">
        {#each home.doors as d, i}
          {@const slug = slugOf(d.seed)}
          {@const row = rows.get(slug)}
          <button class="door" aria-label={t("start here: {name}", { name: d.label })} title={t("start here")} onclick={() => start(d.seed)}>
            <Cover url={row?.cover ?? null} name={d.artist ?? d.label} size={56} round />
            <span class="st0">
              <span class="why"><b>{i + 1}</b>{doorKind(d.why)}</span>
              <span class="sg-name one">{d.artist ? `${d.label} — ${d.artist}` : d.label}</span>
              <span class="small meta one">{door(d.why)}</span>
            </span>
          </button>
        {/each}
      </div>
    </section>
  </main>
{:else}
  <p class="pad meta">…</p>
{/if}

<style>
  main { display: flex; flex-direction: column; padding: 8px 48px 48px; }
  .pad { padding: 24px 48px; }
  .st0 { display: flex; flex-direction: column; min-width: 0; }
  .grow { flex: 1 1 240px; }
  .one { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .meta { color: var(--ink-quiet); }
  .big { font-size: 20px; }

  /* the journey to resume: a quiet band, slimmer than the map */
  .resume { position: relative; overflow: hidden; display: flex; flex-wrap: wrap; align-items: center; gap: 10px 18px;
    padding: 10px 18px; border-radius: var(--radius); background: var(--veil-1); border: 1px solid var(--line); }
  .resume .sg-play { margin: 0 4px; }
  .progress { position: absolute; left: 0; bottom: 0; height: 3px; background: var(--grad-journey); }

  .hero { display: flex; flex-wrap: wrap; align-items: flex-end; gap: 16px 32px; padding: 28px 0 22px; }
  h1 { margin: 0 0 6px; font-family: var(--font-display); font-weight: 700; font-size: 40px; line-height: 1.05; letter-spacing: var(--track-tight); }
  h1 em { font-style: normal; background: var(--grad-journey); -webkit-background-clip: text; background-clip: text; color: transparent; }
  .or { display: inline-flex; align-items: center; gap: 8px; font-size: 13px; color: var(--ink-quiet); }
  .or:hover { color: var(--ink); }

  /* the map first: a dotted ground in a rounded frame */
  .map { position: relative; min-width: 0; display: flex; border-radius: var(--radius-l); border: 1px solid var(--line); overflow: hidden;
    background: radial-gradient(circle, rgba(255, 255, 255, .07) 1px, transparent 1.5px) 0 0 / 28px 28px,
      radial-gradient(600px 320px at 50% 50%, rgba(61, 242, 176, .07), transparent 70%), rgba(8, 10, 18, .6); }
  /* the artist picked, or drawn: a card on the map */
  .chosen { position: absolute; right: 18px; top: 18px; z-index: 5; width: 300px; display: flex; flex-direction: column; gap: 10px; padding: 16px;
    border-radius: var(--radius); background: #141830; border: 1px solid var(--line-strong); box-shadow: 0 24px 60px rgba(0, 0, 0, .6); }
  .who { display: flex; align-items: center; gap: 14px; }
  .who .st0 { flex: 1 1 0; }
  .x { align-self: flex-start; }
  .row { display: flex; flex-wrap: wrap; gap: 8px; }
  .row .sg-btn { max-width: 100%; } /* a long name ellipsizes inside the button, never past the card */

  .doors-in { display: flex; flex-direction: column; }
  .head { display: flex; flex-wrap: wrap; align-items: baseline; gap: 6px 14px; padding: 32px 0 14px; }
  .head h2 { margin: 0; }
  .doors { display: grid; grid-template-columns: repeat(5, minmax(0, 1fr)); gap: 14px; }
  .door { display: grid; grid-template-columns: 56px minmax(0, 1fr); gap: 0 12px; align-items: center; padding: 14px; min-width: 0; text-align: left;
    border-radius: var(--radius); background: var(--veil-1); border: 1px solid var(--line); }
  /* under the pointer, a door takes the journey's gradient as its border */
  .door:hover, .door:focus-visible { border-color: transparent; background: linear-gradient(#0F1220, #0F1220) padding-box, var(--grad-journey) border-box; }
  .why { font-size: 12px; font-weight: 600; color: var(--role-branch); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .why b { font-family: var(--font-display); padding-right: 6px; }

  @media (max-width: 1100px) {
    main { padding: 8px 24px 24px; }
    .doors { grid-template-columns: repeat(3, minmax(0, 1fr)); }
  }
</style>

<script lang="ts">
  // The home (0061, board "Home · both"): the journey to resume, five
  // doors with their reasons — fork zero —, then the map to find one's own
  // way in, faded by the draw's weights at this comfort. The search is in
  // the header.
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
    comfort; // the doors' order and the map's weights follow the dial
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
    return t("played {n}y ago", { n: Math.round(days / 365) });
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
        <Cover url={rows.get(now?.slug ?? "")?.cover ?? null} size={46} />
        <div class="st0 grow">
          <span class="mono bright bold">{r.title}</span>
          <span class="mono small">{r.artist}</span>
        </div>
        <span class="small meta">{[paused(r.paused), t("track {at} of {total}", { at: r.at, total: r.total })].filter(Boolean).join(" · ")} ·
          <span class="mono fork">{left ? plural(left, "fork in {n} track", "fork in {n} tracks") : t("fork after this track")}</span></span>
        <button class="play" aria-label={t("resume at {title}", { title: r.title })} title={t("resume")} onclick={resume}><Icon name="play" size={20} /></button>
        <kbd class="mono" aria-hidden="true">r</kbd>
        <span class="progress" aria-hidden="true" style="width:{Math.round((r.at / Math.max(1, r.total)) * 100)}%"></span>
      </section>
    {/if}

    <section class="doors-in" aria-label={t("five doors")}>
      <div class="head">
        <div class="st0 grow">
          <h1 class="mono">{t("where do we start?")}</h1>
          <span>{t("five doors forkstify opens for you today, each with its reason")}</span>
        </div>
        <button class="btn" onclick={others}>{t("other doors")}</button>
      </div>
      <div class="doors">
        {#each home.doors as d, i}
          {@const slug = slugOf(d.seed)}
          {@const row = rows.get(slug)}
          <article class="door">
            <div class="kind"><span class="num mono" aria-hidden="true">{i + 1}</span><span class="small k">{doorKind(d.why)}</span></div>
            <button class="cover" onclick={() => card(slug)} aria-label={t("open {name}", { name: d.label })}>
              {#if row?.cover}<img src={row.cover} alt="" loading="lazy" />{:else}<Icon name="disc" size={48} />{/if}
            </button>
            <div class="st0">
              <h2 class="mono">{d.artist ? `${d.label} — ${d.artist}` : d.label}</h2>
              {#if row?.tags.length}<span class="small meta">{row.tags.slice(0, 3).join(" · ")}</span>{/if}
            </div>
            <p class="mono small reason">{door(d.why)}</p>
            <button class="btn start" aria-label={t("start here: {name}", { name: d.label })} onclick={() => start(d.seed)}>{t("start here")}</button>
          </article>
        {/each}
      </div>
    </section>

    <section class="find" aria-label={t("the map")}>
      <div class="side">
        <div class="st0">
          <h2 class="mono big">{t("or find your own way in")}</h2>
          <span>{t("every circle is a place to start")}</span>
        </div>
        <div class="st0 gap">
          <span class="small meta">{t("or leave it to chance")}</span>
          <button class="btn pick" onclick={roll}><span class="dice" aria-hidden="true"></span>{spin ? t("stop") : t("let forkstify pick")}</button>
          <span class="small meta">{ratio > 1
            ? t("every circle can come up · at comfort {n}, {word}, the likeliest is drawn {r}× as often as the least likely", { n: comfort, word: t(COMFORT[comfort]), r: ratio })
            : t("every circle can come up, as often as any other")}</span>
        </div>
        {#if picked && !spin}
          <div class="chosen" role="status">
            <div class="who">
              <Cover url={picked.cover} size={88} />
              <div class="st0">
                <span class="mono bright bold big">{picked.name}</span>
                <span class="small meta">{picked.tags.slice(0, 3).join(" · ")}</span>
              </div>
            </div>
            <span><b class="bright">{rolled ? t("picked:") : t("you chose:")}</b> {t("familiarity {n} of 5", { n: picked.familiarity })} · {ago(picked.days)}{picked.liked ? ` · ${t("liked")}` : ""}</span>
            {#if picked.ties.length}
              <span class="small meta">{t("tied to {names}", { names: picked.ties.slice(0, 4).map((x) => x.name).join(", ") })}{picked.tied > 4 ? ` ${plural(picked.tied - 4, "and {n} more", "and {n} more")}` : ""}</span>
            {/if}
            <div class="row">
              <button class="btn go" onclick={() => start({ Artist: picked.slug })}>{t("start from {name}", { name: picked.name })}</button>
              <button class="btn" onclick={() => card(picked.slug)}>{t("open the card")}</button>
              {#if rolled}<button class="btn" onclick={roll}>{t("again")}</button>{/if}
            </div>
          </div>
        {:else if !spin}
          <p class="small meta">{t("Or click a circle on the map. Bigger means more familiar; fainter ones come up less often at this comfort, never not at all.")}</p>
        {/if}
      </div>
      <div class="map">
        <Connections home={{ weights, spin }} bind:sel />
      </div>
    </section>
  </main>
{:else}
  <p class="pad meta">…</p>
{/if}

<style>
  main { display: flex; flex-direction: column; }
  .pad { padding: var(--space-9); }
  .st0 { display: flex; flex-direction: column; min-width: 0; }
  .grow { flex: 1 1 240px; }
  .gap { gap: var(--space-3); }
  .bright { color: var(--text-bright); }
  .bold { font-weight: 700; }
  .meta { color: var(--text-meta); }
  .big { font-size: var(--text-lg); }
  kbd { padding: 0 var(--space-3); border: 1px solid var(--text-dim); border-radius: 4px; color: var(--text-meta); font-size: var(--text-term); }

  .resume { position: relative; display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-5) var(--space-8);
    padding: var(--space-5) var(--space-9); border-bottom: var(--border-panel); background: var(--surface-panel); }
  .fork { color: var(--role-branch); font-weight: 700; }
  .play { display: inline-flex; align-items: center; justify-content: center; width: 44px; height: 44px; border-radius: 50%;
    background: var(--role-playing); color: var(--text-on-accent); }
  .play:hover { opacity: .5; }
  .progress { position: absolute; left: 0; bottom: -1px; height: 2px; background: var(--role-playing); }

  .doors-in { display: flex; flex-direction: column; gap: var(--space-8); padding: var(--space-9); }
  .head { display: flex; flex-wrap: wrap; align-items: flex-end; gap: var(--space-5) var(--space-9); }
  h1 { margin: 0; font-size: var(--text-2xl); line-height: var(--leading-tight); color: var(--text-bright); }
  h2 { margin: 0; font-size: var(--text-lg); line-height: var(--leading-tight); color: var(--text-bright); }
  .doors { display: grid; grid-template-columns: repeat(5, minmax(0, 1fr)); gap: var(--space-8) 72px; }
  .door { display: flex; flex-direction: column; gap: var(--space-5); min-width: 0; padding-top: var(--space-6); border-top: 2px solid var(--role-branch); }
  .kind { display: flex; align-items: center; gap: var(--space-5); }
  .num { width: 44px; height: 44px; flex: none; box-sizing: border-box; display: inline-flex; align-items: center; justify-content: center;
    border: 2px solid var(--role-branch); border-radius: 6px; color: var(--role-branch); font-weight: 700; }
  .k { color: var(--role-branch); font-weight: 700; line-height: 1.25; }
  .cover { display: flex; align-items: center; justify-content: center; width: 100%; aspect-ratio: 1 / 1; padding: 0; overflow: hidden;
    border-radius: 6px; background: var(--surface-raised); color: var(--text-dim); }
  .cover img { display: block; width: 100%; height: 100%; object-fit: cover; }
  .cover:hover { opacity: .8; }
  .reason { margin: 0; flex-grow: 1; }
  .start { align-self: flex-start; }

  .find { display: flex; align-items: flex-start; gap: var(--space-9); padding: var(--space-9); border-top: var(--border-panel); background: var(--surface-panel); }
  .side { flex: none; width: 360px; display: flex; flex-direction: column; gap: var(--space-8); }
  .side p { margin: 0; }
  .map { flex: 1 1 0; min-width: 0; display: flex; }
  .pick { align-self: flex-start; border-color: var(--text-bright); color: var(--text-bright); font-weight: 700; }
  .dice { width: 14px; height: 14px; box-sizing: border-box; border: 2px solid currentColor; border-radius: 50%; border-right-color: transparent; }
  .chosen { display: flex; flex-direction: column; gap: var(--space-5); padding: var(--space-6) var(--space-8); border: 1px solid var(--role-branch);
    border-radius: 8px; background: var(--surface-terminal); }
  .who { display: flex; align-items: center; gap: var(--space-6); }
  .row { display: flex; flex-wrap: wrap; gap: var(--space-3); }
  .go { border-color: var(--role-playing); color: var(--role-playing); font-weight: 700; }

  @media (max-width: 1100px) {
    .doors { grid-template-columns: repeat(2, minmax(0, 1fr)); gap: var(--space-8); }
    .find { flex-direction: column; }
    .side { width: auto; align-self: stretch; }
    .map { align-self: stretch; }
  }
</style>

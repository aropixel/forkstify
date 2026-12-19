<script lang="ts">
  // The listening screen with nothing on air (board "Listening, nothing
  // playing", Joel, 2026-12-19): what a journey is, the ways to begin —
  // a door on the home, a draw, a name typed —, the journey to pick up,
  // the last three starts to start again from, and what will show here
  // once something plays: a seed, a branch, a fork.
  import { onMount } from "svelte";
  import { ask, send } from "../lib/frontier";
  import { go } from "../lib/route.svelte";
  import { t, plural } from "../lib/i18n/index.svelte";
  import type { Home } from "../lib/bindings/Home";
  import Cover from "./Cover.svelte";
  import Icon from "./Icon.svelte";

  let home = $state<Home | null>(null);
  onMount(() => {
    ask("Home").then((r) => { if (typeof r === "object" && "Home" in r) home = r.Home; });
  });

  async function startFrom(slug: string) {
    await send({ Start: { seed: { Artist: slug } } });
  }
  /** "Let forkstify choose": one artist drawn by the weight the home's map gives it. */
  function draw() {
    const pool = home?.pool ?? [];
    if (!pool.length) return;
    let r = Math.random() * pool.reduce((s, w) => s + w.weight, 0);
    startFrom((pool.find((w) => (r -= w.weight) <= 0) ?? pool[pool.length - 1]).slug);
  }
  const resume = () => send("Resume");
  const typeName = () => document.getElementById("q")?.focus();

  function paused(at: number | null): string | null {
    if (at === null) return null;
    const m = Math.max(0, Math.floor((Date.now() / 1000 - at) / 60));
    if (m < 1) return t("paused just now");
    if (m < 60) return t("paused {n} min ago", { n: m });
    if (m < 1440) return t("paused {n} h ago", { n: Math.floor(m / 60) });
    if (m < 2880) return t("paused yesterday");
    return t("paused {n} days ago", { n: Math.floor(m / 1440) });
  }
  function when(at: number): string {
    const d = Math.floor((Date.now() / 1000 - at) / 86400);
    if (d < 1) return t("today");
    if (d < 2) return t("yesterday");
    if (d < 7) return t("{n} days ago", { n: d });
    if (d < 14) return t("last week");
    return t("{n} weeks ago", { n: Math.floor(d / 7) });
  }
  const GHOSTS = [
    { k: "1 · a seed", w: "the artist or track you start from", rows: [[60, 30]], first: true },
    { k: "2 · a branch", w: "a few tracks, with the reason written beside them", rows: [[60, 30], [40, 30], [60, 40]], first: false },
    { k: "3 · a fork", w: "two or three ways to go on: you choose, or forkstify does when the moment comes", rows: [[60, 30], [40, 30]], first: false },
  ];
</script>

<main>
  <section class="em">
    <button class="sg-play idle" disabled aria-label={t("nothing to play yet")}><Icon name="play" size={26} /></button>
    <h1 class="sg-h1">{t("nothing is playing")} <em>{t("yet|nothing is playing")}</em></h1>
    <p class="lead">{t("A journey starts from one artist or one track. Pick a start: forkstify draws what comes next, and says why each time.")}</p>
    <div class="acts">
      <button class="sg-btn sg-btn-main" onclick={() => go({ name: "home" })}><Icon name="go" size={16} /> {t("choose a door on the home page")}</button>
      <button class="sg-btn" disabled={!home?.pool.length} onclick={draw}><Icon name="reroll" size={16} /> {t("let forkstify choose")}</button>
      <button class="or" onclick={typeName}>{t("or type a name")} <span class="sg-key">/</span></button>
    </div>
  </section>

  {#if home?.resume}
    {@const r = home.resume}
    {@const left = r.total - r.at}
    <section class="band" aria-label={t("pick up where you left off")}>
      <Cover url={null} name={r.artist} size={64} />
      <div class="tt grow">
        <span class="small meta">{t("pick up where you left")}</span>
        <span class="sg-name one">{r.title}</span>
        <span class="small meta one">{[r.artist, paused(r.paused), t("track {at} of {total}", { at: r.at, total: r.total })].filter(Boolean).join(" · ")}</span>
      </div>
      <span class="sg-chip sg-chip-branch">{left ? plural(left, "next fork in {n} track", "next fork in {n} tracks") : t("fork after this track")}</span>
      <button class="sg-play sg-play-m" aria-label={t("resume at {title}", { title: r.title })} title={t("resume")} onclick={resume}><Icon name="play" size={18} /></button>
      <span class="progress" aria-hidden="true" style="width:{Math.round((r.at / Math.max(1, r.total)) * 100)}%"></span>
    </section>
  {/if}

  <div class="cols">
    <section class="panel" aria-label={t("start again from")}>
      <div class="head"><h2 class="sg-title">{t("start again from")}</h2><span class="small meta">{t("your last three starts, most recent first")}</span></div>
      {#each home?.recent ?? [] as s (s.slug)}
        <div class="seed">
          <button class="pic" tabindex="-1" aria-hidden="true" onclick={() => go({ name: "artist", slug: s.slug })}><Cover url={s.cover} name={s.name} size={64} round /></button>
          <div class="tt">
            <button class="sg-name nm" onclick={() => go({ name: "artist", slug: s.slug })}>{s.name}</button>
            {#if s.tags.length}<span class="small meta">{s.tags.join(" · ")}</span>{/if}
            <span class="small faint">{when(s.at)} · {plural(s.tracks, "{n} track played", "{n} tracks played")}</span>
          </div>
          <button class="sg-play sg-play-s" aria-label={t("start a journey from {name}", { name: s.name })} title={t("start a journey")} onclick={() => startFrom(s.slug)}><Icon name="play" size={14} /></button>
        </div>
      {:else}
        <p class="meta">{home ? t("No journey started on this computer yet: the first one shows here.") : t("reading…")}</p>
      {/each}
    </section>

    <section class="panel" aria-label={t("what will appear here")}>
      <div class="head"><h2 class="sg-title">{t("what will appear here")}</h2><span class="small meta">{t("once something plays")}</span></div>
      {#each GHOSTS as g}
        <div class="ghost" aria-hidden="false">
          <div class="rows" aria-hidden="true">
            {#each g.rows as [a, b]}<div class="row"><i class="box"></i><span><i class="ln" style="width:{a}%"></i><i class="ln" style="width:{b}%"></i></span></div>{/each}
          </div>
          <div class="note" class:first={g.first}><span class="k">{t(g.k)}</span><span class="w">{t(g.w)}</span></div>
        </div>
      {/each}
    </section>
  </div>
</main>

<style>
  main { display: flex; flex-direction: column; gap: 20px; padding: 0 48px 48px; }
  .em { display: flex; flex-direction: column; align-items: center; gap: 14px; padding: 48px 0 36px; text-align: center; }
  .idle { width: 72px; height: 72px; color: var(--ink-faint); background: var(--veil-2); cursor: not-allowed; box-shadow: 0 0 0 8px rgba(255, 255, 255, .05); }
  .em .sg-h1 { margin: 0; font-size: 56px; }
  .em .sg-h1 em { font-style: normal; background: var(--grad-journey); -webkit-background-clip: text; background-clip: text; color: transparent; }
  .lead { max-width: 56ch; margin: 0; font-size: 17px; color: var(--ink-quiet); }
  .acts { display: flex; flex-wrap: wrap; align-items: center; justify-content: center; gap: 12px; padding-top: 14px; }
  .or { display: inline-flex; align-items: center; gap: 8px; font-size: 13px; color: var(--ink-quiet); padding-left: 6px; }
  .or:hover { color: var(--ink); }
  .band { position: relative; overflow: hidden; display: flex; flex-wrap: wrap; align-items: center; gap: 10px 18px;
    padding: 14px 22px; border-radius: var(--radius); background: var(--veil-1); border: 1px solid var(--line); }
  .band .sg-play { margin: 0 4px; }
  .progress { position: absolute; left: 0; bottom: 0; height: 3px; background: var(--grad-journey); }
  .tt { min-width: 0; display: flex; flex-direction: column; gap: 2px; }
  .grow { flex: 1 1 0; }
  .one { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .meta { color: var(--ink-quiet); }
  .faint { color: var(--ink-faint); }
  .cols { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 20px; align-items: stretch; }
  .panel { padding: 28px; border-radius: var(--radius-l); background: var(--veil-1); border: 1px solid var(--line); min-width: 0; }
  .head { display: flex; flex-wrap: wrap; align-items: baseline; gap: 6px 14px; padding-bottom: 14px; }
  .head h2 { margin: 0; }
  .seed { display: grid; grid-template-columns: 64px minmax(0, 1fr) auto; align-items: center; gap: 0 16px; padding: 10px 12px; border-radius: 14px; }
  .seed + .seed { border-top: 1px solid var(--line); }
  .seed:hover { background: var(--veil-2); border-top-color: transparent; }
  .seed:hover + .seed { border-top-color: transparent; }
  .pic { padding: 0; border-radius: 50%; }
  .nm { padding: 0; text-align: left; font-size: 20px; }
  .ghost { display: grid; grid-template-columns: minmax(0, 1fr) 250px; gap: 24px; align-items: stretch; }
  .rows { display: flex; flex-direction: column; justify-content: center; gap: 10px; padding: 14px 0; }
  .row { display: grid; grid-template-columns: 44px minmax(0, 1fr); gap: 14px; align-items: center; }
  .box { width: 44px; height: 44px; border-radius: 8px; border: 1.5px dashed var(--line-strong); }
  .ln { display: block; height: 10px; border-radius: 5px; background: var(--veil-2); }
  .ln + .ln { margin-top: 8px; background: var(--veil-1); border: 1px solid var(--line); }
  .note { display: flex; flex-direction: column; justify-content: center; gap: 4px; padding-left: 26px; border-left: 3px dashed rgba(167, 139, 255, .55); min-width: 0; }
  .note.first { border-left-color: rgba(61, 242, 176, .6); }
  .k { font-size: 12px; font-weight: 700; letter-spacing: .06em; text-transform: uppercase; color: var(--role-branch); }
  .note.first .k { color: var(--role-playing); }
  .w { font-size: 13px; color: var(--ink-quiet); }
  @media (max-width: 1000px) { .cols { grid-template-columns: 1fr; } .ghost { grid-template-columns: minmax(0, 1fr) 200px; } }
</style>

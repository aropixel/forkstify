<script lang="ts">
  // The settings' setup page, direction B of the mockups (0045): every
  // step of the getting-started assistant redone on its own, nothing else
  // touched. A step's action opens that step alone (`Setup` with `only`).
  import { onMount } from "svelte";
  import { setupState, setupCoverage } from "../lib/frontier";
  import { COMFORT } from "../lib/wording";
  import { back, route } from "../lib/route.svelte";
  import Setup from "./Setup.svelte";
  import { t, plural } from "../lib/i18n/index.svelte";
  import SettingsNav from "./SettingsNav.svelte";
  import type { SetupState } from "../lib/bindings/SetupState";
  import type { CoverageView } from "../lib/bindings/CoverageView";

  let { comfort }: { comfort: number } = $props();

  type Key = "sound" | "catalog" | "import" | "playlists" | "comfort" | "coverage";
  const STEP = { sound: "sound", import: "import", playlists: "playlists", comfort: "comfort", coverage: "coverage" } as const;

  let setup = $state<SetupState | null>(null);
  let cov = $state<CoverageView | null>(null);
  let open = $state<Key | null>(null);
  let doing = $state<Exclude<Key, "catalog"> | null>(null);
  /** What was redone, and what it means while forkstify runs. */
  let redone = $state<Partial<Record<Key, string>>>({});

  function refresh() {
    setupState().then((s) => {
      setup = s;
      if (s.harvested) setupCoverage().then((c) => (cov = c)).catch(() => (cov = null));
    });
  }

  const NEXT_LAUNCH: Partial<Record<Key, string>> = {
    sound: "the new connection is used from forkstify's next launch",
    import: "your library is read again at forkstify's next launch",
    playlists: "your playlists count from forkstify's next launch",
  };

  function done() {
    if (doing && NEXT_LAUNCH[doing]) redone = { ...redone, [doing]: NEXT_LAUNCH[doing] };
    doing = null;
    refresh();
  }

  const fmt = (n: number) => n.toLocaleString("en-US");
  /** The holes `plural` leaves, filled: `{count}` a number written out, `{when}`… */
  const fill = (said: string, vars: Record<string, string | number>) =>
    said.replace(/\{(\w+)\}/g, (hole, k) => (k in vars ? String(vars[k]) : hole));

  type Item = { key: Key; title: string; done: boolean; line: string; action: string | null; blocked: string | null; detail: string };
  const groups = $derived.by((): { title: string; note: string; items: Item[] }[] => {
    const s = setup;
    if (!s) return [];
    const n = cov?.missing.length ?? 0;
    const needs = (what: string) => t("needs “{what}” first", { what: t(what) });
    return [
      { title: t("required"), note: t("nothing plays without it"), items: [
        { key: "sound", title: t("Connect Spotify for sound"), done: s.sound,
          line: s.sound ? t("connected · {device}", { device: s.device }) : t("forkstify becomes one of your Spotify devices. Needs Spotify Premium."),
          action: s.sound ? t("reconnect") : t("connect"), blocked: null,
          detail: t("Open Spotify on your phone, tap the devices icon, choose {device}. Nothing to type, and no password goes through forkstify. If your phone doesn't show it, the browser way works too. The same sign-in reads your library: there is nothing else to authorize.", { device: s.device }) },
      ] },
      { title: t("recommended"), note: t("so it knows what you know"), items: [
        { key: "catalog", title: t("Where your catalog lives"), done: s.catalog,
          line: s.catalog_where ?? t("no catalog yet"), action: null, blocked: null,
          detail: t("Your catalog is the artist cards and the links between them. Moving it elsewhere is not in the app yet: from a terminal, `forkstify service join <address>` moves a git catalog to a service account.") },
        { key: "import", title: t("Import your Spotify library"), done: !!s.harvested,
          line: s.harvested ? fill(plural(s.artists, "{count} artist known · imported on {when} · stays on this computer", "{count} artists known · imported on {when} · stays on this computer"), { count: fmt(s.artists), when: s.harvested }) : t("Liked tracks, liked albums, followed artists. Usually under a minute."),
          action: s.harvested ? t("re-import my library") : t("import"), blocked: s.sound ? null : needs("connect Spotify for sound"),
          detail: t("It only reads, with the sound's Spotify sign-in. What comes from Spotify stays on this computer and is never published. You can stop at any time: nothing is changed then.") },
      ] },
      { title: t("when you want"), note: t("each has a sensible default"), items: [
        { key: "playlists", title: t("Pick the playlists that count as known"), done: s.playlists > 0,
          line: s.playlists > 0 ? plural(s.playlists, "{n} playlist", "{n} playlists") : t("Tracks in the playlists you check count as music you know."),
          action: s.playlists > 0 ? t("pick again") : t("pick"), blocked: s.harvested ? null : needs("import your Spotify library"),
          detail: t("Your own playlists come first. Your choice is remembered for next time.") },
        { key: "comfort", title: t("Set your comfort zone"), done: true,
          line: `${comfort} · ${t(COMFORT[comfort])}`, action: t("change"), blocked: null,
          detail: t("How far from what you know forkstify may go when it chooses for you, from 5, {cocoon}, to 0, {exploration}. You can change it at any moment while listening, in the header.", { cocoon: t(COMFORT[5]), exploration: t(COMFORT[0]) }) },
        { key: "coverage", title: t("Cover the artists you play most"), done: !!cov && n === 0,
          line: cov ? t("{with} of your {top} most present artists have a card", { with: cov.top_with, top: cov.top }) + (n > 0 ? t(" · {n} more would cover the rest", { n }) : "") : t("A card for each artist you play often."),
          action: n > 0 ? plural(n, "create {n} card", "create {n} cards") : t("check again"), blocked: s.harvested ? null : needs("import your Spotify library"),
          detail: t("A branch can only start from an artist that has a card. About 3 seconds each. You can stop at any time: what is created is kept.") },
      ] },
    ];
  });

  onMount(refresh);
</script>

{#if doing}
  {#key doing}<Setup only={STEP[doing]} onback={done} />{/key}
{:else}
  <SettingsNav />
  <main class="page">
    <h1>{t("setup")}</h1>
    <p class="meta">{t("Redo any step on its own. Nothing else is touched.")}</p>
    {#if !setup}
      <p class="meta">{t("reading where things stand…")}</p>
    {/if}
    {#each groups as g}
      <section aria-label={g.title}>
        <h2>{g.title} <span>· {g.note}</span></h2>
        {#each g.items as i}
          <div class="it" class:done={i.done}>
            <span class="dot mono" role="img" aria-label={i.done ? t("done") : t("to do")}>{i.done ? "✓" : ""}</span>
            <div class="what">
              <button class="title" aria-expanded={open === i.key} onclick={() => (open = open === i.key ? null : i.key)}>{i.title}</button>
              <span class="meta small">{i.line}</span>
              {#if redone[i.key]}<span class="small note">{t(redone[i.key] ?? "")}</span>{/if}
            </div>
            {#if i.action}
              <button class="btn" class:pri={!i.done && !i.blocked} disabled={!!i.blocked}
                onclick={() => { if (i.key !== "catalog") doing = i.key; }}>{i.blocked ?? i.action}</button>
            {:else}<span></span>{/if}
            {#if open === i.key}<p class="more meta small">{i.detail}</p>{/if}
          </div>
        {/each}
      </section>
    {/each}
    {#if route.behind.length}<p><button class="btn" onclick={back}>{t("back to forkstify")}</button></p>{/if}
  </main>
{/if}

<style>
  .page { max-width: 800px; margin: 0 auto; padding: var(--space-9); display: flex; flex-direction: column; gap: var(--space-5); }
  .page { padding-top: 32px; gap: var(--space-8); }
  h1 { margin: 0; font-family: var(--font-mono); font-size: var(--text-2xl); line-height: var(--leading-tight); color: var(--text-bright); font-weight: normal; }
  h2 { margin: var(--space-8) 0 0; font-size: var(--text-term); font-weight: 400; color: var(--text-meta); }
  p { margin: 0; }
  .it { display: grid; grid-template-columns: 26px minmax(0, 1fr) auto; gap: var(--space-2) var(--space-6); align-items: center;
    padding: var(--space-6) 0; border-bottom: 1px solid var(--text-rule); }
  .dot { width: 26px; height: 26px; box-sizing: border-box; border-radius: 50%; border: 1.5px solid var(--text-dim);
    display: inline-flex; align-items: center; justify-content: center; font-size: 12px; }
  .done .dot { border-color: var(--role-playing); color: var(--role-playing); }
  .what { display: flex; flex-direction: column; gap: var(--space-1); min-width: 0; }
  .title { min-height: 32px; text-align: left; color: var(--text-bright); font-weight: 700; }
  .title:hover { opacity: .5; }
  .note { color: var(--role-edit); }
  .more { grid-column: 2 / 4; max-width: 66ch; }
  .btn:disabled { opacity: .4; cursor: default; }
  .pri { background: var(--text-bright); border-color: var(--text-bright); color: var(--surface-terminal); font-weight: 700; }
  .pri:hover { background: var(--text-bright); opacity: .7; }
  section { display: flex; flex-direction: column; }
</style>

<script lang="ts">
  // The settings' setup page, direction B of the mockups (0045): every
  // step of the getting-started assistant redone on its own, nothing else
  // touched. A step's action opens that step alone (`Setup` with `only`).
  import { onMount } from "svelte";
  import { setupState, setupCoverage } from "../lib/frontier";
  import { COMFORT } from "../lib/wording";
  import { back, route } from "../lib/route.svelte";
  import Setup from "./Setup.svelte";
  import { t, plural, fill } from "../lib/i18n/index.svelte";
  import Icon from "./Icon.svelte";
  import SettingsNav from "./SettingsNav.svelte";
  import ToIdentify from "./ToIdentify.svelte";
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
          detail: t("Your catalog is the artist cards and the links between them. Moving it elsewhere is not in the app yet: from a terminal, `forkstify hub join <address>` moves a git catalog to a hub account.") },
        { key: "import", title: t("Import your Spotify library"), done: !!s.harvested,
          line: s.harvested ? fill(plural(s.artists, "{count} artist known · imported on {when} · stays on this computer", "{count} artists known · imported on {when} · stays on this computer"), { count: fmt(s.artists), when: s.harvested }) : t("Liked tracks, liked albums, followed artists. Usually under a minute."),
          action: s.harvested ? t("re-import my library") : t("import"), blocked: s.sound ? null : needs("connect Spotify for sound"),
          detail: t("It only reads, with the sound's Spotify sign-in. What comes from Spotify stays on this computer and is never published. You can stop at any time: nothing is changed then.") },
      ] },
      { title: t("when you want"), note: t("each has a sensible default"), items: [
        { key: "playlists", title: t("Pick the playlists that count as known"), done: s.playlists > 0,
          line: s.playlists > 0 ? plural(s.playlists, "{n} playlist", "{n} playlists") : t("Tracks in the playlists you check count as music you know."),
          action: s.playlists > 0 ? t("pick again|playlists") : t("pick"), blocked: s.harvested ? null : needs("import your Spotify library"),
          detail: t("Your own playlists come first. Your choice is remembered for next time.") },
        { key: "comfort", title: t("Set your comfort zone"), done: true,
          line: `${comfort} · ${t(COMFORT[comfort])}`, action: t("change"), blocked: null,
          detail: t("How far from what you know forkstify may go when it chooses for you, from 5, {cocoon}, to 0, {exploration}. You can change it at any moment while listening, in the header.", { cocoon: t(COMFORT[5]), exploration: t(COMFORT[0]) }) },
        { key: "coverage", title: t("A card for every artist of your library"), done: !!cov && n === 0,
          line: cov ? t("{with} of your {top} most present artists have a card", { with: cov.top_with, top: cov.top }) + (n > 0 ? t(" · {n} more would cover the rest", { n }) : "") : t("A card for each artist of your library."),
          action: n > 0 ? plural(n, "create {n} card", "create {n} cards") : t("check again"), blocked: s.harvested ? null : needs("import your Spotify library"),
          detail: t("A branch can only start from an artist that has a card. You can stop at any time: what is created is kept, and what the hub lacks is fetched behind.") },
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
    <h1 class="sg-h1">{t("setup")}</h1>
    <p class="meta">{t("Redo any step on its own. Nothing else is touched.")}</p>
    {#if !setup}
      <p class="meta">{t("reading where things stand…")}</p>
    {/if}
    {#each groups as g}
      <section class="panel" aria-label={g.title}>
        <h2 class="kick"><b>{g.title}</b> · {g.note}</h2>
        {#each g.items as i}
          <div class="it" class:done={i.done}>
            <span class="ok" role="img" aria-label={i.done ? t("done") : t("to do")}>{#if i.done}<Icon name="check" size={16} />{/if}</span>
            <div class="what">
              <button class="sg-name title" aria-expanded={open === i.key} onclick={() => (open = open === i.key ? null : i.key)}>{i.title}</button>
              <span class="meta small">{i.line}</span>
              {#if redone[i.key]}<span class="small note">{t(redone[i.key] ?? "")}</span>{/if}
            </div>
            {#if i.action}
              <button class="sg-btn sg-btn-s" class:sg-btn-main={!i.done && !i.blocked} disabled={!!i.blocked}
                onclick={() => { if (i.key !== "catalog") doing = i.key; }}>{i.blocked ?? i.action}</button>
            {:else}<span></span>{/if}
            {#if open === i.key}<p class="more meta small">{i.detail}</p>{/if}
            {#if i.key === "coverage" && setup?.harvested}<div class="more"><ToIdentify onchange={refresh} /></div>{/if}
          </div>
        {/each}
      </section>
    {/each}
    {#if route.behind.length}<p><button class="sg-btn sg-btn-main" onclick={back}>{t("back to forkstify")}</button></p>{/if}
  </main>
{/if}

<style>
  .page { width: 100%; max-width: 780px; margin: 0 auto; padding: 0 48px 48px; display: flex; flex-direction: column; gap: 14px; }
  .page > .meta { margin-bottom: 10px; }
  p { margin: 0; }
  .meta { color: var(--ink-quiet); }
  .panel { display: flex; flex-direction: column; padding: 14px 28px 6px; border-radius: var(--radius-l); background: var(--veil-1); border: 1px solid var(--line); }
  .kick { margin: 0; padding-top: 6px; font-size: var(--size-label); font-weight: 400; color: var(--ink-quiet); }
  .kick b { font-weight: 600; color: var(--ink); }
  /* a step: done is a mint ring with its check */
  .it { display: grid; grid-template-columns: 30px minmax(0, 1fr) auto; gap: 4px 16px; align-items: center; padding: 16px 0; }
  .it + .it { border-top: 1px solid var(--line); }
  .ok { width: 30px; height: 30px; border-radius: 50%; border: 1.5px dashed var(--line-strong); display: inline-flex; align-items: center; justify-content: center; }
  .done .ok { border: 0; background: var(--role-playing-tint); color: var(--role-playing); }
  .what { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
  .title { align-self: flex-start; text-align: left; color: var(--ink); }
  .title:hover { color: var(--role-catalog); }
  .note { color: var(--role-yours); }
  .more { grid-column: 2 / 4; max-width: 66ch; }
  .sg-btn:disabled { opacity: .45; cursor: default; }
  section { display: flex; flex-direction: column; }
  @media (max-width: 800px) { .page { padding: 0 24px 24px; } }
</style>

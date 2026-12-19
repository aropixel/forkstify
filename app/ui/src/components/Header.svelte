<script lang="ts">
  // The wordmark, the screens, the search (0061), the comfort dial (0001)
  // — Mix 5's header.
  import { send } from "../lib/frontier";
  import { COMFORT } from "../lib/wording";
  import { go, route } from "../lib/route.svelte";
  import Icon from "./Icon.svelte";
  import Search from "./Search.svelte";
  import { cardOf, said, seen } from "../lib/notices.svelte";
  import { notice as word } from "../lib/wording";
  import { t, plural } from "../lib/i18n/index.svelte";
  import { onMount } from "svelte";
  import { reference, watchReference } from "../lib/reference.svelte";
  let history = $state(false);
  const ago = (d: Date) => {
    const m = Math.floor((Date.now() - d.getTime()) / 60000);
    return m < 1 ? t("now") : m < 60 ? t("{n} min", { n: m }) : t("{n} h", { n: Math.floor(m / 60) });
  };
  // the history's times move on while it is open
  let tick = $state(0);
  $effect(() => {
    if (!history) return;
    const every = setInterval(() => tick++, 30000);
    return () => clearInterval(every);
  });
  function toggle() {
    history = !history;
    seen();
  }
  let { comfort, onkeys }: { comfort: number; onkeys: () => void } = $props();
  const settings = $derived(route.screen.name === "profile" || route.screen.name === "setup" || route.screen.name === "engine");
  // the sync shows only when it failed (0058): a red dot on the gear
  const unsynced = $derived(said.sync && !said.sync.ok ? word(said.sync.notice) : null);
  // the shared catalog has changes to bring in: a quiet dot, the sync's
  // red one first
  onMount(watchReference);
  const news = $derived(!unsynced && reference.behind ? plural(reference.behind, "the shared catalog has {n} change to bring in", "the shared catalog has {n} changes to bring in") : null);
</script>

<svelte:window onkeydown={(e) => { if (history && e.key === "Escape") history = false; }} />
<header>
  <span class="wordmark">forkstify</span>
  <nav aria-label="screens">
    <button class:on={route.screen.name === "home"} aria-current={route.screen.name === "home" ? "page" : undefined}
      onclick={() => go({ name: "home" })}>{t("home")}</button>
    <button class:on={route.screen.name === "listening"} aria-current={route.screen.name === "listening" ? "page" : undefined}
      onclick={() => go({ name: "listening" })}>{t("listening")}</button>
    <button class:on={route.screen.name === "catalog"} aria-current={route.screen.name === "catalog" ? "page" : undefined}
      onclick={() => go({ name: "catalog" })}>{t("my catalog")}</button>
    <button class:on={route.screen.name === "albums"} aria-current={route.screen.name === "albums" ? "page" : undefined}
      onclick={() => go({ name: "albums" })}>{t("albums")}</button>
    <button class:on={route.screen.name === "connections"} aria-current={route.screen.name === "connections" ? "page" : undefined}
      onclick={() => go({ name: "connections" })}>{t("the map")}</button>
    <button class:on={route.screen.name === "patches" || route.screen.name === "patch"} aria-current={route.screen.name === "patches" ? "page" : undefined}
      onclick={() => go({ name: "patches" })}>{t("patches")}</button>
  </nav>
  <div class="find"><Search /></div>
  <div class="tools">
  <button class="sg-ico sg-ico-s tool" class:on={history} aria-haspopup="dialog" aria-expanded={history}
    aria-label={said.unseen ? t("what happened, {n} new", { n: said.unseen }) : t("what happened")} title={t("what happened")} onclick={toggle}>
    <Icon name="history" size={20} stroke={1.8} />{#if said.unseen && !history}<span class="badge" class:bad={said.unseenBad > 0}>{said.unseen > 9 ? "9+" : said.unseen}</span>{/if}</button>
  <button class="sg-ico sg-ico-s tool help" aria-haspopup="dialog" aria-label={t("shortcuts")} title={t("the keyboard's shortcuts")}
    onclick={onkeys}>?</button>
  <!-- the settings, one door (Joel's mockup, 2026-12-06): the profile first (0058) -->
  <button class="sg-ico sg-ico-s tool" class:on={settings} aria-current={settings ? "page" : undefined}
    aria-label={unsynced ? `${t("settings")} — ${t("not synced")}` : news ? `${t("settings")} — ${news}` : t("settings")} title={unsynced ?? news ?? t("settings")}
    onclick={() => go({ name: "profile" })}><Icon name="settings" size={20} stroke={1.8} />{#if unsynced}<span class="dot" aria-hidden="true"></span>{:else if news}<span class="dot news" aria-hidden="true"></span>{/if}</button>
  </div>
  <!-- the comfort zone: six round stops, the current one lit, the ones
       before it tinted (Signal) -->
  <div class="dial" role="group" aria-label={t("comfort zone")}>
    <span class="words">{t("comfort zone")}<b>{t(COMFORT[comfort])}</b></span>
    <span class="stops">
      {#each COMFORT as word, n}
        <button class:before={n < comfort} class:cur={n === comfort}
          aria-label={t("comfort {n}, {word}", { n, word: t(word) })} aria-pressed={n === comfort}
          onclick={() => send({ Comfort: { value: n } })}>{n}</button>
      {/each}
    </span>
  </div>
  {#if history}
    <button class="away" aria-label={t("close what happened")} onclick={() => (history = false)}></button>
    <div class="history sg-pop" role="dialog" aria-label={t("what happened")}>
      <div class="htop"><span class="sg-name">{t("what happened")}</span><span class="small meta">{t("this session · the last 50")}</span></div>
      <div class="hlist">
        {#each said.all as s (s.id)}
          <div class="hrow {s.tone}">
            <span class="tn small meta when">{tick >= 0 ? ago(s.at) : ""}</span>
            <span class="glyph" aria-hidden="true">{#if s.tone === "done"}<Icon name="check" size={16} stroke={1.8} />{:else if s.tone === "work"}<span class="sg-spin"></span>{:else}{({ bad: "!", info: "·" })[s.tone]}{/if}</span>
            <span class="what">{word(s.notice)}</span>
            {#if cardOf(s.notice)}
              {@const slug = cardOf(s.notice)!}
              <button class="sg-btn sg-btn-quiet sg-btn-s card-l" onclick={() => { history = false; go({ name: "artist", slug }); }}>{t("open its card")}</button>
            {/if}
          </div>
        {:else}
          <span class="small meta empty">{t("nothing yet")}</span>
        {/each}
      </div>
    </div>
  {/if}
</header>

<style>
  header { position: relative; display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-6) 22px;
    padding: var(--space-8) 48px; border-bottom: 1px solid var(--line); }
  .wordmark { font-family: var(--font-mono); font-weight: 700; letter-spacing: -.01em; color: var(--ink); }
  nav { display: flex; flex-wrap: wrap; align-items: center; gap: 4px; }
  /* the search gives way before anything wraps */
  .find { flex: 1 1 200px; max-width: 300px; margin-left: auto; }
  nav button { position: relative; padding: 8px 12px; border-radius: var(--radius-pill); color: var(--ink-quiet); }
  nav button:hover { background: var(--veil-2); color: var(--ink); }
  nav button.on { color: var(--ink); font-weight: 600; }
  nav button.on::after { content: ""; position: absolute; left: 12px; right: 12px; bottom: 0; height: 2px; border-radius: 2px; background: var(--grad-journey); }
  .tools { flex: none; display: flex; gap: 2px; }
  .tool { color: var(--ink-quiet); }
  .tool:hover, .tool.on { color: var(--ink); }
  .tool.on { background: var(--veil-2); }
  .help { font-size: var(--size-name); font-weight: 600; }
  .badge { position: absolute; right: -2px; top: -2px; min-width: 16px; height: 16px; padding: 0 4px; border-radius: 8px;
    background: var(--veil-3); color: var(--ink); font-size: 10px; font-weight: 700; line-height: 16px; text-align: center; }
  /* red only when a failure waits among the new lines; violet, a count */
  .badge:not(.bad) { background: var(--role-branch); color: var(--ink-on-light); }
  .badge.bad { background: var(--role-danger); color: var(--ink-on-light); }
  .dot { position: absolute; top: 3px; right: 3px; width: 8px; height: 8px; border-radius: 50%; background: var(--role-danger);
    box-shadow: 0 0 0 2px var(--bg); }
  .dot.news { background: var(--role-catalog); }
  .dial { display: flex; align-items: center; gap: var(--space-8); }
  .words { display: flex; flex-direction: column; font-size: var(--size-label); color: var(--ink-quiet); line-height: 1.25; }
  .words b { font-family: var(--font-display); font-size: var(--size-text); color: var(--role-comfort); }
  .stops { display: flex; gap: 5px; }
  .stops button { width: 22px; height: 22px; border-radius: 50%; border: 1px solid var(--line-strong); font-size: 11px; color: var(--ink-quiet);
    font-variant-numeric: tabular-nums; }
  .stops button:hover { border-color: var(--role-comfort); color: var(--ink); }
  .stops .before { border-color: transparent; background: rgba(92, 225, 230, .16); color: var(--role-comfort); }
  .stops .cur { margin: 0 3px; border-color: transparent; background: var(--role-comfort); color: var(--ink-on-light); font-weight: 700;
    box-shadow: 0 0 0 4px var(--role-comfort-tint), 0 6px 20px rgba(92, 225, 230, .35); }
  .away { position: fixed; inset: 0; z-index: 19; cursor: default; }
  .history { position: absolute; z-index: 20; top: calc(100% - 6px); right: 48px; width: 420px; max-width: calc(100vw - 96px); padding: 16px; overflow: hidden; }
  .htop { display: flex; align-items: baseline; justify-content: space-between; gap: var(--space-8); padding-bottom: var(--space-5); }
  .hlist { max-height: 420px; overflow-y: auto; display: flex; flex-direction: column; }
  .hrow { display: grid; grid-template-columns: 48px 20px minmax(0, 1fr) auto; align-items: center; gap: 0 var(--space-6); padding: 8px 0; line-height: 20px; }
  .glyph { display: flex; justify-content: center; font-weight: 700; }
  .what { min-width: 0; overflow-wrap: anywhere; font-size: var(--size-meta); }
  .done .glyph { color: var(--role-playing); }
  .work .glyph { color: var(--role-branch); }
  .bad .glyph, .bad .what { color: var(--role-danger); }
  .info .glyph, .info .what { color: var(--ink-quiet); }
  .card-l { color: var(--role-catalog); }
  .empty { padding: var(--space-3) 0; }
</style>

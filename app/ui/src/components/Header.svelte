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
  <span class="mono wordmark">forkstify</span>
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
  <Search />
  <div class="tools">
  <button class="gear" class:on={history} aria-haspopup="dialog" aria-expanded={history}
    aria-label={said.unseen ? t("what happened, {n} new", { n: said.unseen }) : t("what happened")} title={t("what happened")} onclick={toggle}>
    <Icon name="history" stroke={1.5} />{#if said.unseen && !history}<span class="mono badge" class:bad={said.unseenBad > 0}>{said.unseen > 9 ? "9+" : said.unseen}</span>{/if}</button>
  <button class="gear mono help" aria-haspopup="dialog" aria-label={t("shortcuts")} title={t("the keyboard's shortcuts")}
    onclick={onkeys}>?</button>
  <!-- the settings, one door (Joel's mockup, 2026-12-06): the profile first (0058) -->
  <button class="gear" class:on={settings} aria-current={settings ? "page" : undefined}
    aria-label={unsynced ? `${t("settings")} — ${t("not synced")}` : news ? `${t("settings")} — ${news}` : t("settings")} title={unsynced ?? news ?? t("settings")}
    onclick={() => go({ name: "profile" })}><Icon name="settings" stroke={1.5} />{#if unsynced}<span class="dot" aria-hidden="true"></span>{:else if news}<span class="dot news" aria-hidden="true"></span>{/if}</button>
  </div>
  <div class="dial" role="group" aria-label={t("comfort zone")}>
    <div class="words">
      <span class="meta">{t("comfort zone")}</span>
      <span class="word">{t(COMFORT[comfort])}</span>
    </div>
    <div class="cells">
      {#each COMFORT as word, n}
        <button class="cz mono" class:fill={n <= comfort} class:cur={n === comfort} class:first={n === 0} class:last={n === 5}
          aria-label={t("comfort {n}, {word}", { n, word: t(word) })} aria-pressed={n === comfort}
          onclick={() => send({ Comfort: { value: n } })}>
          <span class="bar" aria-hidden="true"></span><span class="n">{n}</span>
        </button>
      {/each}
    </div>
  </div>
  {#if history}
    <button class="away" aria-label={t("close what happened")} onclick={() => (history = false)}></button>
    <div class="history" role="dialog" aria-label={t("what happened")}>
      <div class="htop"><span class="bright bold">{t("what happened")}</span><span class="small meta">{t("this session · the last 50")}</span></div>
      <div class="hlist">
        {#each said.all as s (s.id)}
          <div class="hrow {s.tone}">
            <span class="mono small meta when">{tick >= 0 ? ago(s.at) : ""}</span>
            <span class="mono glyph" aria-hidden="true">{({ done: "✓", work: "…", bad: "!", info: "·" })[s.tone]}</span>
            <span class="mono small what">{word(s.notice)}</span>
            {#if cardOf(s.notice)}
              {@const slug = cardOf(s.notice)!}
              <button class="small card-l" onclick={() => { history = false; go({ name: "artist", slug }); }}>{t("open its card")}</button>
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
  .card-l { flex: none; align-self: baseline; color: var(--role-edit); text-decoration: underline; white-space: nowrap; }
  .card-l:hover { opacity: .5; }
  header { position: relative; display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-6) var(--space-9);
    padding: var(--space-6) var(--space-9); border-bottom: var(--border-panel); }
  .wordmark { font-weight: 700; color: var(--text-bright); }
  nav { display: flex; flex-wrap: wrap; align-items: baseline; gap: var(--space-8); flex-grow: 1; }
  nav button { color: var(--text-meta); }
  nav button:hover { opacity: .5; }
  nav button.on { color: var(--text-bright); font-weight: 700; }
  .gear { flex: none; display: inline-flex; align-items: center; justify-content: center; width: 44px; height: 44px;
    border-radius: 6px; color: var(--text-meta); }
  .gear:hover { background: var(--surface-raised); }
  .gear.on { color: var(--text-bright); background: var(--surface-raised); }
  .gear { position: relative; }
  .badge { position: absolute; top: 6px; right: 5px; min-width: 16px; height: 16px; box-sizing: border-box; padding: 0 4px;
    border-radius: 8px; background: var(--surface-raised); color: var(--text-meta); font-size: 11px; font-weight: 700; line-height: 16px;
    box-shadow: 0 0 0 1px var(--text-dim); }
  /* red only when a failure waits among the new lines; the rest, a quiet count */
  .badge.bad { background: var(--role-danger); color: var(--text-on-accent); box-shadow: none; }
  .dot { position: absolute; top: 8px; right: 8px; width: 8px; height: 8px; border-radius: 50%; background: var(--role-danger);
    box-shadow: 0 0 0 2px var(--surface-terminal); }
  .dot.news { background: var(--role-vector); }
  .away { position: fixed; inset: 0; z-index: 19; cursor: default; }
  .history { position: absolute; z-index: 20; top: calc(100% - 6px); right: var(--space-9); width: 460px; max-width: calc(100vw - 2 * var(--space-9));
    box-sizing: border-box; background: var(--surface-panel); border: 1px solid var(--text-dim); border-radius: 8px;
    box-shadow: 0 12px 32px color-mix(in oklab, var(--surface-terminal) 70%, transparent); display: flex; flex-direction: column; overflow: hidden; }
  .htop { display: flex; align-items: baseline; justify-content: space-between; gap: var(--space-8); padding: var(--space-8) var(--space-8) var(--space-5); }
  .bright { color: var(--text-bright); }
  .bold { font-weight: 700; }
  .hlist { max-height: 420px; overflow-y: auto; padding-bottom: var(--space-5); display: flex; flex-direction: column; }
  .hrow { display: flex; align-items: flex-start; gap: var(--space-6); padding: var(--space-3) var(--space-8); line-height: 20px; }
  .when { flex: none; width: 6ch; text-align: right; }
  .glyph { flex: none; width: 18px; text-align: center; font-weight: 700; }
  .what { flex-grow: 1; min-width: 0; overflow-wrap: anywhere; }
  .done .glyph { color: var(--role-playing); }
  .work .glyph { color: var(--role-branch); }
  .bad .glyph, .bad .what { color: var(--role-danger); }
  .info .glyph, .info .what { color: var(--text-meta); }
  .empty { padding: var(--space-3) var(--space-8); }
  .tools { flex: none; display: flex; gap: var(--space-2); }
  .help { font-size: var(--text-lg); font-weight: 700; }
  .dial { display: flex; align-items: center; gap: var(--space-9); }
  .words { display: flex; flex-direction: column; line-height: 1.3; }
  .word { color: var(--role-comfort); font-weight: 700; }
  .cells { display: flex; gap: 2px; }
  .cz { display: flex; flex-direction: column; width: 24px; font-size: var(--text-term); line-height: 18px; color: var(--text-meta); }
  .cz:hover { opacity: .5; }
  .bar { display: block; height: 6px; margin: 6px 0; background: var(--text-dim); }
  .fill .bar { background: var(--role-comfort); }
  .first .bar { border-radius: 3px 0 0 3px; }
  .last .bar { border-radius: 0 3px 3px 0; }
  .n { text-align: center; }
  .cur .n { color: var(--role-comfort); font-weight: 700; }
</style>

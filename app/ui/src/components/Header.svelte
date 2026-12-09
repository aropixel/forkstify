<script lang="ts">
  // The wordmark, the screens, the comfort dial (0001) — Mix 5's header.
  import { send } from "../lib/frontier";
  import { COMFORT } from "../lib/wording";
  import { go, route } from "../lib/route.svelte";
  import Icon from "./Icon.svelte";
  import { said, seen } from "../lib/notices.svelte";
  let history = $state(false);
  const ago = (d: Date) => {
    const m = Math.floor((Date.now() - d.getTime()) / 60000);
    return m < 1 ? "now" : m < 60 ? `${m} min` : `${Math.floor(m / 60)} h`;
  };
  // the history's times move on while it is open
  let tick = $state(0);
  $effect(() => {
    if (!history) return;
    const t = setInterval(() => tick++, 30000);
    return () => clearInterval(t);
  });
  function toggle() {
    history = !history;
    seen();
  }
  let { comfort, profile, onkeys }: { comfort: number; profile: string; onkeys: () => void } = $props();
  const settings = $derived(route.screen.name === "setup" || route.screen.name === "engine");
</script>

<svelte:window onkeydown={(e) => { if (history && e.key === "Escape") history = false; }} />
<header>
  <span class="mono wordmark">forkstify</span>
  <nav aria-label="screens">
    <button class:on={route.screen.name === "home"} aria-current={route.screen.name === "home" ? "page" : undefined}
      onclick={() => go({ name: "home" })}>home</button>
    <button class:on={route.screen.name === "listening"} aria-current={route.screen.name === "listening" ? "page" : undefined}
      onclick={() => go({ name: "listening" })}>listening</button>
    <button class:on={route.screen.name === "catalog"} aria-current={route.screen.name === "catalog" ? "page" : undefined}
      onclick={() => go({ name: "catalog" })}>my catalog</button>
    <button class:on={route.screen.name === "connections"} aria-current={route.screen.name === "connections" ? "page" : undefined}
      onclick={() => go({ name: "connections" })}>my connections</button>
    <span class="meta small">profile {profile}</span>
    {#if said.sync}
      <span class="small meta sync" title={said.sync.text}><span class="dot" class:bad={!said.sync.ok} aria-hidden="true"></span>{said.sync.ok ? "synced" : "not synced"}</span>
    {/if}
  </nav>
  <div class="tools">
  <button class="gear" class:on={history} aria-haspopup="dialog" aria-expanded={history}
    aria-label={said.unseen ? `what happened, ${said.unseen} new` : "what happened"} title="what happened" onclick={toggle}>
    <Icon name="history" stroke={1.5} />{#if said.unseen && !history}<span class="mono badge">{said.unseen > 9 ? "9+" : said.unseen}</span>{/if}</button>
  <button class="gear mono help" aria-haspopup="dialog" aria-label="shortcuts" title="the keyboard's shortcuts"
    onclick={onkeys}>?</button>
  <!-- the settings: setup and the engine, one door (Joel's mockup, 2026-12-06) -->
  <button class="gear" class:on={settings} aria-current={settings ? "page" : undefined} aria-label="settings" title="settings"
    onclick={() => go({ name: "engine" })}><Icon name="settings" stroke={1.5} /></button>
  </div>
  <div class="dial" role="group" aria-label="comfort zone">
    <div class="words">
      <span class="meta">comfort zone</span>
      <span class="word">{COMFORT[comfort]}</span>
    </div>
    <div class="cells">
      {#each COMFORT as word, n}
        <button class="cz mono" class:fill={n <= comfort} class:cur={n === comfort} class:first={n === 0} class:last={n === 5}
          aria-label="comfort {n}, {word}" aria-pressed={n === comfort}
          onclick={() => send({ Comfort: { value: n } })}>
          <span class="bar" aria-hidden="true"></span><span class="n">{n}</span>
        </button>
      {/each}
    </div>
  </div>
  {#if history}
    <button class="away" aria-label="close what happened" onclick={() => (history = false)}></button>
    <div class="history" role="dialog" aria-label="what happened">
      <div class="htop"><span class="bright bold">what happened</span><span class="small meta">this session · the last 50</span></div>
      <div class="hlist">
        {#each said.all as s (s.id)}
          <div class="hrow {s.tone}">
            <span class="mono small meta when">{tick >= 0 ? ago(s.at) : ""}</span>
            <span class="mono glyph" aria-hidden="true">{({ done: "✓", work: "…", bad: "!", info: "·" })[s.tone]}</span>
            <span class="mono small what">{s.text}</span>
          </div>
        {:else}
          <span class="small meta empty">nothing yet</span>
        {/each}
      </div>
    </div>
  {/if}
</header>

<style>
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
    border-radius: 8px; background: var(--role-danger); color: var(--text-on-accent); font-size: 11px; font-weight: 700; line-height: 16px; }
  .sync { display: inline-flex; align-items: center; gap: var(--space-3); }
  .dot { display: inline-block; width: 8px; height: 8px; border-radius: 50%; background: var(--role-playing); }
  .dot.bad { background: var(--role-danger); }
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

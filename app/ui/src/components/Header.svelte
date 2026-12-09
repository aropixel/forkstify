<script lang="ts">
  // The wordmark, the screens, the comfort dial (0001) — Mix 5's header.
  import { send } from "../lib/frontier";
  import { COMFORT } from "../lib/wording";
  import { go, route } from "../lib/route.svelte";
  import Icon from "./Icon.svelte";
  let { comfort, profile, onkeys }: { comfort: number; profile: string; onkeys: () => void } = $props();
  const settings = $derived(route.screen.name === "setup" || route.screen.name === "engine");
</script>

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
  </nav>
  <div class="tools">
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
</header>

<style>
  header { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-6) var(--space-9);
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

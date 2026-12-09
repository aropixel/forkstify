<script lang="ts">
  // The settings' pages, side by side: the profile (0058), setup (0045)
  // and the engine (0050).
  import { go, route } from "../lib/route.svelte";
  import { t } from "../lib/i18n/index.svelte";
  const pages = [{ name: "profile", label: "profile" }, { name: "setup", label: "setup" }, { name: "engine", label: "engine" }] as const;
</script>

<nav aria-label="settings">
  <span class="meta">{t("settings")}</span>
  {#each pages as p}
    <button class="btn small" class:on={route.screen.name === p.name} aria-current={route.screen.name === p.name ? "page" : undefined}
      onclick={() => go({ name: p.name }, true)}>{t(p.label)}</button>
  {/each}
</nav>

<style>
  nav { display: flex; align-items: center; gap: var(--space-3); padding: var(--space-5) var(--space-9); border-bottom: var(--border-panel); }
  .meta { margin-right: var(--space-6); }
  .btn { min-height: 32px; padding: 0 var(--space-5); }
  .on { border-color: var(--text-bright); background: var(--surface-raised); color: var(--text-bright); font-weight: 700; }
</style>

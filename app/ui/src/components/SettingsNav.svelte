<script lang="ts">
  // The settings' pages, side by side: the profile (0058), setup (0045)
  // and the engine (0050).
  import { go, route } from "../lib/route.svelte";
  import { t } from "../lib/i18n/index.svelte";
  const pages = [{ name: "profile", label: "profile" }, { name: "setup", label: "setup" }, { name: "engine", label: "engine" }] as const;
</script>

<nav aria-label="settings">
  <span class="sg-kick">{t("settings")}</span>
  <span class="sg-tabs tabs">
    {#each pages as p}
      <button class:on={route.screen.name === p.name} aria-current={route.screen.name === p.name ? "page" : undefined}
        onclick={() => go({ name: p.name }, true)}>{t(p.label)}</button>
    {/each}
  </span>
</nav>

<style>
  nav { display: flex; align-items: flex-end; gap: var(--space-9); padding: var(--space-6) 48px 0; }
  .sg-kick { padding-bottom: 12px; }
  .tabs { flex-grow: 1; }
</style>

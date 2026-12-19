<script lang="ts">
  // The keys, in a dialog (`?`), as the mockup "mix, shortcuts open"
  // draws them — the table itself is `lib/keys.ts`, the terminal's
  // grammar (`docs/keybindings.md`).
  import { onMount } from "svelte";
  import { TABLE } from "../lib/keys";
  import { t } from "../lib/i18n/index.svelte";
  let { onclose }: { onclose: () => void } = $props();
  let closer = $state<HTMLButtonElement | null>(null);
  onMount(() => {
    closer?.focus();
    const esc = (e: KeyboardEvent) => (e.key === "Escape" || e.key === "?") && onclose();
    window.addEventListener("keydown", esc);
    return () => window.removeEventListener("keydown", esc);
  });
</script>

<div class="scrim">
  <button class="away sg-scrim" aria-label={t("close")} onclick={onclose}></button>
  <div class="dialog sg-dialog" role="dialog" aria-modal="true" aria-labelledby="keys-title">
    <div class="top">
      <div class="col">
        <h2 id="keys-title" class="sg-title">{t("shortcuts")}</h2>
        <span class="small meta">{t("a first key picks what you act on, the next one says what to do — on what plays")}</span>
      </div>
      <button class="sg-btn" bind:this={closer} onclick={onclose}>{t("close")}</button>
    </div>
    <div class="groups">
      {#each TABLE as group}
        <div class="group">
          <div class="row head">{#if group.title}<kbd class="sg-key">{group.title}</kbd>{/if}<span>{t(group.word)}</span></div>
          {#each group.keys as k}
            <div class="row"><kbd class="sg-key">{k.keys}</kbd><span class="small">{t(k.does)}</span></div>
          {/each}
        </div>
      {/each}
    </div>
  </div>
</div>

<style>
  .scrim { position: fixed; inset: 0; z-index: 50; padding: var(--space-9); display: flex; align-items: flex-start; justify-content: center; overflow-y: auto; }
  .away { width: 100%; height: 100%; cursor: default; }
  .dialog { position: relative; margin-top: 80px; width: 100%; max-width: 760px; gap: var(--space-9); }
  .top { display: flex; align-items: flex-start; justify-content: space-between; gap: var(--space-9); }
  .col { display: flex; flex-direction: column; gap: 4px; }
  h2 { margin: 0; }
  .meta { color: var(--ink-quiet); }
  .groups { display: grid; grid-template-columns: repeat(auto-fill, minmax(300px, 1fr)); gap: var(--space-9); }
  .group { display: flex; flex-direction: column; gap: 6px; }
  .row { display: flex; align-items: center; gap: var(--space-6); }
  .head { font-family: var(--font-display); font-weight: 600; color: var(--ink); margin-bottom: 2px; }
  kbd { min-width: 56px; }
  .head kbd { min-width: 0; color: var(--role-branch); border-color: var(--role-branch); }
</style>

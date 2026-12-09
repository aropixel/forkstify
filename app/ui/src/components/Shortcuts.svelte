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
  <button class="away" aria-label={t("close")} onclick={onclose}></button>
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="keys-title">
    <div class="top">
      <div class="col">
        <h2 id="keys-title">{t("shortcuts")}</h2>
        <span class="small meta">{t("a first key picks what you act on, the next one says what to do — on what plays")}</span>
      </div>
      <button class="btn" bind:this={closer} onclick={onclose}>{t("close")}</button>
    </div>
    <div class="groups">
      {#each TABLE as group}
        <div class="group">
          <div class="row head">{#if group.title}<kbd class="mono">{group.title}</kbd>{/if}<span>{t(group.word)}</span></div>
          {#each group.keys as k}
            <div class="row"><kbd class="mono">{k.keys}</kbd><span class="small">{t(k.does)}</span></div>
          {/each}
        </div>
      {/each}
    </div>
  </div>
</div>

<style>
  .scrim { position: fixed; inset: 0; z-index: 50; box-sizing: border-box; padding: var(--space-9);
    display: flex; align-items: flex-start; justify-content: center; overflow-y: auto; }
  .away { position: fixed; inset: 0; width: 100%; height: 100%; cursor: default;
    background: color-mix(in oklab, var(--surface-terminal) 75%, transparent); }
  .dialog { position: relative; margin-top: 80px; width: 100%; max-width: 760px; box-sizing: border-box; padding: var(--space-9);
    background: var(--surface-panel); border: 1px solid var(--text-dim); border-radius: 8px;
    display: flex; flex-direction: column; gap: var(--space-8); }
  .top { display: flex; align-items: flex-start; justify-content: space-between; gap: var(--space-9); }
  .col { display: flex; flex-direction: column; }
  h2 { margin: 0; font-size: var(--text-xl); color: var(--text-bright); }
  .meta { color: var(--text-meta); }
  .groups { display: grid; grid-template-columns: repeat(auto-fill, minmax(300px, 1fr)); gap: var(--space-8) var(--space-9); }
  .group { display: flex; flex-direction: column; gap: var(--space-2); }
  .row { display: flex; align-items: baseline; gap: var(--space-6); }
  .head { font-weight: 700; color: var(--text-bright); margin-bottom: var(--space-2); }
  kbd { min-width: 64px; padding: 0 var(--space-3); border: 1px solid var(--text-dim); border-radius: 4px; color: var(--text-bright);
    font-size: var(--text-term); text-align: center; }
  .head kbd { min-width: 0; color: var(--role-branch); border-color: var(--role-branch); }
</style>

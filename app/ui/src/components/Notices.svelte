<script lang="ts">
  // The corner where the session speaks (mockup "Notices", Joel,
  // 2026-12-09): over the page, never in its flow — the bar at the bottom
  // it replaces hid what one was reading.
  import { send } from "../lib/frontier";
  import { cardOf, close, said } from "../lib/notices.svelte";
  import { go } from "../lib/route.svelte";
  import { notice as word } from "../lib/wording";
  import { t } from "../lib/i18n/index.svelte";

  const up = $derived(said.all.filter((s) => s.shown).reverse());
  const MARK = { done: "✓", work: "", bad: "!", info: "·" };
</script>

<div class="corner" aria-live="polite">
  {#each up as s (s.id)}
    <div class="toast {s.tone}" role={s.tone === "bad" ? "alert" : "status"}>
      <span class="mono glyph" aria-hidden="true">
        {#if s.tone === "work"}<svg class="spin" viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor"
          stroke-width="2" stroke-linecap="round"><path d="M8 2a6 6 0 1 1-6 6"></path></svg>{:else}{MARK[s.tone]}{/if}
      </span>
      <div class="text">
        <span class="mono small bright">{word(s.notice)}</span>
        {#if s.tone === "work"}<span class="small meta">{t("you can go on; it says when it is done")}</span>{/if}
        {#if s.tone === "bad"}<span class="small meta">{t("stays until you close it · in the history too")}</span>{/if}
      </div>
      {#if cardOf(s.notice)}
        {@const slug = cardOf(s.notice)!}
        <button class="act small" onclick={() => { go({ name: "artist", slug }); close(s.id); }}>{t("open its card")}</button>
      {/if}
      {#if s.undo}
        {@const undo = s.undo}
        <button class="act small" onclick={() => { send(undo); close(s.id); }}>{t("undo")}</button>
      {/if}
      {#if s.tone !== "done"}<button class="x" aria-label={t("close")} title={t("close")} onclick={() => close(s.id)}>×</button>{/if}
      {#if s.tone === "done"}<span class="life" aria-hidden="true"></span>{/if}
    </div>
  {/each}
</div>

<style>
  .corner { position: fixed; right: var(--space-9); bottom: var(--space-9); z-index: 30; display: flex; flex-direction: column;
    align-items: flex-end; gap: var(--space-5); pointer-events: none; }
  .toast { pointer-events: auto; position: relative; overflow: hidden; width: 400px; max-width: calc(100vw - 2 * var(--space-9));
    box-sizing: border-box; display: flex; align-items: flex-start; gap: var(--space-6);
    padding: var(--space-6) var(--space-6) var(--space-6) var(--space-8); background: var(--surface-raised);
    border: 1px solid var(--text-dim); border-radius: 8px; box-shadow: 0 8px 24px color-mix(in oklab, var(--surface-terminal) 60%, transparent); }
  .toast.bad { border-color: var(--role-danger); }
  .glyph { flex: none; width: 18px; line-height: 22px; text-align: center; font-weight: 700; }
  .done .glyph { color: var(--role-playing); }
  .work .glyph { color: var(--role-branch); }
  .bad .glyph { color: var(--role-danger); }
  .info .glyph { color: var(--text-meta); }
  .spin { display: block; margin: 3px auto 0; animation: turn 1s linear infinite; }
  @keyframes turn { to { transform: rotate(360deg); } }
  .text { flex-grow: 1; min-width: 0; display: flex; flex-direction: column; gap: 2px; line-height: 22px; overflow-wrap: anywhere; }
  .bright { color: var(--text-bright); }
  .act { flex: none; min-height: 28px; padding: 0 var(--space-5); border-radius: 6px; color: var(--role-edit); font-weight: 700; }
  .act:hover, .x:hover { background: var(--surface-panel); }
  .x { flex: none; width: 28px; height: 28px; border-radius: 6px; color: var(--text-bright); font-size: var(--text-lg); line-height: 1; }
  /* the time a gesture done stays: the same 5 s as lib/notices */
  .life { position: absolute; left: 0; bottom: 0; height: 2px; width: 100%; background: var(--text-dim); animation: life 5s linear forwards; }
  @keyframes life { to { width: 0; } }
</style>

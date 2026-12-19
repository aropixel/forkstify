<script lang="ts">
  // While it loads (Signal 3): a list's rows keep their shape — a cover,
  // a name and a line under it, a block on the right —, and what is being
  // read is said for whoever cannot see the shimmer.
  import { t } from "../lib/i18n/index.svelte";

  let { rows = 6, label = "", round = false, count = null }:
    { rows?: number; label?: string; round?: boolean; count?: { done: number; total: number } | null } = $props();
  /** The name's width, varied row to row so the list does not read as a grid. */
  const WIDTHS = [60, 40, 52, 34, 58, 46];
</script>

<div class="sk" role="status" aria-live="polite" aria-busy="true">
  <span class="hidden">{label || t("loading")}</span>
  {#each Array.from({ length: rows }, (_, i) => i) as i}
    <div class="sg-lr row" aria-hidden="true">
      <i class="sg-sk sg-sk-cv" class:sg-sk-round={round}></i>
      <div class="col"><i class="sg-sk" style="width:{WIDTHS[i % WIDTHS.length]}%"></i><i class="sg-sk" style="width:30%"></i></div>
      <i class="sg-sk"></i>
    </div>
  {/each}
  {#if label}
    <div class="foot" aria-hidden="true">
      <span class="small meta">{label}</span>
      {#if count && count.total > 0}
        <span class="sg-prog"><i style="width:{Math.min(100, (count.done / count.total) * 100)}%"></i></span>
        <span class="small tn">{t("{done} of {total}", { done: count.done, total: count.total })}</span>
      {/if}
    </div>
  {/if}
</div>

<style>
  .sk { display: flex; flex-direction: column; }
  .row { grid-template-columns: 44px minmax(0, 1fr) 120px; }
  .row:hover { background: none !important; }
  .col { display: flex; flex-direction: column; gap: 8px; }
  .hidden { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  .foot { display: flex; align-items: center; gap: 12px; padding: 12px 12px 0; }
</style>

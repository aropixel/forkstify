<script lang="ts">
  // A list's column title that sorts by it (Joel, 2026-12-12): a click
  // sorts by the column, a second click turns the order round.
  import { t } from "../lib/i18n/index.svelte";
  let { label, on, desc, onclick }: { label: string; on: boolean; desc: boolean; onclick: () => void } = $props();
</script>

<span class="head" aria-sort={on ? (desc ? "descending" : "ascending") : undefined}>
  <button class:on title={t("sort by {column}", { column: label })} {onclick}>{label}<span class="arrow" aria-hidden="true">{on ? (desc ? "▼" : "▲") : ""}</span></button>
</span>

<style>
  .head { display: inline-flex; min-width: 0; }
  button { display: inline-flex; align-items: center; gap: 4px; color: inherit; white-space: nowrap; }
  button:hover { color: var(--text-bright); }
  button.on { color: var(--text-bright); font-weight: 700; }
  .arrow { display: inline-block; min-width: 1ch; font-size: 9px; color: var(--role-branch); }
</style>

<script lang="ts">
  // A closeness, 1 to 5, as segments — coloured by where it comes from.
  let { value, kind = "cat" }: { value: number; kind?: "cat" | "vec" | "aud" | "mine" } = $props();
  import { t } from "../lib/i18n/index.svelte";
</script>

<span class="gauge {kind}" role="img" aria-label={t("closeness {value} of 5", { value })} title={t("closeness {value} of 5", { value })}>
  {#each [1, 2, 3, 4, 5] as i}<span class="s" class:on={i <= value}></span>{/each}
</span>

<style>
  .gauge { flex: none; display: inline-flex; gap: 2px; vertical-align: -1px; }
  .s { display: block; width: 5px; height: 12px; border-radius: 2px; background: var(--veil-3); }
  .cat .on { background: var(--role-catalog); }
  .vec .on { background: var(--role-comfort); }
  .aud .on { background: var(--ink-quiet); }
  .mine .on { background: var(--role-yours); }
</style>

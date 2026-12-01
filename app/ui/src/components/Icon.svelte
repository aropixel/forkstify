<script lang="ts">
  import { ICONS } from "../lib/icons";
  let { name, size = 22 }: { name: keyof typeof ICONS; size?: number } = $props();
</script>

<svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"
  stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">{@html ICONS[name]}</svg>

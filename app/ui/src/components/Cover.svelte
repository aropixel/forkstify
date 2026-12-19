<script lang="ts">
  // A cover, or — none known yet — the name's initials on a gradient, a
  // disc when there is no name either. Artists are round, so they are
  // never confused with albums (Signal).
  import Icon from "./Icon.svelte";
  import { initials, tint } from "../lib/placeholder";
  let { url, size, alt = "", name = null, round = false }:
    { url: string | null; size: number; alt?: string; name?: string | null; round?: boolean } = $props();
  const radius = $derived(round ? "50%" : size >= 200 ? "20px" : size >= 120 ? "16px" : size >= 64 ? "10px" : size <= 32 ? "6px" : "8px");
</script>

<span class="cover" class:lifted={size >= 120}
  style="width:{size}px;height:{size}px;border-radius:{radius};font-size:{Math.round(size * 0.3)}px;{!url && name ? `background:${tint(name)}` : ''}">
  {#if url}<img src={url} {alt} loading="lazy" />{:else if name}<span aria-hidden="true">{initials(name)}</span>{:else}<Icon name="disc" size={Math.round(size * 0.5)} />{/if}
</span>

<style>
  /* covers are the only images: soft corners, and a shadow from 120 up */
  .cover { display: flex; flex: none; align-items: center; justify-content: center; overflow: hidden;
    background: linear-gradient(135deg, #232846, #3B2F74); color: rgba(255, 255, 255, .55);
    font-family: var(--font-display); font-weight: 700; letter-spacing: var(--track-tight); }
  .lifted { box-shadow: 0 14px 34px rgba(0, 0, 0, .5); }
  img { display: block; width: 100%; height: 100%; object-fit: cover; }
</style>

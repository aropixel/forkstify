<script lang="ts">
  // An album cover, or a disc when none is known yet.
  import Icon from "./Icon.svelte";
  let { url, size, alt = "" }: { url: string | null; size: number; alt?: string } = $props();
</script>

<span class="cover" style="width:{size}px;height:{size}px;{size >= 120 ? `border-radius:${size >= 200 ? 20 : 16}px;box-shadow:0 14px 34px rgba(0,0,0,.5)` : size >= 64 ? 'border-radius:10px' : size <= 32 ? 'border-radius:6px' : ''}">
  {#if url}<img src={url} {alt} loading="lazy" />{:else}<Icon name="disc" size={Math.round(size * 0.5)} />{/if}
</span>

<style>
  /* covers are the only images: soft corners, and a shadow from 120 up */
  .cover { display: flex; flex: none; align-items: center; justify-content: center; overflow: hidden;
    border-radius: var(--radius-s); background: linear-gradient(135deg, #232846, #3B2F74); color: var(--ink-quiet); }
  img { display: block; width: 100%; height: 100%; object-fit: cover; }
</style>

<script lang="ts">
  // An album cover, or a disc when none is known yet.
  import Icon from "./Icon.svelte";
  let { url, size, alt = "" }: { url: string | null; size: number; alt?: string } = $props();
</script>

<span class="cover" style="width:{size}px;height:{size}px">
  {#if url}<img src={url} {alt} loading="lazy" />{:else}<Icon name="disc" size={Math.round(size * 0.5)} />{/if}
</span>

<style>
  .cover { display: flex; flex: none; align-items: center; justify-content: center; overflow: hidden;
    border-radius: 6px; background: var(--surface-raised); color: var(--text-dim); }
  img { display: block; width: 100%; height: 100%; object-fit: cover; }
</style>

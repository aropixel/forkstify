<script lang="ts">
  // One release of a discography, as a tile: cover, title, year and kind,
  // and what the engine draws from it.
  import type { Release } from "../lib/bindings/Release";
  import { go } from "../lib/route.svelte";
  import Cover from "./Cover.svelte";
  import { t, plural } from "../lib/i18n/index.svelte";
  let { slug, release, here = false }: { slug: string; release: Release; here?: boolean } = $props();
  const draws = $derived(
    release.tops || release.liked
      ? [release.tops && plural(release.tops, "{n} top", "{n} tops"), release.liked && plural(release.liked, "{n} liked", "{n} liked|many")].filter(Boolean).join(" · ")
      : t("long tail"),
  );
</script>

<button class="tile" class:here onclick={() => go({ name: "album", slug, title: release.title })}>
  <Cover url={release.cover} name={release.title} size={120} alt="" />
  <span class="sg-name t">{release.title}</span>
  <span class="small meta">{release.year ?? "—"} · {t(release.single ? "single / EP" : "album")}</span>
  {#if !here}<span class="tag" class:top={release.tops || release.liked}>{draws}</span>{/if}
</button>

<style>
  /* the tile fills its column: the cover square, soft corners */
  .tile { display: flex; flex-direction: column; gap: 4px; min-width: 0; text-align: left; }
  .tile :global(.cover) { width: 100% !important; height: auto !important; aspect-ratio: 1; border-radius: 12px !important; margin-bottom: 6px;
    transition: transform var(--dur) ease, box-shadow var(--dur) ease; }
  .tile:hover :global(.cover) { transform: translateY(-2px); box-shadow: 0 16px 40px rgba(0, 0, 0, .45), 0 0 0 2px var(--line-strong); }
  .tile:hover .t { color: var(--role-catalog); }
  .here :global(.cover) { box-shadow: 0 0 0 2px var(--bg), 0 0 0 4px var(--role-playing); }
  .t { color: var(--ink); overflow-wrap: anywhere; line-height: 1.3; }
  .meta { color: var(--ink-quiet); }
  .tag { font-size: var(--size-label); color: var(--ink-faint); }
  .tag.top { color: var(--role-playing); font-weight: 600; }
</style>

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
  <Cover url={release.cover} size={120} alt="" />
  <span class="mono t">{release.title}</span>
  <span class="small meta">{release.year ?? "—"} · {t(release.single ? "single / EP" : "album")}</span>
  {#if !here}<span class="mono small" class:top={release.tops || release.liked}>{draws}</span>{/if}
</button>

<style>
  .tile { width: 120px; display: flex; flex-direction: column; gap: 2px; text-align: left; }
  .tile:hover { opacity: .7; }
  .here :global(.cover) { outline: 2px solid var(--role-playing); outline-offset: 2px; }
  .t { font-weight: 700; color: var(--text-bright); margin-top: var(--space-3); overflow-wrap: anywhere; }
  .meta { color: var(--text-meta); }
  .top { color: var(--role-playing); }
  .small:not(.top):not(.meta) { color: var(--role-vector); }
</style>

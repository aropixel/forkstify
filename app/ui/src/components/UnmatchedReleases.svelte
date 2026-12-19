<script lang="ts">
  // The releases of a discography the match left without a Spotify album
  // (0059): after the ones that play, dimmed, not playable, each with a
  // button to paste its album's link.
  import type { Unmatched } from "../lib/bindings/Unmatched";
  import { send } from "../lib/frontier";
  import Cover from "./Cover.svelte";
  import ReleaseAlbumEditor from "./ReleaseAlbumEditor.svelte";
  import { t, plural } from "../lib/i18n/index.svelte";

  let { slug, unmatched, onchange }: { slug: string; unmatched: Unmatched[]; onchange: () => void } = $props();
  let open = $state<Unmatched | null>(null);

  async function paste(release: Unmatched, link: string) {
    open = null;
    await send({ SetReleaseAlbum: { slug, release: release.mbid, spotify: link } });
    onchange();
  }
</script>

{#if unmatched.length}
  <div class="head"><h3>{t("not found on Spotify")}</h3>
    <span class="small meta">{plural(unmatched.length, "{n} release the match missed · it does not play", "{n} releases the match missed · they do not play")}</span></div>
  <div class="tiles">
    {#each unmatched as release}
      <div class="tile">
        <span class="dim"><Cover url={null} name={release.title} size={120} alt="" /></span>
        <span class="sg-name t">{release.title}</span>
        <span class="small meta">{release.year ?? "—"} · {t(release.single ? "single / EP" : "album")}</span>
        <button class="sg-btn sg-btn-s paste" title={t("paste its Spotify album link")} onclick={() => (open = release)}>{t("paste its Spotify link")}</button>
      </div>
    {/each}
  </div>
{/if}
{#if open}
  {@const release = open}
  <ReleaseAlbumEditor title={release.title} spotify={release.spotify} oncancel={() => (open = null)} onsubmit={(link) => paste(release, link)} />
{/if}

<style>
  .head { display: flex; flex-direction: column; gap: 2px; margin: 28px 0 14px; padding-top: 20px; border-top: 1px solid var(--line); }
  h3 { margin: 0; font-family: var(--font-display); font-weight: 600; font-size: var(--size-text); color: var(--ink-quiet); }
  .tiles { display: grid; grid-template-columns: repeat(auto-fill, minmax(120px, 1fr)); gap: 22px 18px; }
  .tile { display: flex; flex-direction: column; gap: 4px; min-width: 0; }
  .dim { display: block; opacity: .45; filter: grayscale(.6); }
  .dim :global(.cover) { width: 100% !important; height: auto !important; aspect-ratio: 1; border-radius: 12px !important; margin-bottom: 6px; }
  .t { color: var(--ink-quiet); overflow-wrap: anywhere; line-height: 1.3; }
  .meta { color: var(--ink-quiet); }
  .paste { align-self: flex-start; margin-top: 6px; }
</style>

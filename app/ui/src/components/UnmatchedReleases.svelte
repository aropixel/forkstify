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
        <span class="dim"><Cover url={null} size={120} alt="" /></span>
        <span class="mono t">{release.title}</span>
        <span class="small meta">{release.year ?? "—"} · {t(release.single ? "single / EP" : "album")}</span>
        <button class="btn paste" title={t("paste its Spotify album link")} onclick={() => (open = release)}>{t("paste its Spotify link")}</button>
      </div>
    {/each}
  </div>
{/if}
{#if open}
  {@const release = open}
  <ReleaseAlbumEditor title={release.title} spotify={release.spotify} oncancel={() => (open = null)} onsubmit={(link) => paste(release, link)} />
{/if}

<style>
  .head { display: flex; flex-direction: column; margin: var(--space-8) 0 var(--space-5); }
  h3 { margin: 0; font-size: var(--text-lg); color: var(--text-meta); }
  .tiles { display: flex; flex-wrap: wrap; gap: var(--space-9) var(--space-8); }
  .tile { width: 120px; display: flex; flex-direction: column; gap: 2px; }
  .dim { opacity: .5; }
  .t { font-weight: 700; color: var(--text-meta); margin-top: var(--space-3); overflow-wrap: anywhere; }
  .meta { color: var(--text-meta); }
  .paste { margin-top: var(--space-3); font-size: var(--text-term); }
</style>

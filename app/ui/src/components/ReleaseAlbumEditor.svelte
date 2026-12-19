<script lang="ts">
  // A release's Spotify album, pasted by hand (0059; Joel, 2026-12-09):
  // the album's link — or its spotify:album: address, or the bare id. It is
  // written into the discography and the artist matched again, as a card's
  // Spotify id is (IdsEditor).
  import { onMount } from "svelte";
  import Dialog from "./Dialog.svelte";
  import { t } from "../lib/i18n/index.svelte";

  let { title, spotify, onsubmit, oncancel }: {
    title: string;
    /** The album the file already names for it, if any. */
    spotify: string | null;
    onsubmit: (link: string) => void;
    oncancel: () => void;
  } = $props();

  let link = $state("");
  let field = $state<HTMLInputElement | null>(null);

  onMount(() => field?.focus());
  const submit = (e: SubmitEvent) => {
    e.preventDefault();
    if (link.trim()) onsubmit(link.trim());
  };
</script>

<Dialog id="album-title" title={t("which album is {title} on Spotify?", { title })} sub={t("paste the album's link from Spotify — or its bare id.")}
  width={560} hint={t("written into the artist's discography and committed; the album then plays as this release")} onsubmit={submit} {oncancel}>
  <div class="sg-fld">
    <label class="sg-label" for="album-sp">Spotify</label>
    <input id="album-sp" class="sg-in mono" type="text" placeholder="https://open.spotify.com/album/…" bind:value={link} bind:this={field} />
    <span class="small meta">{t("now:")} <span class="mono">{spotify ?? t("none")}</span></span>
  </div>
  {#snippet footer()}
    <button type="submit" class="sg-btn sg-btn-main" disabled={!link.trim()}>{t("save")}</button>
    <button type="button" class="sg-btn sg-btn-quiet" onclick={oncancel}>{t("cancel")}</button>
  {/snippet}
</Dialog>

<style>
  .meta { color: var(--ink-quiet); }
</style>

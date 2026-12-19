<script lang="ts">
  // Who an artist is, pasted by hand (Joel, 2026-12-04): a link to their
  // MusicBrainz page, a link to their Spotify page — or the bare ids. On a
  // card, Spotify's is written in and its discography matched again;
  // another MusicBrainz artist makes the card again. On a preview, the
  // card is drafted again from them.
  import { onMount } from "svelte";
  import { openArtist } from "../lib/frontier";
  import Dialog from "./Dialog.svelte";
  import { t } from "../lib/i18n/index.svelte";

  let { name, mbid, spotify, consequence, onsubmit, oncancel }: {
    name: string;
    mbid: string | null;
    spotify: string | null;
    /** What saving does, in one sentence. */
    consequence: string;
    onsubmit: (ids: { musicbrainz: string | null; spotify: string | null }) => void;
    oncancel: () => void;
  } = $props();

  let musicbrainz = $state("");
  let spotifyLink = $state("");
  let first = $state<HTMLInputElement | null>(null);

  onMount(() => first?.focus());
  const filled = $derived(musicbrainz.trim() !== "" || spotifyLink.trim() !== "");
  const submit = (e: SubmitEvent) => {
    e.preventDefault();
    if (filled) onsubmit({ musicbrainz: musicbrainz.trim() || null, spotify: spotifyLink.trim() || null });
  };
</script>

<Dialog id="ids-title" title={t("who is {name}?", { name })} sub={t("paste a link to their page — or the bare id. Leave a field empty to keep it.")}
  width={560} hint={consequence} onsubmit={submit} {oncancel}>
  <div class="sg-fld">
    <label class="sg-label" for="ids-mb">MusicBrainz</label>
    <input id="ids-mb" class="sg-in mono" type="text" placeholder="https://musicbrainz.org/artist/…" bind:value={musicbrainz} bind:this={first} />
    <span class="small meta">{t("now:")} {#if mbid}<button type="button" class="link" onclick={() => openArtist("musicbrainz", mbid!)}>{mbid}</button>{:else}{t("none")}{/if}</span>
  </div>
  <div class="sg-fld">
    <label class="sg-label" for="ids-sp">Spotify</label>
    <input id="ids-sp" class="sg-in mono" type="text" placeholder="https://open.spotify.com/artist/…" bind:value={spotifyLink} />
    <span class="small meta">{t("now:")} {#if spotify}<button type="button" class="link" onclick={() => openArtist("spotify", spotify!)}>{spotify}</button>{:else}{t("none")}{/if}</span>
  </div>
  {#snippet footer()}
    <button type="submit" class="sg-btn sg-btn-main" disabled={!filled}>{t("save")}</button>
    <button type="button" class="sg-btn sg-btn-quiet" onclick={oncancel}>{t("cancel")}</button>
  {/snippet}
</Dialog>

<style>
  .meta { color: var(--ink-quiet); }
  .link { color: var(--role-catalog); text-decoration: underline; text-underline-offset: 3px; font-family: var(--font-mono); }
</style>

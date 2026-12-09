<script lang="ts">
  // Who an artist is, pasted by hand (Joel, 2026-12-04): a link to their
  // MusicBrainz page, a link to their Spotify page — or the bare ids. On a
  // card, Spotify's is written in and its discography matched again;
  // another MusicBrainz artist makes the card again. On a preview, the
  // card is drafted again from them.
  import { onMount } from "svelte";
  import { openArtist } from "../lib/frontier";
  import Icon from "./Icon.svelte";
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

  onMount(() => {
    first?.focus();
    const esc = (e: KeyboardEvent) => e.key === "Escape" && oncancel();
    window.addEventListener("keydown", esc);
    return () => window.removeEventListener("keydown", esc);
  });
  const filled = $derived(musicbrainz.trim() !== "" || spotifyLink.trim() !== "");
  const submit = (e: SubmitEvent) => {
    e.preventDefault();
    if (filled) onsubmit({ musicbrainz: musicbrainz.trim() || null, spotify: spotifyLink.trim() || null });
  };
</script>

<div class="scrim">
  <button class="away" aria-label={t("close without saving")} onclick={oncancel}></button>
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="ids-title"><form class="inner" onsubmit={submit}>
    <div class="top">
      <div class="col">
        <h2 id="ids-title">{t("who is {name}?", { name })}</h2>
        <span class="small meta">{t("paste a link to their page — or the bare id. Leave a field empty to keep it.")}</span>
      </div>
      <button type="button" class="ico" aria-label={t("close")} title={t("close")} onclick={oncancel}><Icon name="close" /></button>
    </div>

    <div class="col field">
      <label for="ids-mb">MusicBrainz</label>
      <span class="small meta">{t("now:")} {#if mbid}<button type="button" class="link" onclick={() => openArtist("musicbrainz", mbid!)}>{mbid}</button>{:else}{t("none")}{/if}</span>
      <input id="ids-mb" class="in mono" type="text" placeholder="https://musicbrainz.org/artist/…" bind:value={musicbrainz} bind:this={first} />
    </div>
    <div class="col field">
      <label for="ids-sp">Spotify</label>
      <span class="small meta">{t("now:")} {#if spotify}<button type="button" class="link" onclick={() => openArtist("spotify", spotify!)}>{spotify}</button>{:else}{t("none")}{/if}</span>
      <input id="ids-sp" class="in mono" type="text" placeholder="https://open.spotify.com/artist/…" bind:value={spotifyLink} />
    </div>

    <div class="row">
      <button type="submit" class="btn primary" disabled={!filled}>{t("save")}</button>
      <button type="button" class="btn" onclick={oncancel}>{t("cancel")}</button>
      <span class="small meta">{consequence}</span>
    </div>
  </form></div>
</div>

<style>
  .scrim { position: fixed; inset: 0; z-index: 50; box-sizing: border-box; padding: var(--space-9);
    display: flex; align-items: flex-start; justify-content: center; overflow-y: auto; }
  .away { position: fixed; inset: 0; width: 100%; height: 100%; cursor: default;
    background: color-mix(in oklab, var(--surface-terminal) 75%, transparent); }
  .dialog { position: relative; margin-top: 120px; width: 100%; max-width: 600px; box-sizing: border-box; padding: var(--space-9);
    background: var(--surface-panel); border: 1px solid var(--text-dim); border-radius: 8px;
    display: flex; flex-direction: column; gap: var(--space-8); }
  .inner { display: contents; }
  .top { display: flex; align-items: flex-start; justify-content: space-between; gap: var(--space-9); }
  h2 { margin: 0; font-size: var(--text-xl); line-height: var(--leading-tight); color: var(--text-bright); }
  .col { display: flex; flex-direction: column; min-width: 0; }
  .field { gap: var(--space-3); }
  .field > label { font-weight: 700; color: var(--text-bright); }
  .meta { color: var(--text-meta); }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-3) var(--space-6); }
  .in { width: 100%; height: 44px; box-sizing: border-box; padding: 0 var(--space-6); background: var(--surface-terminal);
    color: var(--text-bright); border: 1px solid var(--text-dim); border-radius: 6px; }
  .ico { width: 44px; height: 44px; border-radius: 6px; display: inline-flex; align-items: center; justify-content: center; color: var(--text-bright); flex: none; }
  .ico:hover { background: var(--surface-raised); }
  .primary { background: var(--role-branch); border-color: var(--role-branch); color: var(--text-on-accent); font-weight: 700; }
  .primary:hover { background: var(--role-branch); opacity: .7; }
  .link { color: var(--role-edit); text-decoration: underline; }
  button:disabled { opacity: .4; cursor: default; }
</style>

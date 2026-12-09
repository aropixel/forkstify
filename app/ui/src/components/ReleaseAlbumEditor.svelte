<script lang="ts">
  // A release's Spotify album, pasted by hand (0059; Joel, 2026-12-09):
  // the album's link — or its spotify:album: address, or the bare id. It is
  // written into the discography and the artist matched again, as a card's
  // Spotify id is (IdsEditor).
  import { onMount } from "svelte";
  import Icon from "./Icon.svelte";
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

  onMount(() => {
    field?.focus();
    const esc = (e: KeyboardEvent) => e.key === "Escape" && oncancel();
    window.addEventListener("keydown", esc);
    return () => window.removeEventListener("keydown", esc);
  });
  const submit = (e: SubmitEvent) => {
    e.preventDefault();
    if (link.trim()) onsubmit(link.trim());
  };
</script>

<div class="scrim">
  <button class="away" aria-label={t("close without saving")} onclick={oncancel}></button>
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="album-title"><form class="inner" onsubmit={submit}>
    <div class="top">
      <div class="col">
        <h2 id="album-title">{t("which album is {title} on Spotify?", { title })}</h2>
        <span class="small meta">{t("paste the album's link from Spotify — or its bare id.")}</span>
      </div>
      <button type="button" class="ico" aria-label={t("close")} title={t("close")} onclick={oncancel}><Icon name="close" /></button>
    </div>

    <div class="col field">
      <label for="album-sp">Spotify</label>
      <span class="small meta">{t("now:")} <span class="mono">{spotify ?? t("none")}</span></span>
      <input id="album-sp" class="in mono" type="text" placeholder="https://open.spotify.com/album/…" bind:value={link} bind:this={field} />
    </div>

    <div class="row">
      <button type="submit" class="btn primary" disabled={!link.trim()}>{t("save")}</button>
      <button type="button" class="btn" onclick={oncancel}>{t("cancel")}</button>
      <span class="small meta">{t("written into the artist's discography and committed; the album then plays as this release")}</span>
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
  button:disabled { opacity: .4; cursor: default; }
</style>

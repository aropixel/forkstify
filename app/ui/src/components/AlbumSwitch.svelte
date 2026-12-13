<script lang="ts">
  // An album chosen by hand while another plays (Joel, 2026-12-13): play it
  // now, in place of the album on air, or after it.
  import { onMount } from "svelte";
  import Icon from "./Icon.svelte";
  import { t } from "../lib/i18n/index.svelte";

  let { title, artist, playing, onnow, onafter, oncancel }: {
    title: string;
    artist: string;
    /** The album on air, when known. */
    playing: string | null;
    onnow: () => void;
    onafter: () => void;
    oncancel: () => void;
  } = $props();

  let first = $state<HTMLButtonElement | null>(null);

  onMount(() => {
    first?.focus();
    const key = (e: KeyboardEvent) => {
      if (e.key === "Escape") oncancel();
      else if (e.key === "1") onnow();
      else if (e.key === "2") onafter();
      else return;
      e.preventDefault();
      e.stopPropagation();
    };
    window.addEventListener("keydown", key, true);
    return () => window.removeEventListener("keydown", key, true);
  });
</script>

<div class="scrim">
  <button class="away" aria-label={t("cancel")} onclick={oncancel}></button>
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="switch-title">
    <div class="top">
      <div class="col">
        <h2 id="switch-title">{title}</h2>
        <span class="small meta">{artist}</span>
      </div>
      <button type="button" class="ico" aria-label={t("close")} title={t("close")} onclick={oncancel}><Icon name="close" /></button>
    </div>
    <div class="choices">
      <button class="btn primary" bind:this={first} onclick={onnow}>
        <span class="mono key">1</span> {t("play it now")}</button>
      <span class="small meta">{playing ? t("in place of {title}, which stops here", { title: playing }) : t("in place of the album on air, which stops here")}</span>
      <button class="btn" onclick={onafter}><span class="mono key">2</span> {t("play it after")}</button>
      <span class="small meta">{playing ? t("once {title} has played out", { title: playing }) : t("once the album on air has played out")}</span>
    </div>
  </div>
</div>

<style>
  .scrim { position: fixed; inset: 0; z-index: 50; box-sizing: border-box; padding: var(--space-9);
    display: flex; align-items: flex-start; justify-content: center; overflow-y: auto; }
  .away { position: fixed; inset: 0; width: 100%; height: 100%; cursor: default;
    background: color-mix(in oklab, var(--surface-terminal) 75%, transparent); }
  .dialog { position: relative; margin-top: 120px; width: 100%; max-width: 520px; box-sizing: border-box; padding: var(--space-9);
    background: var(--surface-panel); border: 1px solid var(--text-dim); border-radius: 8px;
    display: flex; flex-direction: column; gap: var(--space-8); }
  .top { display: flex; align-items: flex-start; justify-content: space-between; gap: var(--space-9); }
  h2 { margin: 0; font-size: var(--text-xl); line-height: var(--leading-tight); color: var(--text-bright); }
  .col { display: flex; flex-direction: column; min-width: 0; }
  .meta { color: var(--text-meta); }
  .choices { display: grid; grid-template-columns: auto minmax(0, 1fr); align-items: center; gap: var(--space-5) var(--space-6); }
  .choices .btn { justify-content: flex-start; }
  .key { color: inherit; opacity: .7; margin-right: var(--space-3); }
  .ico { width: 44px; height: 44px; border-radius: 6px; display: inline-flex; align-items: center; justify-content: center; color: var(--text-bright); flex: none; }
  .ico:hover { background: var(--surface-raised); }
  .primary { background: var(--role-branch); border-color: var(--role-branch); color: var(--text-on-accent); font-weight: 700; }
  .primary:hover { background: var(--role-branch); opacity: .7; }
</style>

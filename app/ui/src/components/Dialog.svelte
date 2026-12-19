<script lang="ts">
  // A dialog, as the board "Signal 3 · a dialog" draws it: on a dark veil,
  // the largest radius; a head — what it is about (a cover when there is
  // one), what it is to, where it comes from in a chip, a way out —; the
  // fields; then the main action on the left, "cancel" quiet beside it,
  // a removal alone on the right. Escape and the veil close it.
  import { onMount, type Snippet } from "svelte";
  import { t } from "../lib/i18n/index.svelte";
  import Cover from "./Cover.svelte";
  import Icon from "./Icon.svelte";

  let { id, title, sub = null, cover = null, chip = null, width = 520, hint = null, onsubmit = null, oncancel, children, footer }: {
    /** The heading's id, for `aria-labelledby`. */
    id: string;
    title: string;
    sub?: string | null;
    cover?: { url: string | null; name: string; round?: boolean } | null;
    /** Where the thing comes from: "suggestion", "yours"… */
    chip?: { text: string; tone: "branch" | "yours" | "catalog" | "confirm" | "patch"; title?: string } | null;
    width?: number;
    /** What the action does, a small line under the buttons. */
    hint?: string | null;
    /** Given, the dialog is a form: Enter submits it. */
    onsubmit?: ((e: SubmitEvent) => void) | null;
    oncancel: () => void;
    children: Snippet;
    footer: Snippet;
  } = $props();

  onMount(() => {
    const esc = (e: KeyboardEvent) => e.key === "Escape" && oncancel();
    window.addEventListener("keydown", esc);
    return () => window.removeEventListener("keydown", esc);
  });
</script>

{#snippet body()}
  <div class="sg-dlg-h">
    {#if cover}<Cover url={cover.url} name={cover.name} size={64} round={cover.round ?? false} />{/if}
    <div class="tt">
      <h2 {id} class="t">{title}</h2>
      {#if sub}<span class="sub">{sub}</span>{/if}
    </div>
    {#if chip}<span class="sg-chip sg-chip-{chip.tone} chip" title={chip.title ?? ""}>{chip.text}</span>{/if}
    <button type="button" class="sg-ico sg-ico-s" aria-label={t("close")} title={t("close")} onclick={oncancel}><Icon name="close" size={16} /></button>
  </div>
  {@render children()}
  <div class="sg-dlg-f">{@render footer()}</div>
  {#if hint}<p class="small meta hint">{hint}</p>{/if}
{/snippet}

<div class="scrim">
  <button type="button" class="away" aria-label={t("close without saving")} tabindex="-1" onclick={oncancel}></button>
  <div class="sg-dialog dlg" role="dialog" aria-modal="true" aria-labelledby={id} style="max-width:{width}px">
    {#if onsubmit}<form class="inner" onsubmit={(e) => { e.preventDefault(); onsubmit!(e); }}>{@render body()}</form>{:else}{@render body()}{/if}
  </div>
</div>

<style>
  .scrim { position: fixed; inset: 0; z-index: 50; box-sizing: border-box; padding: 36px;
    display: flex; align-items: flex-start; justify-content: center; overflow-y: auto; }
  .away { position: fixed; inset: 0; width: 100%; height: 100%; padding: 0; border: 0; border-radius: 0; cursor: default; background: var(--veil-dialog); }
  .dlg { position: relative; margin-top: 110px; width: 100%; }
  .inner { display: contents; }
  .tt { flex: 1 1 0; min-width: 0; display: flex; flex-direction: column; gap: 2px; align-self: center; }
  .t { margin: 0; font-family: var(--font-display); font-weight: 700; font-size: 22px; letter-spacing: -.03em; line-height: 1.15; color: var(--ink); overflow-wrap: anywhere; }
  .sub { font-size: 13px; color: var(--ink-quiet); }
  .chip { flex: none; align-self: center; }
  :global(.sg-chip-confirm) { background: var(--veil-2); border: 1px dashed var(--ink-quiet); color: var(--ink); }
  .hint { margin: -6px 0 0; color: var(--ink-quiet); }
</style>

<script lang="ts">
  // Where the session speaks (mockup "Notices", Joel, 2026-12-09; Signal's
  // short messages, 2026-12-19): over the page, never in its flow, at the
  // bottom centre, always with a way back when something changed.
  import { send } from "../lib/frontier";
  import { cardOf, close, said } from "../lib/notices.svelte";
  import { go } from "../lib/route.svelte";
  import { notice as word } from "../lib/wording";
  import { t } from "../lib/i18n/index.svelte";

  const up = $derived(said.all.filter((s) => s.shown).reverse());
  import Icon from "./Icon.svelte";
</script>

<div class="corner" aria-live="polite">
  {#each up as s (s.id)}
    <div class="toast {s.tone}" role={s.tone === "bad" ? "alert" : "status"}>
      <span class="mark" aria-hidden="true">
        {#if s.tone === "work"}<span class="sg-spin"></span>{:else if s.tone === "done"}<Icon name="check" size={14} stroke={2.4} />{:else if s.tone === "bad"}!{:else}i{/if}
      </span>
      <div class="text">
        <span>{word(s.notice)}</span>
        {#if s.tone === "work"}<span class="small meta">{t("you can go on; it says when it is done")}</span>{/if}
        {#if s.tone === "bad"}<span class="small meta">{t("stays until you close it · in the history too")}</span>{/if}
      </div>
      {#if cardOf(s.notice)}
        {@const slug = cardOf(s.notice)!}
        <button class="sg-btn sg-btn-s" onclick={() => { go({ name: "artist", slug }); close(s.id); }}>{t("open its card")}</button>
      {/if}
      {#if s.undo}
        {@const undo = s.undo}
        <button class="sg-btn sg-btn-s" onclick={() => { send(undo); close(s.id); }}>{t("undo")}</button>
      {/if}
      {#if s.tone !== "done"}<button class="sg-ico sg-ico-s x" aria-label={t("close")} title={t("close")} onclick={() => close(s.id)}><Icon name="close" size={16} stroke={1.8} /></button>{/if}
      {#if s.tone === "done"}<span class="life" aria-hidden="true"></span>{/if}
    </div>
  {/each}
</div>

<style>
  .corner { position: fixed; left: 50%; bottom: var(--space-9); z-index: 30; transform: translateX(-50%); display: flex; flex-direction: column;
    align-items: center; gap: var(--space-5); width: max-content; max-width: calc(100vw - 96px); pointer-events: none; }
  .toast { pointer-events: auto; position: relative; overflow: hidden; max-width: 560px; display: flex; align-items: center; gap: 14px;
    padding: 10px 10px 10px 14px; border-radius: 26px; background: #171B31; border: 1px solid var(--line-strong);
    box-shadow: 0 16px 40px rgba(0, 0, 0, .5); }
  .mark { flex: none; display: inline-flex; align-items: center; justify-content: center; width: 22px; height: 22px; border-radius: 50%;
    font-size: 12px; font-weight: 700; }
  .done .mark { background: var(--role-playing); color: var(--ink-on-light); }
  .bad .mark { background: var(--role-danger); color: var(--ink-on-light); }
  .info .mark { background: var(--role-catalog-tint); color: var(--role-catalog); }
  .work .mark { color: var(--role-branch); }
  .toast.bad { border-color: rgba(255, 92, 122, .5); }
  .text { flex-grow: 1; min-width: 0; display: flex; flex-direction: column; gap: 2px; font-size: 14px; line-height: 20px; overflow-wrap: anywhere; }
  .meta { color: var(--ink-quiet); }
  .x { color: var(--ink-quiet); }
  .x:hover { color: var(--ink); }
  /* the time a gesture done stays: the same 5 s as lib/notices */
  .life { position: absolute; left: 0; bottom: 0; height: 2px; width: 100%; background: var(--grad-journey); animation: life 5s linear forwards; }
  @keyframes life { to { width: 0; } }
</style>

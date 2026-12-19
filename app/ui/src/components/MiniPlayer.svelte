<script lang="ts">
  // What plays, in one line (Joel, 2026-12-02): under the header on every
  // screen but listening, and on listening once the full player has
  // scrolled away — the same bar in the same place, never top then bottom.
  import { send } from "../lib/frontier";
  import { go, route } from "../lib/route.svelte";
  import type { State } from "../lib/bindings/State";
  import Cover from "./Cover.svelte";
  import { t } from "../lib/i18n/index.svelte";
  import Icon from "./Icon.svelte";
  let { view }: { view: State } = $props();
  const at = $derived(view.past.length);
  const info = $derived(view.rows[at] ?? null);
  const current = $derived(view.current!);
  const listening = $derived(route.screen.name === "listening");
  const share = $derived(view.needle && view.needle[1] > 0 ? Math.min(100, (view.needle[0] / view.needle[1]) * 100) : 0);
  // on listening the full player is above: back up to it
  const toPlayer = () => (listening ? window.scrollTo({ top: 0, behavior: "smooth" }) : go({ name: "listening" }));
</script>

<section class="mini" aria-label={t("now playing")}>
  <div class="bar">
  <Cover url={info?.cover ?? null} size={36} alt="" />
  <div class="what">
    <button class="sg-name title" title={t(listening ? "back to the player" : "back to listening")} onclick={toPlayer}>{info?.title ?? current.title}</button>
    <span class="small meta">{#if current.slug}<button class="link" title={t("open the card")}
      onclick={() => go({ name: "artist", slug: current.slug })}>{current.artist}</button>{:else}{current.artist}{/if}{view.paused ? ` · ${t("paused")}` : ""}</span>
  </div>
  <div class="group">
    <button class="sg-ico sg-ico-s" aria-label={t("previous track")} title={t("previous")} onclick={() => send("Previous")}><Icon name="previous" size={18} /></button>
    <button class="sg-play sg-play-s" class:on={!view.paused} aria-label={t(view.paused ? "play" : "pause")} title={t(view.paused ? "play" : "pause")} onclick={() => send("TogglePause")}>
      <Icon name={view.paused ? "play" : "pause"} size={16} />
    </button>
    <button class="sg-ico sg-ico-s" aria-label={t("next track")} title={t("next")} onclick={() => send("Next")}><Icon name="next" size={18} /></button>
    <button class="sg-ico sg-ico-s" class:on={view.repeat} aria-pressed={view.repeat}
      aria-label={t(view.repeat ? "looping on this track: stop looping" : "loop on this track")} title={t(view.repeat ? "looping on this track" : "loop on this track")}
      onclick={() => send({ Repeat: { on: !view.repeat } })}><Icon name="repeat" size={18} /></button>
    <button class="sg-ico sg-ico-s heart" class:liked={info?.liked} aria-pressed={info?.liked ?? false}
      aria-label={t(info?.liked ? "liked: remove the like" : "like: more often")} title={t(info?.liked ? "liked" : "more often")}
      onclick={() => send({ Track: { aim: { Row: null }, gesture: "Like" } })}><Icon name="heart" size={18} /></button>
  </div>
  {#if !listening}<button class="sg-btn sg-btn-quiet sg-btn-s" onclick={() => go({ name: "listening" })}>↩ {t("listening")}</button>{/if}
  <div class="needle" role="img" aria-label={t("progress")}><div style="width:{share}%"></div></div>
  </div>
</section>

<style>
  /* the player floats above the page: a glass bar, pill-cornered (Signal) */
  .mini { height: 56px; padding: 2px 48px 6px; }
  .bar { position: relative; height: 48px; display: flex; align-items: center; gap: var(--space-6); padding: 0 8px 0 6px;
    border-radius: var(--radius-pill); background: rgba(15, 18, 32, .94); border: 1px solid var(--line-strong);
    box-shadow: 0 12px 32px rgba(0, 0, 0, .45); backdrop-filter: blur(14px); overflow: hidden; }
  .bar > :global(.cover) { border-radius: 50%; }
  .what { flex-grow: 1; min-width: 0; display: flex; flex-direction: column; line-height: 1.25; }
  .what > * { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; text-align: left; }
  .title { color: var(--ink); font-size: var(--size-meta); }
  .title:hover, .link:hover { color: var(--role-catalog); }
  .meta { color: var(--ink-quiet); }
  .link { color: inherit; }
  .group { display: flex; align-items: center; gap: 2px; }
  .heart { color: var(--role-playing); }
  .heart.liked :global(svg path) { fill: currentColor; }
  .needle { position: absolute; left: 0; right: 0; bottom: 0; height: 2px; }
  .needle div { height: 2px; background: var(--grad-journey); }
</style>

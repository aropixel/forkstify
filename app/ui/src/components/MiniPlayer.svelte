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
  <Cover url={info?.cover ?? null} size={40} alt="" />
  <div class="what mono">
    <button class="title" title={t(listening ? "back to the player" : "back to listening")} onclick={toPlayer}>{info?.title ?? current.title}</button>
    <span class="small meta">{#if current.slug}<button class="link" title={t("open the card")}
      onclick={() => go({ name: "artist", slug: current.slug })}>{current.artist}</button>{:else}{current.artist}{/if}{view.paused ? ` · ${t("paused")}` : ""}</span>
  </div>
  <div class="group">
    <button class="ico" aria-label={t("previous track")} title={t("previous")} onclick={() => send("Previous")}><Icon name="previous" /></button>
    <button class="ico main" aria-label={t(view.paused ? "play" : "pause")} title={t(view.paused ? "play" : "pause")} onclick={() => send("TogglePause")}>
      <Icon name={view.paused ? "play" : "pause"} />
    </button>
    <button class="ico" aria-label={t("next track")} title={t("next")} onclick={() => send("Next")}><Icon name="next" /></button>
    <button class="ico repeat" class:on={view.repeat} aria-pressed={view.repeat}
      aria-label={t(view.repeat ? "looping on this track: stop looping" : "loop on this track")} title={t(view.repeat ? "looping on this track" : "loop on this track")}
      onclick={() => send({ Repeat: { on: !view.repeat } })}><Icon name="repeat" /></button>
    <button class="ico heart" class:liked={info?.liked} aria-pressed={info?.liked ?? false}
      aria-label={t(info?.liked ? "liked: remove the like" : "like: more often")} title={t(info?.liked ? "liked" : "more often")}
      onclick={() => send({ Track: { aim: { Row: null }, gesture: "Like" } })}><Icon name="heart" /></button>
  </div>
  {#if !listening}<button class="back mono" onclick={() => go({ name: "listening" })}><span class="accent">↩</span> {t("listening")}</button>{/if}
  <div class="needle" role="img" aria-label={t("progress")}><div style="width:{share}%"></div></div>
</section>

<style>
  .mini { position: relative; display: flex; align-items: center; gap: var(--space-6); height: 56px; box-sizing: border-box;
    padding: 0 var(--space-9); border-bottom: var(--border-panel); background: var(--surface-panel); }
  .what { flex-grow: 1; min-width: 0; display: flex; flex-direction: column; line-height: 1.3; }
  .what > * { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; text-align: left; }
  .title { color: var(--text-bright); font-weight: 700; }
  .title:hover, .link:hover, .back:hover { opacity: .5; }
  .meta { color: var(--text-meta); }
  .link { color: inherit; }
  .group { display: flex; align-items: center; gap: var(--space-2); }
  .ico { width: 36px; height: 36px; border-radius: 6px; display: inline-flex; align-items: center; justify-content: center; color: var(--text-bright); }
  .ico:hover { background: var(--surface-raised); }
  .main { border-radius: 50%; background: var(--role-playing); color: var(--text-on-accent); }
  .main:hover { background: var(--role-playing); opacity: .5; }
  .repeat.on { color: var(--role-playing); background: var(--surface-raised); }
  .heart { color: var(--role-playing); }
  .heart.liked :global(svg path) { fill: currentColor; }
  .back { color: var(--text-bright); white-space: nowrap; }
  .accent { color: var(--role-branch); font-weight: 700; }
  .needle { position: absolute; left: 0; right: 0; bottom: -1px; height: 2px; background: transparent; }
  .needle div { height: 2px; background: var(--role-playing); }
</style>

<script lang="ts">
  // What sounds: the cover, the track, why it is here, the needle, the
  // controls and the gestures on it (0018, 0020: the target is what plays).
  import { send } from "../lib/frontier";
  import { reason } from "../lib/wording";
  import { t } from "../lib/i18n/index.svelte";
  import { go } from "../lib/route.svelte";
  import type { State } from "../lib/bindings/State";
  import Cover from "./Cover.svelte";
  import Icon from "./Icon.svelte";

  let { view }: { view: State } = $props();

  const at = $derived(view.past.length);
  const info = $derived(view.rows[at] ?? null);
  const current = $derived(view.current!);
  const time = (ms: number) => `${Math.floor(ms / 60000)}:${String(Math.floor(ms / 1000) % 60).padStart(2, "0")}`;
  const why = $derived(current.head ? `${current.head.label}: ${reason(current.head.reason)}`
    : at === 0 ? t("seed: this journey starts here") : current.encore ? t("encore: more of {name}", { name: current.artist }) : "");
  /** Click in the needle: there in the track; ← → five seconds. */
  function seekAt(e: MouseEvent) {
    if (!view.needle) return;
    const box = (e.currentTarget as HTMLElement).getBoundingClientRect();
    const share = Math.min(1, Math.max(0, (e.clientX - box.left) / box.width));
    send({ Seek: { position_ms: Math.round(share * view.needle[1]) } });
  }
  function seekBy(e: KeyboardEvent) {
    if (!view.needle || (e.key !== "ArrowLeft" && e.key !== "ArrowRight")) return;
    e.preventDefault();
    const to = view.needle[0] + (e.key === "ArrowRight" ? 5000 : -5000);
    send({ Seek: { position_ms: Math.max(0, Math.min(view.needle[1], to)) } });
  }
  const share = $derived(view.needle && view.needle[1] > 0 ? Math.min(100, (view.needle[0] / view.needle[1]) * 100) : 0);
</script>

<section aria-label={t("now playing")}>
  <Cover url={info?.cover ?? null} size={212} alt={info?.album ? t("cover of {title}", { title: info.album }) : ""} />
  <div class="body">
    <div class="titles">
      <span class="where">▶︎ {t("now · track {n} of {total}", { n: at + 1, total: view.rows.length })}{view.loading ? ` · ${t("looking it up")}` : ""}{view.paused ? ` · ${t("paused")}` : ""}</span>
      <h1 class="mono">{info?.title ?? current.title}</h1>
      <span class="artist">{#if current.slug}<button class="link" title={t("open the card")} onclick={() => go({ name: "artist", slug: current.slug })}>{current.artist}</button>{:else}{current.artist}{/if}{#if info?.album}<span class="meta album"><span class="meta sep"> · </span><button class="link meta" title={t("open the album")} onclick={() => go({ name: "album", slug: current.slug, title: info.album!, row: at })}>{info.album}</button></span>{/if}</span>
    </div>
    {#if why}<p class="why">{why}</p>{/if}
    <div class="needle">
      <span class="tn meta">{view.needle ? time(view.needle[0]) : "–:––"}</span>
      <div class="seek" role="slider" tabindex="0" aria-label={t("position in the track")} title={t("click to go there")}
        aria-valuemin={0} aria-valuemax={view.needle ? Math.round(view.needle[1] / 1000) : 0}
        aria-valuenow={view.needle ? Math.round(view.needle[0] / 1000) : 0}
        onclick={seekAt} onkeydown={seekBy}><div class="track"><div style="width:{share}%"></div></div></div>
      <span class="tn meta">{view.needle ? time(view.needle[1]) : "–:––"}</span>
    </div>
    <div class="controls">
      <div class="group">
        <button class="ico plain" aria-label={t("previous track")} title={t("previous")} onclick={() => send("Previous")}><Icon name="previous" /></button>
        <button class="ico main" aria-label={t(view.paused ? "play" : "pause")} title={t(view.paused ? "play" : "pause")} onclick={() => send("TogglePause")}>
          <Icon name={view.paused ? "play" : "pause"} />
        </button>
        <button class="ico plain" aria-label={t("next track")} title={t("next")} onclick={() => send("Next")}><Icon name="next" /></button>
        <button class="ico plain repeat" class:on={view.repeat} aria-pressed={view.repeat}
          aria-label={t(view.repeat ? "looping on this track: stop looping" : "loop on this track")} title={t(view.repeat ? "looping on this track" : "loop on this track")}
          onclick={() => send({ Repeat: { on: !view.repeat } })}><Icon name="repeat" /></button>
      </div>
      <div class="group">
        <button class="ico plain heart" class:liked={info?.liked} aria-pressed={info?.liked ?? false}
          aria-label={t(info?.liked ? "liked: remove the like" : "like: more often")} title={t(info?.liked ? "liked" : "more often")}
          onclick={() => send({ Track: { aim: { Row: null }, gesture: "Like" } })}><Icon name="heart" /></button>
        <button class="ico plain" aria-label={t("less often: play this track less")} title={t("less often")}
          onclick={() => send({ Track: { aim: { Row: null }, gesture: "Skip" } })}><Icon name="less" /></button>
        <button class="ico plain danger" aria-label={t("never again: never play this track")} title={t("never again")}
          onclick={() => send({ Track: { aim: { Row: null }, gesture: "Ban" } })}><Icon name="never" /></button>
        <button class="ico plain apart tn" aria-label={t("encore: one more track by this artist, right after this one")}
          title={t("encore: one more by this artist, right after this track")}
          onclick={() => send({ Encore: { row: null, count: 1, when: "Now" } })}>+1</button>
      </div>
    </div>
  </div>
</section>

<style>
  section { display: flex; flex-wrap: wrap; align-items: flex-end; gap: var(--space-9); padding: var(--space-9); }
  .body { flex: 999 1 420px; min-width: 0; display: flex; flex-direction: column; gap: var(--space-6); }
  .titles { display: flex; flex-direction: column; }
  .where { color: var(--role-playing); }
  h1 { margin: 0; font-size: var(--text-2xl); line-height: var(--leading-tight); color: var(--text-bright); }
  .artist { font-size: var(--text-lg); }
  .album { font-size: var(--text-cell); }
  .sep { padding: 0 10px; }
  .link { text-align: left; }
  .link:hover { opacity: .5; }
  .meta { color: var(--text-meta); }
  .why { margin: 0; }
  .needle { display: flex; align-items: center; gap: var(--space-6); }
  /* a taller target than the line it holds */
  .seek { flex-grow: 1; display: flex; align-items: center; height: 20px; cursor: pointer; }
  .seek:hover .track { height: 6px; }
  .track { flex-grow: 1; height: 4px; border-radius: 2px; overflow: hidden; background: var(--text-dim); }
  .track div { height: 100%; background: var(--role-playing); }
  .controls { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-6) var(--space-9); }
  .group { display: flex; align-items: center; gap: var(--space-3); }
  .ico { width: 44px; height: 44px; border-radius: 6px; display: inline-flex; align-items: center; justify-content: center; }
  .ico:hover { background: var(--surface-raised); }
  .ico:active { opacity: .5; }
  .plain { color: var(--text-bright); }
  .main { width: 52px; height: 52px; border-radius: 50%; background: var(--role-playing); color: var(--text-on-accent); }
  .main:hover { background: var(--role-playing); opacity: .5; }
  .heart { color: var(--role-playing); }
  .heart.liked :global(svg path) { fill: currentColor; }
  .repeat.on { color: var(--role-playing); background: var(--surface-raised); }
  .danger { color: var(--role-danger); }
  .apart { margin-left: var(--space-8); font-size: var(--text-lg); font-weight: 700; }
</style>

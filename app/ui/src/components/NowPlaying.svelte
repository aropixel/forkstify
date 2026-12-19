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
  <Cover url={info?.cover ?? null} size={200} alt={info?.album ? t("cover of {title}", { title: info.album }) : ""} />
  <div class="body">
    <span class="sg-kick where">{t("now · track {n} of {total}", { n: at + 1, total: view.rows.length })}{view.loading ? ` · ${t("looking it up")}` : ""}{view.paused ? ` · ${t("paused")}` : ""}</span>
    <h1><span class="lit">{info?.title ?? current.title}</span></h1>
    <span class="artist">{#if current.slug}<button class="link" title={t("open the card")} onclick={() => go({ name: "artist", slug: current.slug })}>{current.artist}</button>{:else}{current.artist}{/if}{#if info?.album}<span class="album"><span class="sep"> · </span><button class="link" title={t("open the album")} onclick={() => go({ name: "album", slug: current.slug, title: info.album!, row: at })}>{info.album}</button></span>{/if}</span>
    {#if why}<p class="why">{why}</p>{/if}
    <div class="needle">
      <span class="tn time">{view.needle ? time(view.needle[0]) : "–:––"}</span>
      <div class="seek" role="slider" tabindex="0" aria-label={t("position in the track")} title={t("click to go there")}
        aria-valuemin={0} aria-valuemax={view.needle ? Math.round(view.needle[1] / 1000) : 0}
        aria-valuenow={view.needle ? Math.round(view.needle[0] / 1000) : 0}
        onclick={seekAt} onkeydown={seekBy}><span class="sg-prog"><i style="width:{share}%"></i></span></div>
      <span class="tn time">{view.needle ? time(view.needle[1]) : "–:––"}</span>
    </div>
    <div class="controls">
      <button class="sg-ico" aria-label={t("previous track")} title={t("previous")} onclick={() => send("Previous")}><Icon name="previous" /></button>
      <button class="sg-play" class:on={!view.paused} aria-busy={view.loading} aria-label={t(view.paused ? "play" : "pause")} title={t(view.paused ? "play" : "pause")} onclick={() => send("TogglePause")}>
        <Icon name={view.paused ? "play" : "pause"} />
      </button>
      <button class="sg-ico" aria-label={t("next track")} title={t("next")} onclick={() => send("Next")}><Icon name="next" /></button>
      <span class="gap" aria-hidden="true"></span>
      <button class="sg-ico sg-ico-s heart" class:liked={info?.liked} aria-pressed={info?.liked ?? false}
        aria-label={t(info?.liked ? "liked: remove the like" : "like: more often")} title={t(info?.liked ? "liked" : "more often")}
        onclick={() => send({ Track: { aim: { Row: null }, gesture: "Like" } })}><Icon name="heart" size={20} stroke={1.8} /></button>
      <button class="sg-ico sg-ico-s quiet" aria-label={t("less often: play this track less")} title={t("less often")}
        onclick={() => send({ Track: { aim: { Row: null }, gesture: "Skip" } })}><Icon name="less" size={20} stroke={1.8} /></button>
      <button class="sg-ico sg-ico-s danger" aria-label={t("never again: never play this track")} title={t("never again")}
        onclick={() => send({ Track: { aim: { Row: null }, gesture: "Ban" } })}><Icon name="never" size={20} stroke={1.8} /></button>
      <button class="sg-ico sg-ico-s quiet" class:on={view.repeat} aria-pressed={view.repeat}
        aria-label={t(view.repeat ? "looping on this track: stop looping" : "loop on this track")} title={t(view.repeat ? "looping on this track" : "loop on this track")}
        onclick={() => send({ Repeat: { on: !view.repeat } })}><Icon name="repeat" size={20} stroke={1.8} /></button>
      <button class="sg-ico sg-ico-s quiet encore tn" aria-label={t("encore: one more track by this artist, right after this one")}
        title={t("encore: one more by this artist, right after this track")}
        onclick={() => send({ Encore: { row: null, count: 1, when: "Now" } })}>+1</button>
    </div>
  </div>
</section>

<style>
  section { display: flex; flex-wrap: wrap; align-items: flex-start; gap: 32px; padding: 24px 48px 36px; }
  section > :global(.cover) { margin-top: 27px; }
  .body { flex: 999 1 420px; min-width: 0; display: flex; flex-direction: column; gap: 10px; }
  .where { color: var(--role-playing); }
  h1 { margin: 0; font-family: var(--font-display); font-weight: 700; font-size: 48px; line-height: 1.05; letter-spacing: var(--track-tight); }
  .lit { background: var(--grad-journey); -webkit-background-clip: text; background-clip: text; color: transparent; }
  .artist { font-family: var(--font-display); font-weight: 600; font-size: 20px; color: var(--ink); }
  .album { font-family: var(--font-text); font-weight: 400; font-size: var(--size-text); color: var(--ink-quiet); }
  .sep { padding: 0 6px; }
  .link { text-align: left; }
  .link:hover { color: var(--role-catalog); }
  .why { margin: 0; color: var(--ink-quiet); }
  .needle { display: flex; align-items: center; gap: 10px; padding-top: 6px; max-width: 720px; }
  .time { font-size: var(--size-meta); color: var(--ink-quiet); }
  /* a taller target than the line it holds */
  .seek { flex-grow: 1; display: flex; align-items: center; height: 20px; cursor: pointer; }
  .seek:hover .sg-prog { height: 8px; }
  .controls { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; margin-left: -14px; }
  .gap { width: 10px; }
  .quiet { color: var(--ink-quiet); }
  .quiet:hover { color: var(--ink); }
  .quiet.on { color: var(--role-playing); }
  .heart { color: var(--role-playing); }
  .heart.liked :global(svg path) { fill: currentColor; }
  .danger { color: var(--ink-quiet); }
  .danger:hover { color: var(--role-danger); }
  .encore { font-size: var(--size-meta); font-weight: 700; }
</style>

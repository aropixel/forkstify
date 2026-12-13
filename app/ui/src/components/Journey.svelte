<script lang="ts">
  // The journey as one playlist: what played, what plays, what is queued,
  // then the horizon. A row goes back or ahead in time; a queued one can go.
  import { send } from "../lib/frontier";
  import { go } from "../lib/route.svelte";
  import { mark, reason } from "../lib/wording";
  import { t, plural } from "../lib/i18n/index.svelte";
  import type { State } from "../lib/bindings/State";
  import type { Stop } from "../lib/bindings/Stop";
  import Cover from "./Cover.svelte";

  let { view }: { view: State } = $props();

  const rows = $derived([...view.past, ...(view.current ? [view.current] : []), ...view.queue] as Stop[]);
  const at = $derived(view.past.length);
  // a journey by album shows the album on air only, and what is queued
  // after it: the album before goes when the next one starts (Joel,
  // 2026-12-13). Each album taken opens with its head; the first is the seed.
  const from = $derived.by(() => {
    if (!view.journey.by_album) return 0;
    for (let i = Math.min(at, rows.length - 1); i > 0; i--) if (rows[i].head) return i;
    return 0;
  });
  const plays = (n: number) => (n === 0 ? t("never played") : plural(n, "{n} play", "{n} plays"));
  const why = (stop: Stop, i: number) =>
    stop.head ? `${stop.head.label}: ${reason(stop.head.reason)}` : i === 0 ? t("seed") : stop.encore ? t("encore: more of {name}", { name: stop.artist }) : "";
</script>

<section aria-label={t("the journey")}>
  <div class="head">
    <span class="title">{t("the journey")}</span>
    <span class="meta">{plural(rows.length - from, "{n} track", "{n} tracks")} · {t("you are at {n}", { n: at - from + 1 })} · {t("{n} still to play", { n: view.queue.length })} ·
      {plural(view.journey.forks, "{n} fork so far", "{n} forks so far")}, {plural(view.journey.artists, "{n} artist traversed", "{n} artists traversed")}</span>
  </div>
  {#each rows as stop, i}
    {#if i >= from}
    {@const info = view.rows[i]}
    <!-- the whole row plays it; the keyboard's way in is the title, a
         button — a click on any other button or link stays its own -->
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
    <div class="row" class:played={i < at} class:now={i === at && view.current} class:jumpable={i !== at}
      onclick={(e) => i !== at && !(e.target as Element).closest("button") && send({ JumpTo: { row: i } })}>
      <div class="jump" title={i < at ? t("go back to it") : i === at ? "" : t("jump to it")}>
        <span class="mono n">{i === at && view.current ? "▶︎" : i - from + 1}</span>
        <Cover url={info?.cover ?? null} size={40} alt={info?.album ? t("cover of {title}", { title: info.album }) : ""} />
        <span class="mono what">
          <button class="t" aria-label={t("play {title} now", { title: info?.title ?? stop.title })}
            onclick={() => i !== at && send({ JumpTo: { row: i } })}>{info?.title ?? stop.title}</button>
          <span><button class="artist link" title={t("{name}'s card →", { name: stop.artist })}
            onclick={() => go({ name: "artist", slug: stop.slug, hint: stop.artist })}>{stop.artist}</button></span>
          {#if why(stop, i)}<span class="small meta">{why(stop, i)}</span>{/if}
        </span>
      </div>
      {#if info?.album}
        <button class="mono small album link" title={t("open the album")}
          onclick={() => go({ name: "album", slug: stop.slug, title: info.album!, row: i })}>{info.album}</button>
      {:else}
        <span class="mono small album">{info?.album ?? ""}</span>
      {/if}
      <span class="mono small meta end">
        <span class="src {stop.source}" aria-hidden="true">{mark(stop.source)}</span>
        <span>{stop.encore ? t("encore") : plays(info?.plays ?? 0)}</span>
        <span class="heart">{info?.liked && stop.source !== "Liked" ? "♥" : ""}</span>
        {#if i > at}
          <button class="x" aria-label={t("remove {title} from the journey", { title: stop.title })} title={t("remove")} onclick={() => send({ RemoveQueued: { row: i } })}>×</button>
          <span class="move">
            <button class="mv" aria-label={t("move {title} up", { title: stop.title })} title={t("earlier")} disabled={i === at + 1} onclick={() => send({ MoveQueued: { row: i, step: -1 } })}>▴</button>
            <button class="mv" aria-label={t("move {title} down", { title: stop.title })} title={t("later")} disabled={i === rows.length - 1} onclick={() => send({ MoveQueued: { row: i, step: 1 } })}>▾</button>
          </span>
        {:else}
          <span aria-hidden="true"></span><span aria-hidden="true"></span>
        {/if}
      </span>
    </div>
    {/if}
  {/each}
  <div class="horizon">
    <span class="mono n">{rows.length - from + 1}</span>
    <span class="mono label">→ {t("horizon")}</span>
    <span class="mono small">{t("nothing drawn beyond: choose a branch to go on")}</span>
    <span class="line" aria-hidden="true"></span>
  </div>
</section>

<style>
  section { flex: 999 1 560px; min-width: 0; padding: var(--space-9); display: flex; flex-direction: column; }
  .head { display: flex; flex-wrap: wrap; align-items: baseline; gap: 0 var(--space-8); margin-bottom: var(--space-5); }
  .title { font-weight: 700; color: var(--text-bright); }
  .row { display: flex; align-items: flex-start; border-bottom: 1px solid var(--rule-color); }
  .jump { flex: 1.4 1 0; min-width: 0; display: grid; grid-template-columns: 3ch 40px minmax(0, 1fr);
    align-items: start; gap: 0 var(--space-6); padding: 10px 0; text-align: left; }
  .row.jumpable { cursor: pointer; }
  .row.jumpable:hover { background: var(--surface-raised); }
  .now { background: var(--surface-raised); }
  .n { text-align: right; color: var(--text-meta); line-height: 40px; }
  .now .n { color: var(--role-playing); }
  .what { min-width: 0; display: flex; flex-direction: column; }
  .t { font-weight: 700; color: var(--text-bright); text-align: left; }
  .artist { text-align: left; }
  .artist:hover { text-decoration: underline; color: var(--text-bright); }
  .now .t { cursor: default; }
  .played .t { font-weight: 400; color: var(--text-primary); }
  .played :global(.cover) { opacity: .5; }
  .now :global(.cover) { outline: 2px solid var(--role-playing); outline-offset: 2px; }
  .album { flex: 1 1 0; min-width: 0; padding: 20px 0 0 var(--space-6); text-align: left; align-self: stretch;
    display: block; overflow: hidden; text-overflow: ellipsis; }
  button.album:hover { text-decoration: underline; color: var(--text-bright); }
  /* every row keeps the same columns, × or not: the album column above
     lines up only if this block is as wide on each row */
  .end { flex: none; display: grid; grid-template-columns: 2ch 13ch 2ch 32px 20px; gap: 0 var(--space-3); align-items: center;
    height: 40px; white-space: nowrap; padding: 10px var(--space-6) 0 var(--space-6); }
  .src, .heart { text-align: center; }
  .src.Top, .src.Liked { color: var(--role-playing); }
  .src.Tail { color: var(--role-vector); }
  .heart { color: var(--role-playing); }
  .x { width: 32px; height: 32px; border-radius: 6px; color: var(--text-bright); font-size: var(--text-lg); line-height: 1; }
  .x:hover { background: var(--surface-raised); }
  .move { display: flex; flex-direction: column; }
  .mv { width: 20px; height: 16px; line-height: 1; color: var(--text-meta); border-radius: 3px; }
  .mv:hover { background: var(--surface-raised); color: var(--text-bright); }
  .mv:disabled { opacity: .25; cursor: default; }
  .horizon { display: flex; align-items: center; gap: var(--space-6); min-height: 44px; margin-right: calc(-1 * var(--space-9)); }
  .horizon .n { width: 3ch; flex: none; line-height: normal; }
  .horizon .label { margin-left: calc(40px + var(--space-6)); font-weight: 700; color: var(--role-branch); }
  .line { flex-grow: 1; min-width: var(--space-9); border-top: 2px solid var(--role-branch); }
  @media (max-width: 1100px) {
    .album { display: none; }
  }
</style>

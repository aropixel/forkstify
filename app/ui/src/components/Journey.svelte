<script lang="ts">
  // The journey as one playlist: what played, what plays, what is queued,
  // the horizon, then the next fork's branches written in the list's own
  // grammar (mockup "bottom A", in mono and Work Sans, 2026-12-17). The
  // rows go by group — the seed, each branch taken, an encore — and the
  // column on the right says each group's name and reason, on a line that
  // is green up to what plays and the branches' colour after it.
  import { send } from "../lib/frontier";
  import { go } from "../lib/route.svelte";
  import { mark, reason } from "../lib/wording";
  import { t, plural } from "../lib/i18n/index.svelte";
  import type { State } from "../lib/bindings/State";
  import type { Stop } from "../lib/bindings/Stop";
  import Cover from "./Cover.svelte";
  import Branches from "./Branches.svelte";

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

  type Group = { start: number; end: number; label: string; why: string };
  /** The rows cut where a branch opens, and where an encore starts or
   * ends: what follows an encore goes on its branch, without a name. */
  const groups = $derived.by(() => {
    const out: Group[] = [];
    let branch = 0;
    rows.forEach((stop, i) => {
      if (i > 0 && stop.head) branch++;
      if (i < from) return;
      const prev = i > from ? rows[i - 1] : null;
      let open: Group | null = null;
      if (!prev) {
        open = i > 0 && stop.head
          ? { start: i, end: i, label: view.journey.by_album ? stop.head.label : t("branch {n}", { n: branch }), why: reason(stop.head.reason) }
          : { start: i, end: i, label: t("seed"), why: stop.head ? reason(stop.head.reason) : t("the journey starts here") };
      } else if (stop.head) {
        open = { start: i, end: i, label: view.journey.by_album ? stop.head.label : t("branch {n}", { n: branch }), why: reason(stop.head.reason) };
      } else if (stop.encore && !prev.encore) {
        open = { start: i, end: i, label: t("encore"), why: t("encore: more of {name}", { name: stop.artist }) };
      } else if (!stop.encore && prev.encore) {
        open = { start: i, end: i, label: "", why: "" };
      }
      if (open) out.push(open);
      else out[out.length - 1].end = i;
    });
    return out;
  });
  const range = (g: Group) => Array.from({ length: g.end - g.start + 1 }, (_, k) => g.start + k);
</script>

<section aria-label={t("the journey")}>
  <div class="head">
    <span class="mono title">{t("the journey")}</span>
    <span class="meta">{plural(rows.length - from, "{n} track", "{n} tracks")} · {t("you are at {n}", { n: at - from + 1 })} · {t("{n} still to play", { n: view.queue.length })} ·
      {plural(view.journey.forks, "{n} fork so far", "{n} forks so far")}, {plural(view.journey.artists, "{n} artist traversed", "{n} artists traversed")}</span>
  </div>
  {#each groups as group}
    <div class="grp" class:done={group.end < at} class:now={group.start <= at && at <= group.end && !!view.current} class:bare={!group.label}>
      <div class="rows">
        {#each range(group) as i}
          {@const stop = rows[i]}
          {@const info = view.rows[i]}
          <!-- the whole row plays it; the keyboard's way in is the title, a
               button — a click on any other button or link stays its own -->
          <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
          <div class="row" class:played={i < at} class:current={i === at && view.current} class:jumpable={i !== at}
            onclick={(e) => i !== at && !(e.target as Element).closest("button") && send({ JumpTo: { row: i } })}>
            <div class="jump" title={i < at ? t("go back to it") : i === at ? "" : t("jump to it")}>
              <span class="tn n">{i === at && view.current ? "▶︎" : i - from + 1}</span>
              <Cover url={info?.cover ?? null} size={40} alt={info?.album ? t("cover of {title}", { title: info.album }) : ""} />
              <span class="what">
                <button class="mono t" aria-label={t("play {title} now", { title: info?.title ?? stop.title })}
                  onclick={() => i !== at && send({ JumpTo: { row: i } })}>{info?.title ?? stop.title}</button>
                <span><button class="artist link" title={t("{name}'s card →", { name: stop.artist })}
                  onclick={() => go({ name: "artist", slug: stop.slug, hint: stop.artist })}>{stop.artist}</button></span>
                <!-- the right column's words, when the window is too
                     narrow for the column -->
                {#if why(stop, i)}<span class="small meta inline-why">{why(stop, i)}</span>{/if}
              </span>
            </div>
            {#if info?.album}
              <button class="album link" title={t("open the album")}
                onclick={() => go({ name: "album", slug: stop.slug, title: info.album!, row: i })}>{info.album}</button>
            {:else}
              <span class="album">{info?.album ?? ""}</span>
            {/if}
            <span class="tn small meta end">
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
        {/each}
      </div>
      <div class="note">
        {#if group.label}<span class="k">{group.label}</span>{/if}
        {#if group.why}<span class="why">{group.why}</span>{/if}
      </div>
    </div>
  {/each}
  <Branches {view} horizon={rows.length - from + 1} />
</section>

<style>
  section { flex-grow: 1; min-width: 0; padding: var(--space-9); display: flex; flex-direction: column; font-size: 15px; }
  .head { display: flex; flex-wrap: wrap; align-items: baseline; gap: 0 var(--space-8); margin-bottom: var(--space-5); }
  .title { font-weight: 700; color: var(--text-bright); }
  /* a group: its rows, and the right column with its name and reason */
  .grp { display: grid; grid-template-columns: minmax(0, 1fr) 340px; column-gap: var(--space-9); }
  .rows { min-width: 0; display: flex; flex-direction: column; }
  .note { position: relative; display: flex; flex-direction: column; justify-content: center; gap: var(--space-1); min-width: 0;
    padding-left: var(--space-8); border-left: 2px solid var(--role-branch); font-family: var(--font-mono); font-size: var(--text-cell); }
  .note::before { content: ""; position: absolute; left: -7px; top: calc(50% - 6px); width: 12px; height: 12px; box-sizing: border-box;
    border-radius: 50%; background: var(--surface-panel); border: 2px solid var(--role-branch); }
  .done .note { border-left-color: var(--role-playing); }
  .done .note::before { border-color: var(--role-playing); background: var(--role-playing); }
  .now .note { border-image: linear-gradient(to bottom, var(--role-playing) 50%, var(--role-branch) 50%) 1; }
  .now .note::before { border-color: var(--role-playing); background: var(--role-playing);
    box-shadow: 0 0 0 3px var(--surface-panel), 0 0 0 5px var(--role-playing); }
  .bare .note::before { display: none; }
  .k { font-size: var(--text-term); font-weight: 700; color: var(--text-meta); }
  .done .k, .now .k { color: var(--role-playing); }
  .why { font-size: var(--text-term); line-height: 1.4; color: var(--text-meta); }
  .now .why { color: var(--text-primary); }
  .inline-why { display: none; }

  .row { display: flex; align-items: flex-start; border-bottom: 1px solid var(--rule-color); }
  .jump { flex: 1.4 1 0; min-width: 0; display: grid; grid-template-columns: 3ch 40px minmax(0, 1fr);
    align-items: start; gap: 0 var(--space-6); padding: 10px 0; text-align: left; }
  .row.jumpable { cursor: pointer; }
  .row.jumpable:hover { background: var(--surface-raised); }
  .current { background: var(--surface-raised); }
  .n { text-align: right; color: var(--text-meta); line-height: 40px; }
  .current .n { color: var(--role-playing); }
  .what { min-width: 0; display: flex; flex-direction: column; font-size: 14px; line-height: 1.4; }
  .t { font-size: 15px; line-height: 1.3; font-weight: 700; color: var(--text-bright); text-align: left; }
  .artist { text-align: left; }
  .artist:hover { text-decoration: underline; color: var(--text-bright); }
  .current .t { cursor: default; }
  /* what played stays as written, bold title included, and fades as a
     whole (Joel, 2026-12-17) */
  .played { opacity: .55; }
  .played:hover { opacity: 1; }
  .current :global(.cover) { outline: 2px solid var(--role-playing); outline-offset: 2px; }
  .album { flex: 1 1 0; min-width: 0; padding: 20px 0 0 var(--space-6); text-align: left; align-self: stretch;
    display: block; overflow: hidden; text-overflow: ellipsis; font-size: 13px; }
  button.album:hover { text-decoration: underline; color: var(--text-bright); }
  /* every row keeps the same columns, × or not: the album column above
     lines up only if this block is as wide on each row */
  .end { flex: none; display: grid; grid-template-columns: 2ch 13ch 2ch 32px 20px; gap: 0 var(--space-3); align-items: center;
    height: 40px; white-space: nowrap; padding: 10px var(--space-6) 0 var(--space-6); }
  /* the marks and the arrows are terminal glyphs: mono draws them whole */
  .src, .heart { text-align: center; font-family: var(--font-mono); }
  .src.Top, .src.Liked { color: var(--role-playing); }
  .src.Tail { color: var(--role-vector); }
  .heart { color: var(--role-playing); }
  .x { width: 32px; height: 32px; border-radius: 6px; color: var(--text-bright); font-size: var(--text-lg); line-height: 1; }
  .x:hover { background: var(--surface-raised); }
  .move { display: flex; flex-direction: column; }
  .mv { font-family: var(--font-mono); width: 20px; height: 16px; line-height: 1; color: var(--text-meta); border-radius: 3px; }
  .mv:hover { background: var(--surface-raised); color: var(--text-bright); }
  .mv:disabled { opacity: .25; cursor: default; }
  @media (max-width: 1100px) {
    .album { display: none; }
    .grp { grid-template-columns: minmax(0, 1fr); }
    .note { display: none; }
    .inline-why { display: block; }
  }
</style>

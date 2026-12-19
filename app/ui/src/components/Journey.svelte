<script lang="ts">
  // The journey as one playlist: what played, what plays, what is queued,
  // the horizon, then the next fork's branches written in the list's own
  // grammar (mockup "bottom A", 2026-12-17; drawn in Signal, 2026-12-19). The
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
  import Icon from "./Icon.svelte";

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
  /** Framed by a patch (0073): a stop of an artist outside it is marked. */
  const frame = $derived(view.journey.frame);
  const outside = (slug: string) => !!frame && !frame.artists.includes(slug);
  const range = (g: Group) => Array.from({ length: g.end - g.start + 1 }, (_, k) => g.start + k);
</script>

<section aria-label={t("the journey")}>
  <div class="head">
    <h2 class="sg-title">{t("the journey")}</h2>
    <span class="small meta">{plural(rows.length - from, "{n} track", "{n} tracks")} · {t("you are at {n}", { n: at - from + 1 })} · {t("{n} still to play", { n: view.queue.length })} ·
      {plural(view.journey.forks, "{n} fork so far", "{n} forks so far")}, {plural(view.journey.artists, "{n} artist traversed", "{n} artists traversed")}</span>
    {#if frame}
      <!-- framed by a patch (0073): which, a way out, and "apply" when it is heard before -->
      <span class="frame">
        <span class="sg-chip sg-chip-patch">
          <button class="fname" title={t("open the patch")} onclick={() => go({ name: "patch", slug: frame.slug, title: frame.name })}>{t("in {name}", { name: frame.name })}</button>
          <button class="leave" aria-label={t("leave the patch: the journey goes on, unframed")} title={t("leave the patch")} onclick={() => send("LeaveFrame")}><Icon name="close" size={12} stroke={2} /></button>
        </span>
        {#if !frame.applied}
          <button class="sg-btn sg-btn-s" onclick={() => send(frame.address ? { ApplyPatchAt: { address: frame.address } } : { ApplyPatch: { slug: frame.slug } })}>{t("apply this patch")}</button>
        {/if}
      </span>
    {/if}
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
              <span class="tn n">{#if i === at && view.current}<span class="eq" class:still={view.paused} aria-label={t(view.paused ? "paused" : "now playing")}><i></i><i></i><i></i></span>{:else}{i - from + 1}{/if}</span>
              <Cover url={info?.cover ?? null} size={44} alt={info?.album ? t("cover of {title}", { title: info.album }) : ""} />
              <span class="what">
                <button class="sg-name t" aria-label={t("play {title} now", { title: info?.title ?? stop.title })}
                  onclick={() => i !== at && send({ JumpTo: { row: i } })}>{info?.title ?? stop.title}</button>
                <span><button class="artist link" title={t("{name}'s card →", { name: stop.artist })}
                  onclick={() => go({ name: "artist", slug: stop.slug, hint: stop.artist })}>{stop.artist}</button>{#if outside(stop.slug)}
                  <span class="out" title={i > 0 ? t("outside the patch · tied to {name}", { name: rows[i - 1].artist }) : t("outside the patch")}>{t("outside the patch")}</span>{/if}</span>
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
                <button class="sg-ico sg-ico-s x" aria-label={t("remove {title} from the journey", { title: stop.title })} title={t("remove")} onclick={() => send({ RemoveQueued: { row: i } })}><Icon name="close" size={16} stroke={1.8} /></button>
                <span class="move">
                  <button class="mv" aria-label={t("move {title} up", { title: stop.title })} title={t("earlier")} disabled={i === at + 1} onclick={() => send({ MoveQueued: { row: i, step: -1 } })}><Icon name="up" size={14} stroke={2} /></button>
                  <button class="mv" aria-label={t("move {title} down", { title: stop.title })} title={t("later")} disabled={i === rows.length - 1} onclick={() => send({ MoveQueued: { row: i, step: 1 } })}><Icon name="down" size={14} stroke={2} /></button>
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
  /* the journey: one big glass panel; one rail on the right for every
     note and every branch (Signal) */
  section { flex-grow: 1; min-width: 0; margin: 0 48px 48px; padding: 28px; border-radius: var(--radius-l);
    background: var(--veil-1); border: 1px solid var(--line); display: flex; flex-direction: column; }
  .head { display: flex; flex-wrap: wrap; align-items: baseline; gap: 6px 14px; padding-bottom: 14px; }
  .head h2 { margin: 0; }
  .meta { color: var(--ink-quiet); }
  /* a group: its rows, and the right column with its name and reason */
  .grp { display: grid; grid-template-columns: minmax(0, 1fr) 320px; column-gap: 28px; }
  .rows { min-width: 0; display: flex; flex-direction: column; gap: 2px; padding: 10px 0; }
  .note { position: relative; display: flex; flex-direction: column; justify-content: center; gap: 4px; min-width: 0;
    padding-left: 26px; border-left: 3px solid var(--role-branch); }
  .note::before { content: ""; position: absolute; left: -9px; top: calc(50% - 7.5px); width: 15px; height: 15px;
    border-radius: 50%; background: var(--panel); border: 3px solid var(--role-branch); }
  .done .note { border-left-color: var(--role-playing); }
  .done .note::before { border-color: var(--role-playing); background: var(--role-playing); }
  .now .note { border-image: linear-gradient(to bottom, var(--role-playing) 50%, var(--role-branch) 50%) 1; }
  .now .note::before { border-color: var(--role-playing); background: var(--role-playing); box-shadow: 0 0 0 6px var(--role-playing-tint); }
  .bare .note::before { display: none; }
  .k { font-size: var(--size-label); font-weight: 700; letter-spacing: .06em; text-transform: uppercase; color: var(--role-branch); }
  .done .k, .now .k { color: var(--role-playing); }
  .why { font-size: var(--size-meta); line-height: 1.4; color: var(--ink-quiet); }
  .now .why { color: var(--ink); }
  .inline-why { display: none; }

  .row { display: flex; align-items: center; gap: 0 16px; padding: 0 12px; border-radius: 12px; }
  .jump { flex: 1.3 1 0; min-width: 0; display: grid; grid-template-columns: 28px 44px minmax(0, 1fr);
    align-items: center; gap: 0 16px; padding: 8px 0; text-align: left; }
  .row.jumpable { cursor: pointer; }
  .row.jumpable:hover { background: var(--veil-2); }
  .row.jumpable:hover .n { color: var(--ink); }
  .current { background: var(--role-playing-tint); }
  .n { display: flex; justify-content: flex-end; font-size: var(--size-label); color: var(--ink-quiet); }
  .current .n, .current .t { color: var(--role-playing); }
  /* what plays: three bars that move, still while paused */
  .eq { display: inline-flex; align-items: flex-end; gap: 2px; height: 14px; }
  .eq i { width: 3px; border-radius: 1px; background: var(--role-playing); animation: eq 900ms ease-in-out infinite alternate; }
  .eq i:nth-child(1) { height: 60%; }
  .eq i:nth-child(2) { height: 100%; animation-delay: -300ms; }
  .eq i:nth-child(3) { height: 40%; animation-delay: -600ms; }
  .eq.still i { animation: none; }
  @keyframes eq { to { height: 25%; } }
  @media (prefers-reduced-motion: reduce) { .eq i { animation: none; } }
  .what { min-width: 0; display: flex; flex-direction: column; font-size: var(--size-meta); line-height: 1.4; color: var(--ink-quiet); }
  .what > * { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .t { font-size: var(--size-text); color: var(--ink); text-align: left; }
  .artist { text-align: left; }
  .artist:hover { color: var(--role-catalog); }
  .current .t { cursor: default; }
  /* what played stays as written and fades as a whole (Joel, 2026-12-17) */
  .played { opacity: .55; }
  .played:hover { opacity: 1; }
  .album { flex: 1 1 0; min-width: 0; text-align: left; display: block; overflow: hidden; white-space: nowrap; text-overflow: ellipsis;
    font-size: var(--size-meta); color: var(--ink-quiet); }
  button.album:hover { color: var(--role-catalog); }
  /* every row keeps the same columns, × or not: the album column above
     lines up only if this block is as wide on each row */
  .end { flex: none; display: grid; grid-template-columns: 2ch 13ch 2ch 32px 20px; gap: 0 var(--space-3); align-items: center;
    white-space: nowrap; font-size: var(--size-label); }
  /* the marks are terminal glyphs: mono draws them whole */
  .src, .heart { text-align: center; font-family: var(--font-mono); }
  .src.Top, .src.Liked { color: var(--role-playing); }
  .src.Tail { color: var(--role-comfort); }
  .heart { color: var(--role-playing); }
  .x { color: var(--ink-quiet); }
  .x:hover { color: var(--role-danger); }
  .move { display: flex; flex-direction: column; }
  .mv { display: flex; align-items: center; justify-content: center; width: 20px; height: 16px; color: var(--ink-quiet); border-radius: 4px; }
  .mv:hover { background: var(--veil-2); color: var(--ink); }
  .mv:disabled { opacity: .25; cursor: default; }
  @media (max-width: 1100px) {
    section { margin: 0 24px 24px; padding: 20px; }
    .album { display: none; }
    .grp { grid-template-columns: minmax(0, 1fr); }
    .note { display: none; }
    .inline-why { display: block; }
  }
  /* framed by a patch (0073) */
  .frame { display: inline-flex; align-items: center; gap: 10px; margin-left: auto; }
  .frame .sg-chip { gap: 6px; padding-right: 6px; }
  .fname, .leave { color: inherit; }
  .fname:hover { text-decoration: underline; }
  .leave { display: inline-flex; padding: 3px; border-radius: 50%; }
  .leave:hover { background: var(--role-catalog-tint); }
  .out { margin-left: 8px; font-size: 11px; color: var(--ink-quiet); border: 1px dashed var(--line-strong); border-radius: var(--radius-pill); padding: 1px 8px; }
</style>

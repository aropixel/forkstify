<script lang="ts">
  // The next fork, under the journey's horizon: the branches on offer
  // written like the list's rows, and the artists without a card yet.
  // Choosing one adds it after the last queued track; choosing none lets
  // forkstify choose when the fork comes. The right column says each
  // one's number, its reason and its strength (mockup "bottom A",
  // 2026-12-17; drawn in Signal, 2026-12-19).
  import { send } from "../lib/frontier";
  import { go } from "../lib/route.svelte";
  import { mark, nature, reason } from "../lib/wording";
  import { t, plural } from "../lib/i18n/index.svelte";
  import type { State } from "../lib/bindings/State";
  import Icon from "./Icon.svelte";
  import Gauge from "./Gauge.svelte";
  import Cover from "./Cover.svelte";

  let { view, horizon }: { view: State; horizon: number } = $props();
  const gaps = $derived(view.gaps.length);
  /** A journey by album (0063): each branch is a whole album. */
  const byAlbum = $derived(view.journey.by_album);
  /** Framed by a patch (0073): an artist outside it is marked. */
  const frame = $derived(view.journey.frame);
  // an album's two ways in, on its row (Joel, 2026-12-13): now, in place
  // of the album on air and what was queued after it — or after, at the
  // end of the playlist, as a click on the branch does
  async function now(i: number) {
    await send({ Fork: { branch: i + 1, when: "NowForce" } });
    await send("Next");
  }
  const after = (i: number) => send({ Fork: { branch: i + 1, when: "EndOfBranch" } });
</script>

<div class="grp horizon">
  <div class="rows hz">
    <span class="tn n">{horizon}</span>
    <span class="gap" aria-hidden="true"></span>
    <span class="sg-name label">→ {t("horizon")}</span>
    <span class="small meta">{t("nothing drawn beyond: choose a branch to go on")}</span>
  </div>
  <div class="note">
    <span class="sg-title fork">{view.wandering ? t("wander") : view.queue.length === 0 ? t("fork now") : plural(view.queue.length, "fork in {n} track", "fork in {n} tracks")}</span>
    <span class="why bright">{t("choose one, or forkstify will when the fork comes")}</span>
    <span class="why">{plural(view.branches.length, "{n} branch", "{n} branches")}{gaps ? ` · ${plural(gaps, "{n} artist without a card yet", "{n} artists without a card yet")}` : ""}</span>
  </div>
</div>

{#each view.branches as branch, i}
  <div class="grp opt">
    <div class="rows wrap">
      <button class="opt-rows" aria-label={t("add branch {n} at the horizon", { n: i + 1 })} onclick={() => after(i)}>
        {#if byAlbum}
          <!-- an album: its cover, its title, its artist, how many tracks -->
          <span class="row">
            <span class="n"></span>
            <Cover url={view.branch_rows[i]?.[0]?.cover ?? null} size={44} />
            <span class="what"><span class="sg-name t one">{branch.label}</span>
              <span class="one">{branch.stops[0]?.artist ?? ""} <span class="meta small">{plural(branch.stops.length, "{n} track", "{n} tracks")}</span></span></span>
            <span></span>
          </span>
        {:else}
          {#each branch.stops as stop, j}
            {@const info = view.branch_rows[i]?.[j]}
            <span class="row">
              <span class="n"></span>
              <Cover url={info?.cover ?? null} size={44} />
              <span class="what"><span class="sg-name t one">{info?.title ?? stop.title}</span><span class="one">{stop.artist}{#if frame && !frame.artists.includes(stop.slug)}
                <span class="out" title={j > 0 ? t("outside the patch · tied to {name}", { name: branch.stops[j - 1].artist }) : t("outside the patch")}>{t("outside the patch")}</span>{/if}</span></span>
              <span class="tn small meta src {stop.source}" aria-hidden="true">{mark(stop.source)}</span>
            </span>
          {/each}
        {/if}
      </button>
    </div>
    <div class="note">
      <button class="node" aria-label={t("add branch {n} at the horizon", { n: i + 1 })} onclick={() => after(i)}>{i + 1}</button>
      {#if byAlbum}
        <span class="ways">
          <button class="sg-btn sg-btn-go sg-btn-s" title={view.current ? t("in place of the album on air, which stops here") : ""}
            onclick={() => now(i)}><Icon name="play" size={14} /> {t("play now")}</button>
          <button class="sg-btn sg-btn-s" title={t("at the end of the playlist")}
            onclick={() => after(i)}><Icon name="plus" size={14} /> {t("play after")}</button>
        </span>
      {:else}
        <button class="sg-btn sg-btn-s take" onclick={() => after(i)}>{t("take this branch")}</button>
      {/if}
      <span class="reason"><Gauge value={Math.min(5, branch.weight)} kind={nature(branch.reason)} /><span class="why bright">{reason(branch.reason)}</span></span>
    </div>
  </div>
{/each}

{#if gaps}
  {@const whys = [...new Set(view.gaps.map((g) => reason(g.why)))]}
  <div class="grp opt off">
    <div class="rows wrap chips">
      {#each view.gaps as gap, i}
        <button class="sg-chip chip" title={gap.pending ? t("its card is being made…") : `${reason(gap.why)} — ${t("look at it before keeping its card")}`}
          onclick={() => go({ name: "artist", slug: gap.slug, hint: gap.name })}>
          <span class="tn">{view.branches.length + i + 1}</span> {gap.name}{#if gap.pending}<span class="sg-spin"></span>{/if}</button>
      {/each}
    </div>
    <div class="note">
      <span class="k">{t("nearby, without a card yet")}</span>
      {#if whys.length === 1}<span class="why">{whys[0]}</span>{/if}
    </div>
  </div>
{/if}

<div class="actions">
  <button class="sg-btn" onclick={() => send("Reroll")}><span class="accent"><Icon name="reroll" size={18} /></span>
    {t(view.wandering ? "back to the journey" : "other branches")}</button>
  <!-- while wandering it draws other far directions: a wander is a
       proposal, and another one may suit better -->
  {#if !byAlbum}
    <button class="sg-btn" title={t(view.wandering ? "other directions far from the journey" : "directions far from the journey — they hold until you take one, or go back")}
      onclick={() => send({ Wander: { artist: null } })}><span class="accent">↗</span> {t(view.wandering ? "wander elsewhere" : "wander")}</button>
  {/if}
  {#if view.queue.length === 0 && view.branches.length > 0}
    <button class="sg-btn sg-btn-main" onclick={() => send("Auto")}>{t("let forkstify choose")}</button>
  {/if}
  {#if view.journey.forks > 0}
    <button class="sg-btn sg-btn-quiet" title={t("undo the last branch taken")} onclick={() => send("ForkUndo")}><span class="accent">↶</span> {t("back a branch")}</button>
  {/if}
  {#if !byAlbum}
    <span class="size small meta" role="group" aria-label={t("how many tracks a branch holds")}>
      <span>{t("tracks per branch")}</span>
      <button class="sg-ico sg-ico-s step" aria-label={t("one fewer")} disabled={view.size <= 1} onclick={() => send({ Size: { n: view.size - 1 } })}>−</button>
      <span class="tn bright">{view.size}</span>
      <button class="sg-ico sg-ico-s step" aria-label={t("one more")} disabled={view.size >= 9} onclick={() => send({ Size: { n: view.size + 1 } })}>+</button>
    </span>
  {/if}
</div>

<style>
  /* the same grid as the journey's groups above: rows, then the rail */
  .grp { display: grid; grid-template-columns: minmax(0, 1fr) 320px; column-gap: 28px; }
  .rows { min-width: 0; display: flex; flex-direction: column; }
  .note { position: relative; display: flex; flex-direction: column; justify-content: center; gap: 4px; min-width: 0;
    padding-left: 26px; border-left: 3px solid var(--role-branch); }
  .horizon .note::before { content: ""; position: absolute; left: -9px; top: calc(50% - 7.5px); width: 15px; height: 15px;
    border-radius: 50%; background: var(--panel); border: 3px solid var(--role-branch); }
  .k { font-size: var(--size-label); font-weight: 700; letter-spacing: .06em; text-transform: uppercase; color: var(--ink-quiet); }
  .why { font-size: var(--size-meta); line-height: 1.4; color: var(--ink-quiet); }
  .bright { color: var(--ink); }
  .meta { color: var(--ink-quiet); }

  .hz { flex-direction: row; align-items: center; justify-content: flex-start; gap: 16px; min-height: 104px; padding: 0 12px; }
  .hz .n { width: 28px; flex: none; text-align: right; font-size: var(--size-label); color: var(--ink-quiet); }
  .hz .gap { width: 44px; flex: none; }
  .hz .label { color: var(--role-branch); }
  .fork { color: var(--role-branch); }

  /* a branch on offer: its rows in a soft block, the rail dashed until
     it is taken; only the button takes it, the rest is not a trap */
  .opt .note { padding-left: 40px; border-left: 3px dashed rgba(167, 139, 255, .55); gap: 6px; }
  .off .note { border-left-color: var(--line-strong); }
  .wrap { padding: 6px 0; }
  .opt-rows { display: flex; flex-direction: column; width: 100%; padding: 12px; text-align: left; border-radius: var(--radius); }
  .opt-rows:hover { background: var(--veil-2); }
  .row { display: grid; grid-template-columns: 44px minmax(0, 1fr) auto; align-items: center; gap: 0 16px; padding: 5px 0; width: 100%; }
  .row .n { display: none; }
  .row .src { font-family: var(--font-mono); }
  .src.Top, .src.Liked { color: var(--role-playing); }
  .src.Tail { color: var(--role-comfort); }
  .what { min-width: 0; display: flex; flex-direction: column; font-size: var(--size-meta); line-height: 1.4; color: var(--ink-quiet); }
  .t { font-size: var(--size-text); color: var(--ink); }
  .one { display: block; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .node { position: absolute; left: -18px; top: calc(50% - 16px); width: 32px; height: 32px;
    border: 2px solid var(--role-branch); border-radius: 50%; background: var(--panel); font-family: var(--font-display);
    font-weight: 700; font-size: var(--size-meta); color: var(--role-branch); }
  .node:hover { background: var(--role-branch); color: var(--ink-on-light); box-shadow: 0 0 0 6px var(--role-branch-tint); }
  .take { align-self: flex-start; }
  .reason { display: flex; align-items: flex-start; gap: var(--space-5); }
  .reason > :global(.gauge) { margin-top: 3px; }
  .ways { display: flex; flex-wrap: wrap; gap: 6px; }
  .accent { color: var(--role-branch); display: inline-flex; }

  .chips { flex-direction: row; flex-wrap: wrap; align-content: center; gap: 8px; padding: 18px 12px; }
  .chip { border-style: dashed; }

  .actions { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; margin-top: 20px; padding-top: 20px; border-top: 1px solid var(--line); }
  .size { display: inline-flex; align-items: center; gap: 4px; margin-left: auto; }
  .size > span:first-child { margin-right: 6px; }
  .step { font-size: var(--size-name); color: var(--ink); border: 1px solid var(--line-strong); }

  /* narrow: the rail goes under its rows, the branch's way in with it */
  @media (max-width: 1100px) {
    .grp { grid-template-columns: minmax(0, 1fr); }
    .horizon .note { border-left: 0; padding-left: 0; }
    .horizon .note::before { display: none; }
    .opt .note { border-left: 0; padding: 0 0 12px 12px; }
    .node { position: static; align-self: flex-start; }
  }
  .out { margin-left: 8px; font-size: 11px; color: var(--ink-quiet); border: 1px dashed var(--line-strong); border-radius: var(--radius-pill); padding: 1px 8px; }
</style>

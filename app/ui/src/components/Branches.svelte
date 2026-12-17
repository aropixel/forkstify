<script lang="ts">
  // The next fork, under the journey's horizon: the branches on offer
  // written like the list's rows, and the artists without a card yet.
  // Choosing one adds it after the last queued track; choosing none lets
  // forkstify choose when the fork comes. The right column says each
  // one's number, its reason and its strength (mockup "bottom A", in mono
  // and Work Sans, 2026-12-17).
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
    <span class="mono label">→ {t("horizon")}</span>
    <span class="small">{t("nothing drawn beyond: choose a branch to go on")}</span>
  </div>
  <div class="note">
    <span class="fork">{view.wandering ? t("wander") : view.queue.length === 0 ? t("fork now") : plural(view.queue.length, "fork in {n} track", "fork in {n} tracks")}</span>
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
            <Cover url={view.branch_rows[i]?.[0]?.cover ?? null} size={40} />
            <span class="what"><span class="mono t one">{branch.label}</span>
              <span class="one">{branch.stops[0]?.artist ?? ""} <span class="meta small">{plural(branch.stops.length, "{n} track", "{n} tracks")}</span></span></span>
            <span></span>
          </span>
        {:else}
          {#each branch.stops as stop, j}
            {@const info = view.branch_rows[i]?.[j]}
            <span class="row">
              <span class="n"></span>
              <Cover url={info?.cover ?? null} size={40} />
              <span class="what"><span class="mono t one">{info?.title ?? stop.title}</span><span class="one">{stop.artist}</span></span>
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
          <button class="btn way" title={view.current ? t("in place of the album on air, which stops here") : ""}
            onclick={() => now(i)}><span class="accent">▶︎</span> {t("play now")}</button>
          <button class="btn way" title={t("at the end of the playlist")}
            onclick={() => after(i)}><span class="accent">+</span> {t("play after")}</button>
        </span>
      {:else}
        <button class="take" onclick={() => after(i)}>{t("take this branch")}</button>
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
        <button class="small chip" title={gap.pending ? t("its card is being made…") : `${reason(gap.why)} — ${t("look at it before keeping its card")}`}
          onclick={() => go({ name: "artist", slug: gap.slug, hint: gap.name })}>
          <span class="meta">{view.branches.length + i + 1}</span> {gap.name}{#if gap.pending}<span class="meta">…</span>{/if}</button>
      {/each}
    </div>
    <div class="note">
      <span class="k">{t("nearby, without a card yet")}</span>
      {#if whys.length === 1}<span class="why">{whys[0]}</span>{/if}
    </div>
  </div>
{/if}

<div class="actions">
  <button class="btn" onclick={() => send("Reroll")}><span class="accent"><Icon name="reroll" size={18} /></span>
    {t(view.wandering ? "back to the journey" : "other branches")}</button>
  <!-- while wandering it draws other far directions: a wander is a
       proposal, and another one may suit better -->
  {#if !byAlbum}
    <button class="btn" title={t(view.wandering ? "other directions far from the journey" : "directions far from the journey — they hold until you take one, or go back")}
      onclick={() => send({ Wander: { artist: null } })}><span class="accent">↗</span> {t(view.wandering ? "wander elsewhere" : "wander")}</button>
  {/if}
  {#if view.queue.length === 0 && view.branches.length > 0}
    <button class="btn" onclick={() => send("Auto")}>{t("let forkstify choose")}</button>
  {/if}
  {#if view.journey.forks > 0}
    <button class="btn" title={t("undo the last branch taken")} onclick={() => send("ForkUndo")}><span class="accent">↶</span> {t("back a branch")}</button>
  {/if}
  {#if !byAlbum}
    <span class="size small meta" role="group" aria-label={t("how many tracks a branch holds")}>
      <span>{t("tracks per branch")}</span>
      <button class="step" aria-label={t("one fewer")} disabled={view.size <= 1} onclick={() => send({ Size: { n: view.size - 1 } })}>−</button>
      <span class="tn bright">{view.size}</span>
      <button class="step" aria-label={t("one more")} disabled={view.size >= 9} onclick={() => send({ Size: { n: view.size + 1 } })}>+</button>
    </span>
  {/if}
</div>

<style>
  /* the same grid as the journey's groups above: rows, then the column */
  .grp { display: grid; grid-template-columns: minmax(0, 1fr) 340px; column-gap: var(--space-9); }
  .rows { min-width: 0; display: flex; flex-direction: column; }
  .note { position: relative; display: flex; flex-direction: column; justify-content: center; gap: var(--space-1); min-width: 0;
    padding-left: var(--space-8); border-left: 2px solid var(--role-branch); font-family: var(--font-mono); font-size: var(--text-cell); }
  .note button { font-family: var(--font-mono); }
  .horizon .note::before { content: ""; position: absolute; left: -7px; top: calc(50% - 6px); width: 12px; height: 12px; box-sizing: border-box;
    border-radius: 50%; background: var(--surface-panel); border: 2px solid var(--role-branch); }
  .k { font-size: var(--text-term); font-weight: 700; color: var(--text-meta); }
  .why { font-size: var(--text-term); line-height: 1.4; color: var(--text-meta); }
  .bright { color: var(--text-primary); }

  .hz { flex-direction: row; align-items: center; justify-content: flex-start; gap: var(--space-6); min-height: 104px; }
  .hz .n { width: 3ch; flex: none; text-align: right; color: var(--text-meta); }
  .hz .gap { width: 40px; flex: none; }
  .hz .label { font-weight: 700; color: var(--role-branch); }
  .fork { font-size: var(--text-lg); font-weight: 700; line-height: var(--leading-tight); color: var(--role-branch); }

  /* a branch on offer: its rows, quieter than the journey's until hovered */
  .opt .note { border-left-style: dashed; gap: var(--space-3); }
  .off .note { border-left-color: var(--text-dim); }
  .wrap { padding: var(--space-8) 0; border-top: 1px solid var(--rule-color); }
  .opt-rows { display: flex; flex-direction: column; width: 100%; text-align: left; border-radius: 6px; opacity: .6; }
  .opt-rows:hover { opacity: 1; background: var(--surface-raised); }
  .row { display: grid; grid-template-columns: 3ch 40px minmax(0, 1fr) auto; align-items: start; gap: 0 var(--space-6);
    padding: 6px var(--space-6) 6px 0; box-sizing: border-box; width: 100%; }
  .row .src { line-height: 40px; font-family: var(--font-mono); }
  .src.Top, .src.Liked { color: var(--role-playing); }
  .src.Tail { color: var(--role-vector); }
  .what { min-width: 0; display: flex; flex-direction: column; font-size: 14px; line-height: 1.4; }
  .t { font-size: 16px; line-height: 1.3; font-weight: 700; color: var(--text-bright); }
  .one { display: block; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .node { position: absolute; left: -17px; top: calc(50% - 16px); width: 32px; height: 32px; box-sizing: border-box;
    border: 2px solid var(--role-branch); border-radius: 50%; background: var(--surface-panel); font-weight: 700; color: var(--role-branch); }
  .node:hover { background: var(--role-branch); color: var(--text-on-accent); }
  .take { align-self: flex-start; min-height: 28px; text-align: left; font-size: var(--text-term); font-weight: 700; color: var(--role-branch); white-space: nowrap; }
  .take:hover { opacity: .6; }
  .reason { display: flex; align-items: flex-start; gap: var(--space-5); }
  .reason > :global(.gauge) { margin-top: 4px; }
  .ways { display: flex; flex-wrap: wrap; gap: var(--space-3); }
  .way { min-height: 32px; padding: 0 var(--space-5); font-size: var(--text-term); }
  .accent { color: var(--role-branch); display: inline-flex; }

  .chips { flex-direction: row; flex-wrap: wrap; align-content: center; gap: var(--space-3); padding-left: calc(3ch + var(--space-6)); }
  .chip { min-height: 32px; box-sizing: border-box; padding: 0 var(--space-5); border: 1px dashed var(--text-dim); border-radius: 6px;
    display: inline-flex; align-items: center; gap: var(--gap-cell); color: var(--text-primary); }
  .chip:hover { background: var(--surface-raised); }

  .actions { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-6); margin-top: var(--space-6); }
  .size { display: inline-flex; align-items: center; gap: var(--space-3); margin-left: var(--space-6); }
  .step { width: 24px; height: 24px; border-radius: 4px; border: 1px solid var(--text-dim); color: var(--text-bright); }
  .step:hover { background: var(--surface-raised); }
  .step:disabled { opacity: .4; cursor: default; }

  /* narrow: the column goes under its rows, the branch's way in with it */
  @media (max-width: 1100px) {
    .grp { grid-template-columns: minmax(0, 1fr); }
    .horizon .note { border-left: 0; padding-left: 0; }
    .horizon .note::before { display: none; }
    .opt .note { border-left: 0; padding: 0 0 var(--space-6) calc(3ch + var(--space-6)); }
    .node { position: static; align-self: flex-start; }
  }
</style>

<script lang="ts">
  // The next fork: the branches on offer, and the artists without a card
  // yet. Choosing one adds it after the last queued track; choosing none
  // lets forkstify choose when the fork comes.
  import { send } from "../lib/frontier";
  import { go } from "../lib/route.svelte";
  import { nature, reason } from "../lib/wording";
  import { t, plural } from "../lib/i18n/index.svelte";
  import type { State } from "../lib/bindings/State";
  import Icon from "./Icon.svelte";
  import Gauge from "./Gauge.svelte";

  let { view }: { view: State } = $props();
  const gaps = $derived(view.gaps.length);
  /** A journey by album (0063): each branch is a whole album. */
  const byAlbum = $derived(view.journey.by_album);
  // the trunk runs down to the journey's horizon, under the part that
  // sticks: it starts where the trunk starts when nothing has scrolled
  // an album's two ways in, on its row (Joel, 2026-12-13): now, in place
  // of the album on air and what was queued after it — or after, at the
  // end of the playlist, as the cover's click does
  async function now(i: number) {
    await send({ Fork: { branch: i + 1, when: "NowForce" } });
    await send("Next");
  }
  const after = (i: number) => send({ Fork: { branch: i + 1, when: "EndOfBranch" } });
  let trunk = $state<HTMLElement | null>(null);
  let trunkTop = $state(0);
  $effect(() => {
    view.wandering; view.queue.length; view.branches.length;
    trunkTop = trunk?.offsetTop ?? 0;
  });
</script>

<aside aria-label={t("next fork")} style="--trunk-top: {trunkTop}px">
  <div class="stick">
  <div class="intro">
    <span class="mono fork">{view.wandering ? t("wander") : view.queue.length === 0 ? t("fork now") : plural(view.queue.length, "fork in {n} track", "fork in {n} tracks")}</span>
    <span>{t("choose one, or forkstify will when the fork comes")}</span>
    <span class="meta">{plural(view.branches.length, "{n} branch", "{n} branches")}{gaps ? ` · ${plural(gaps, "{n} artist without a card yet", "{n} artists without a card yet")}` : ""}</span>
  </div>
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
  </div>
  {#if !byAlbum}
  <div class="size small meta" role="group" aria-label={t("how many tracks a branch holds")}>
    <span>{t("tracks per branch")}</span>
    <button class="step" aria-label={t("one fewer")} disabled={view.size <= 1} onclick={() => send({ Size: { n: view.size - 1 } })}>−</button>
    <span class="mono bright">{view.size}</span>
    <button class="step" aria-label={t("one more")} disabled={view.size >= 9} onclick={() => send({ Size: { n: view.size + 1 } })}>+</button>
  </div>
  {/if}
  <div class="trunk" bind:this={trunk}>
    <div class="list">
      {#each view.branches as branch, i}
        {@const covers = (view.branch_rows[i] ?? []).map((r) => r.cover).filter(Boolean).slice(0, byAlbum ? 1 : 3)}
        <article>
          <span class="twig" aria-hidden="true"></span>
          <button class="mos" aria-label={t("add branch {n} at the horizon", { n: i + 1 })}
            onclick={() => after(i)}>
            <span class="mono mos-n">{i + 1}</span>
            {#each covers as url}<img src={url} alt="" />{/each}
          </button>
          <!-- Fork 4: the tracks first, artist then title, the reason
               under them, the strength on the right (Joel, 2026-12-09) -->
          <div class="body">
            <div class="text">
              {#if byAlbum}
                <!-- an album: its title, its artist, how many tracks -->
                <span class="mono stop"><span class="bright album">{branch.label}</span></span>
                <span class="mono stop"><span class="bright">{branch.stops[0]?.artist ?? ""}</span> <span class="small meta">{plural(branch.stops.length, "{n} track", "{n} tracks")}</span></span>
              {:else}
              {#each branch.stops as stop, j}
                <span class="mono stop"><span class="bright">{stop.artist}</span> <span class="small meta">{view.branch_rows[i]?.[j]?.title ?? stop.title}</span></span>
              {/each}
              {/if}
              <span class="mono small reason">{reason(branch.reason)}</span>
              {#if byAlbum}
                <span class="ways">
                  <button class="btn small way" title={view.current ? t("in place of the album on air, which stops here") : ""}
                    onclick={() => now(i)}><span class="accent">▶︎</span> {t("play now")}</button>
                  <button class="btn small way" title={t("at the end of the playlist")}
                    onclick={() => after(i)}><span class="accent">+</span> {t("play after")}</button>
                </span>
              {/if}
            </div>
            <Gauge value={Math.min(5, branch.weight)} kind={nature(branch.reason)} />
          </div>
        </article>
      {/each}
      {#if gaps}
        {@const whys = [...new Set(view.gaps.map((g) => reason(g.why)))]}
        <article>
          <span class="twig off gap" aria-hidden="true"></span>
          <div class="nearby">
            <span class="small meta">{t("nearby, without a card yet")}{whys.length === 1 ? ` (${whys[0]})` : ""}</span>
            <div class="chips">
              {#each view.gaps as gap, i}
                <button class="mono small chip" title={gap.pending ? t("its card is being made…") : `${reason(gap.why)} — ${t("look at it before keeping its card")}`}
                  onclick={() => go({ name: "artist", slug: gap.slug, hint: gap.name })}>
                  <span class="meta">{view.branches.length + i + 1}</span> {gap.name}{#if gap.pending}<span class="meta">…</span>{/if}</button>
              {/each}
            </div>
          </div>
        </article>
      {/if}
    </div>
  </div>
  </div>
</aside>


<style>
  aside { flex: 1 1 520px; min-width: 0; position: relative; padding: 0 var(--space-9) calc(var(--space-9) + 21px) 0; }
  aside::before { content: ""; position: absolute; left: 0; width: 2px; top: var(--trunk-top);
    bottom: calc(var(--space-9) + 21px); background: var(--role-branch); }
  /* a long journey scrolls; the next fork stays in sight under the bar */
  .stick { position: sticky; top: var(--stick, 0px); z-index: 1; display: flex; flex-direction: column; gap: var(--space-8);
    padding-top: var(--space-9); background: var(--surface-panel); box-sizing: border-box;
    max-height: calc(100vh - var(--stick, 0px)); overflow-y: auto; }
  .intro, .actions, .size { padding-left: var(--space-9); }
  .size { display: flex; align-items: center; gap: var(--space-3); margin-top: calc(-1 * var(--space-5)); }
  .step { width: 24px; height: 24px; border-radius: 4px; border: 1px solid var(--text-dim); color: var(--text-bright); }
  .step:hover { background: var(--surface-raised); }
  .step:disabled { opacity: .4; cursor: default; }
  .intro { display: flex; flex-direction: column; }
  .fork { font-size: var(--text-xl); font-weight: 700; line-height: var(--leading-tight); color: var(--role-branch); }
  .actions { display: flex; flex-wrap: wrap; gap: var(--space-6); }
  .accent { color: var(--role-branch); display: inline-flex; }
  .trunk { flex-grow: 1; margin-top: 33px; border-left: 2px solid var(--role-branch); }
  .list { margin-top: -33px; display: flex; flex-direction: column; gap: 32px; }
  article { display: flex; align-items: flex-start; gap: var(--space-6); }
  .twig { width: 24px; flex: none; border-top: 2px solid var(--role-branch); margin-top: 33px; }
  .twig.off { border-top-color: var(--text-dim); }
  .mos { flex: none; box-sizing: content-box; width: 64px; height: 64px; display: grid; grid-template-columns: 32px 32px;
    grid-template-rows: 32px 32px; border: 2px solid var(--role-branch); border-radius: 6px; overflow: hidden; color: var(--role-branch); }
  .mos:hover { background: var(--role-branch); color: var(--text-on-accent); }
  .mos-n { display: flex; align-items: center; justify-content: center; font-weight: 700; }
  .mos img { display: block; width: 32px; height: 32px; object-fit: cover; }
  .body { flex-grow: 1; min-width: 0; display: flex; align-items: flex-start; justify-content: space-between; gap: var(--space-8); }
  .body > :global(.gauge) { margin-top: 6px; }
  .text { display: flex; flex-direction: column; min-width: 0; }
  .stop { line-height: 1.45; }
  .stop .bright { font-weight: 700; }
  .stop .album { font-size: var(--text-lg); }
  .reason { margin-top: var(--space-6); line-height: 1.4; }
  .ways { display: flex; flex-wrap: wrap; gap: var(--space-3); margin-top: var(--space-5); }
  .way { min-height: 32px; padding: 0 var(--space-5); }
  .bright { color: var(--text-bright); }
  .twig.gap { margin-top: 24px; }
  .nearby { min-width: 0; display: flex; flex-direction: column; gap: var(--space-3); padding-top: 15px; }
  .chips { display: flex; flex-wrap: wrap; gap: var(--space-3); }
  .chip { min-height: 32px; box-sizing: border-box; padding: 0 var(--space-5); border: 1px dashed var(--text-dim); border-radius: 6px;
    display: inline-flex; align-items: center; gap: var(--gap-cell); color: var(--text-primary); }
  .chip:hover { background: var(--surface-raised); }
</style>

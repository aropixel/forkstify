<script lang="ts">
  // The next fork: the branches on offer, and the artists without a card
  // yet. Choosing one adds it after the last queued track; choosing none
  // lets forkstify choose when the fork comes.
  import { send } from "../lib/frontier";
  import { go } from "../lib/route.svelte";
  import { mark, nature, reason } from "../lib/wording";
  import type { State } from "../lib/bindings/State";
  import Icon from "./Icon.svelte";

  let { view }: { view: State } = $props();
  const gaps = $derived(view.gaps.length);
  // the trunk runs down to the journey's horizon, under the part that
  // sticks: it starts where the trunk starts when nothing has scrolled
  let trunk = $state<HTMLElement | null>(null);
  let trunkTop = $state(0);
  $effect(() => {
    view.wandering; view.queue.length; view.branches.length;
    trunkTop = trunk?.offsetTop ?? 0;
  });
</script>

<aside aria-label="next fork" style="--trunk-top: {trunkTop}px">
  <div class="stick">
  <div class="intro">
    <span class="mono fork">{view.wandering ? "wander" : view.queue.length === 0 ? "fork now" : `fork in ${view.queue.length} track${view.queue.length === 1 ? "" : "s"}`}</span>
    <span>choose one, or forkstify will when the fork comes</span>
    <span class="meta">{view.branches.length} branch{view.branches.length === 1 ? "" : "es"}{gaps ? ` · ${gaps} artist${gaps === 1 ? "" : "s"} without a card yet` : ""}</span>
  </div>
  <div class="actions">
    <button class="btn" onclick={() => send("Reroll")}><span class="accent"><Icon name="reroll" size={18} /></span>
      {view.wandering ? "back to the journey" : "other branches"}</button>
    {#if !view.wandering}
      <button class="btn" title="directions far from the journey — they hold until you take one, or go back"
        onclick={() => send({ Wander: { artist: null } })}><span class="accent">↗</span> wander</button>
    {/if}
    {#if view.queue.length === 0 && view.branches.length > 0}
      <button class="btn" onclick={() => send("Auto")}>let forkstify choose</button>
    {/if}
    {#if view.journey.forks > 0}
      <button class="btn" title="undo the last branch taken" onclick={() => send("ForkUndo")}><span class="accent">↶</span> back a branch</button>
    {/if}
  </div>
  <div class="size small meta" role="group" aria-label="how many tracks a branch holds">
    <span>tracks per branch</span>
    <button class="step" aria-label="one fewer" disabled={view.size <= 1} onclick={() => send({ Size: { n: view.size - 1 } })}>−</button>
    <span class="mono bright">{view.size}</span>
    <button class="step" aria-label="one more" disabled={view.size >= 9} onclick={() => send({ Size: { n: view.size + 1 } })}>+</button>
  </div>
  <div class="trunk" bind:this={trunk}>
    <div class="list">
      {#each view.branches as branch, i}
        {@const covers = (view.branch_rows[i] ?? []).map((r) => r.cover).filter(Boolean).slice(0, 3)}
        <article>
          <span class="twig" aria-hidden="true"></span>
          <button class="mos" aria-label="add branch {i + 1} at the horizon"
            onclick={() => send({ Fork: { branch: i + 1, when: "EndOfBranch" } })}>
            <span class="mono mos-n">{i + 1}</span>
            {#each covers as url}<img src={url} alt="" />{/each}
          </button>
          <div class="body">
            <div class="mono chain">
              {#each branch.artists as name, k}{#if k > 0}<span class="accent" aria-hidden="true">→</span>{/if}<span>{name}</span>{/each}
            </div>
            <span class="mono small reason {nature(branch.reason)}">{reason(branch.reason)}</span>
            <div class="mono small stops">
              {#each branch.stops as stop}
                <span><span class="src {stop.source}" aria-hidden="true">{mark(stop.source)}</span>
                  <span class="bright">{stop.title}</span> <span class="dim">—</span> {stop.artist}</span>
              {/each}
            </div>
          </div>
        </article>
      {/each}
      {#each view.gaps as gap, i}
        <article>
          <span class="twig off" aria-hidden="true"></span>
          <span class="mos off" aria-hidden="true"><span class="mono mos-n">{view.branches.length + i + 1}</span></span>
          <div class="body">
            <button class="mono bright-ish gapname" title="look at it before keeping its card"
              onclick={() => go({ name: "artist", slug: gap.slug, hint: gap.name })}>{gap.name}</button>
            <span class="mono small {nature(gap.why)}">{reason(gap.why)}</span>
            <span class="small meta">no card yet ·
              {#if gap.pending}its card is being made…{:else}<button class="link" onclick={() => go({ name: "artist", slug: gap.slug, hint: gap.name })}>look at it</button>{/if}
            </span>
          </div>
        </article>
      {/each}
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
  .mos.off { border: 2px dashed var(--text-dim); color: var(--text-meta); }
  .body { display: flex; flex-direction: column; gap: var(--space-1); min-width: 0; flex-grow: 1; }
  .chain { display: flex; flex-wrap: wrap; gap: 0 var(--gap-cell); font-weight: 700; color: var(--text-bright); }
  .reason { line-height: 1.4; }
  .vec { color: var(--role-vector); }
  .aud { color: var(--text-meta); }
  .stops { display: flex; flex-direction: column; margin: var(--space-3) 0; }
  .bright { color: var(--text-bright); }
  .bright-ish { font-weight: 700; }
  .gapname { text-align: left; }
  .gapname:hover { opacity: .5; }
  .dim { color: var(--text-dim); }
  .src.Top, .src.Liked { color: var(--role-playing); }
  .src.Tail { color: var(--role-vector); }
  .link { color: var(--role-edit); text-decoration: underline; }
  .link:hover { opacity: .5; }
</style>

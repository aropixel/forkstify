<script lang="ts" module>
  export type Written = { to: string; name: string; kind: string; proximity: number; note: string; as: "link" | "mine" };
</script>

<script lang="ts">
  // One link being written (3.3b): towards whom, of what type, how close,
  // and why in one sentence — kept in the card (shared, proposable) or as
  // a connection of one's own (only yours, no type, no note).
  import { ask } from "../lib/frontier";
  import { label } from "../lib/wording";
  import type { Kind } from "../lib/bindings/Kind";

  type Target = { slug: string; name: string };

  let { from, kinds, target = null, initial = null, ways = "both", onsubmit, oncancel }: {
    from: string;
    kinds: Kind[];
    /** Fixed when editing or keeping a guess; searched otherwise. */
    target?: Target | null;
    initial?: { kind: string; proximity: number; note: string } | null;
    ways?: "both" | "link" | "mine";
    onsubmit: (w: Written) => void;
    oncancel: () => void;
  } = $props();

  // the props seed the form once: what is typed afterwards is the user's
  // svelte-ignore state_referenced_locally
  let to = $state<Target | null>(target);
  let query = $state("");
  let found = $state<Target[]>([]);
  // svelte-ignore state_referenced_locally
  let kind = $state(initial?.kind && kinds.some((k) => k.kind === initial!.kind) ? initial.kind : (kinds.find((k) => k.kind === "similar") ?? kinds[0])?.kind ?? "similar");
  // svelte-ignore state_referenced_locally
  let proximity = $state(initial?.proximity ?? kinds.find((k) => k.kind === kind)?.proximity ?? 3);
  // svelte-ignore state_referenced_locally
  let touched = $state(initial !== null);
  // svelte-ignore state_referenced_locally
  let note = $state(initial?.note ?? "");

  $effect(() => {
    const q = query.trim();
    if (!q || to) { found = []; return; }
    ask({ Collection: { filter: q } }).then((r) => {
      if (typeof r === "object" && "Collection" in r && query.trim() === q) {
        found = r.Collection.filter((a) => a.slug && a.slug !== from).slice(0, 8).map((a) => ({ slug: a.slug!, name: a.name }));
      }
    });
  });

  function pickKind(k: string) {
    kind = k;
    // the closeness follows the type's default until it is set by hand
    if (!touched) proximity = kinds.find((x) => x.kind === k)?.proximity ?? proximity;
  }
  const submit = (as: "link" | "mine") => to && onsubmit({ to: to.slug, name: to.name, kind, proximity, note: note.trim(), as });
</script>

<div class="editor">
  {#if to}
    <span class="mono">→ <b>{to.name}</b>
      {#if !target}<button class="link" onclick={() => (to = null)}>change</button>{/if}</span>
  {:else}
    <input class="mono" type="search" placeholder="an artist in your catalog" bind:value={query} />
    {#if found.length}
      <div class="found">
        {#each found as artist}<button class="mono pick" onclick={() => { to = artist; query = ""; }}>{artist.name}</button>{/each}
      </div>
    {/if}
  {/if}
  {#if ways !== "mine"}
    <div class="row" role="group" aria-label="link type">
      {#each kinds as k}
        <button class="chip mono" class:on={k.kind === kind} aria-pressed={k.kind === kind} onclick={() => pickKind(k.kind)}>{label(k.kind)}</button>
      {/each}
    </div>
  {/if}
  <div class="row" role="group" aria-label="closeness">
    <span class="small meta">closeness</span>
    {#each [1, 2, 3, 4, 5] as n}
      <button class="chip mono" class:on={n === proximity} aria-pressed={n === proximity} onclick={() => { proximity = n; touched = true; }}>{n}</button>
    {/each}
  </div>
  {#if ways !== "mine"}
    <input class="mono" type="text" placeholder="why, in one sentence (shared with the link)" bind:value={note} />
  {/if}
  <div class="row">
    {#if ways !== "mine"}
      <button class="btn" disabled={!to} onclick={() => submit("link")}>{ways === "link" && target ? "save the link" : "write it in the card"}</button>
    {/if}
    {#if ways !== "link"}
      <button class="btn" disabled={!to} onclick={() => submit("mine")}>{ways === "mine" && target ? "save" : "keep it mine"}</button>
    {/if}
    <button class="link" onclick={oncancel}>cancel</button>
  </div>
  {#if ways === "both"}
    <span class="small meta">in the card: shared, and proposable to the reference · mine: only you, never proposed</span>
  {/if}
</div>

<style>
  .editor { display: flex; flex-direction: column; gap: var(--space-3); padding: var(--space-5) var(--space-6);
    border: 1px dashed var(--role-edit); border-radius: 6px; }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-3); }
  .found { display: flex; flex-wrap: wrap; gap: var(--space-3); }
  .pick { color: var(--text-bright); text-decoration: underline; }
  .pick:hover { opacity: .5; }
  .chip { min-width: 32px; padding: 2px var(--space-3); border: 1px solid var(--text-dim); border-radius: 4px; color: var(--text-meta); }
  .chip.on { border-color: var(--role-edit); color: var(--role-edit); font-weight: 700; }
  .chip:hover { opacity: .5; }
  .link { color: var(--role-edit); text-decoration: underline; }
  .link:hover { opacity: .5; }
  input { padding: var(--space-2) var(--space-3); }
  button:disabled { opacity: .4; cursor: default; }
</style>

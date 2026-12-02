<script lang="ts" module>
  export type Written = { to: string; name: string; kind: string; proximity: number; note: string; as: "link" | "mine" };
</script>

<script lang="ts">
  // One link being written (3.3b), in a modal as the mockup "Artist card
  // C · add an artist" draws it: towards whom, how they are linked, how
  // close, kept as a link in the card (shared, proposable) or as a
  // connection of one's own (only yours, no type, no note) — and how it
  // will read at a fork.
  import { onMount } from "svelte";
  import { ask } from "../lib/frontier";
  import { label } from "../lib/wording";
  import type { Kind } from "../lib/bindings/Kind";
  import Gauge from "./Gauge.svelte";
  import Icon from "./Icon.svelte";

  type Target = { slug: string; name: string };

  let { from, fromName, kinds, target = null, initial = null, ways = "both", lean = "link", title = null, onsubmit, oncancel }: {
    from: string;
    fromName: string;
    kinds: Kind[];
    /** Fixed when editing or keeping a guess; searched otherwise. */
    target?: Target | null;
    initial?: { kind: string; proximity: number; note: string } | null;
    ways?: "both" | "link" | "mine";
    /** Where "keep it as" starts when both are open. */
    lean?: "link" | "mine";
    title?: string | null;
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
  // svelte-ignore state_referenced_locally
  let as = $state<"link" | "mine">(ways === "both" ? lean : ways);
  let search = $state<HTMLInputElement | null>(null);

  $effect(() => {
    const q = query.trim();
    if (!q || to) { found = []; return; }
    ask({ Collection: { filter: q } }).then((r) => {
      if (typeof r === "object" && "Collection" in r && query.trim() === q) {
        found = r.Collection.filter((a) => a.slug && a.slug !== from).slice(0, 6).map((a) => ({ slug: a.slug!, name: a.name }));
      }
    });
  });

  onMount(() => {
    search?.focus();
    const esc = (e: KeyboardEvent) => e.key === "Escape" && oncancel();
    window.addEventListener("keydown", esc);
    return () => window.removeEventListener("keydown", esc);
  });

  function pickKind(k: string) {
    kind = k;
    // the closeness follows the type's default until it is set by hand
    if (!touched) proximity = kinds.find((x) => x.kind === k)?.proximity ?? proximity;
  }
  const heading = $derived(title ?? (target ? `${fromName} → ${target.name}` : `add an artist next to ${fromName}`));
  const preview = $derived(as === "mine" ? "yours" : `${label(kind)}${note.trim() ? ` — ${note.trim()}` : ""}`);
  const submit = () => to && onsubmit({ to: to.slug, name: to.name, kind, proximity, note: note.trim(), as });
</script>

<div class="scrim">
  <button class="away" aria-label="close without saving" onclick={oncancel}></button>
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="link-title">
    <div class="top">
      <div class="col">
        <h2 id="link-title">{heading}</h2>
        <span class="small meta">a branch can then go from one to the other{as === "link" ? ", with your reason" : ""}</span>
      </div>
      <button class="ico" aria-label="close" title="close" onclick={oncancel}><Icon name="close" /></button>
    </div>

    {#if !target}
      <div class="col field">
        <label for="link-q">which artist?</label>
        {#if to}
          <div class="picked mono"><b>{to.name}</b> <span class="small cat">in the catalog</span>
            <button class="link small" onclick={() => { to = null; query = ""; }}>change</button></div>
        {:else}
          <input id="link-q" class="in mono" type="search" placeholder="an artist in your catalog" bind:value={query} bind:this={search} />
          {#each found as artist}
            <button class="res" onclick={() => { to = artist; query = ""; }}>
              <span class="mono bright">{artist.name}</span><span class="small cat">in the catalog</span></button>
          {/each}
        {/if}
      </div>
    {/if}

    {#if ways === "both"}
      <div class="col field">
        <span id="link-as">keep it as</span>
        <div class="row" role="group" aria-labelledby="link-as">
          <button class="chip" class:on={as === "mine"} aria-pressed={as === "mine"} onclick={() => (as = "mine")}>
            a connection{as === "mine" ? " · only you" : ""}</button>
          <button class="chip" class:on={as === "link"} aria-pressed={as === "link"} onclick={() => (as = "link")}>
            a link{as === "link" ? " · you can propose it to the community" : ""}</button>
        </div>
      </div>
    {/if}

    <div class="row wide">
      {#if as === "link"}
        <div class="col field grow">
          <span id="link-type">how are they linked?</span>
          <div class="row" role="group" aria-labelledby="link-type">
            {#each kinds as k}
              <button class="chip" class:on={k.kind === kind} aria-pressed={k.kind === kind} onclick={() => pickKind(k.kind)}>{label(k.kind)}</button>
            {/each}
          </div>
        </div>
      {/if}
      <div class="col field">
        <span id="link-close">how close, for you?</span>
        <div class="px" role="group" aria-labelledby="link-close">
          {#each [1, 2, 3, 4, 5] as n}
            <button class="mono" class:on={n === proximity} aria-pressed={n === proximity} onclick={() => { proximity = n; touched = true; }}>{n}</button>
          {/each}
        </div>
      </div>
    </div>

    {#if as === "link"}
      <div class="col field">
        <label for="link-why">why, in one sentence</label>
        <input id="link-why" class="in mono" type="text" placeholder="what they share" bind:value={note} />
      </div>
    {/if}

    <div class="preview">
      <span class="small meta">how it will read at a fork</span>
      <div class="row between">
        <div class="col mono">
          <span class="bright"><b>{fromName}</b> <span class="accent" aria-hidden="true">→</span> <b>{to?.name ?? "…"}</b></span>
          <span class="small">{preview}</span>
        </div>
        <Gauge value={proximity} kind={as === "mine" ? "mine" : "cat"} />
      </div>
    </div>

    <div class="row">
      <button class="btn primary" disabled={!to} onclick={submit}>{target ? "save it" : "add it"}</button>
      <button class="btn" onclick={oncancel}>cancel</button>
      <span class="small meta">{as === "mine" ? "it stays in your catalog" : "it is added to your catalog; proposing it is a separate step"}</span>
    </div>
  </div>
</div>

<style>
  .scrim { position: fixed; inset: 0; z-index: 50; box-sizing: border-box; padding: var(--space-9);
    display: flex; align-items: flex-start; justify-content: center; overflow-y: auto; }
  .away { position: fixed; inset: 0; width: 100%; height: 100%; cursor: default;
    background: color-mix(in oklab, var(--surface-terminal) 75%, transparent); }
  .dialog { position: relative; margin-top: 120px; width: 100%; max-width: 680px; box-sizing: border-box; padding: var(--space-9);
    background: var(--surface-panel); border: 1px solid var(--text-dim); border-radius: 8px;
    display: flex; flex-direction: column; gap: var(--space-9); }
  .top { display: flex; align-items: flex-start; justify-content: space-between; gap: var(--space-9); }
  h2 { margin: 0; font-size: var(--text-xl); line-height: var(--leading-tight); color: var(--text-bright); }
  .col { display: flex; flex-direction: column; min-width: 0; }
  .field { gap: var(--space-5); }
  .field > label, .field > span:first-child { font-weight: 700; color: var(--text-bright); }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-3) var(--space-6); }
  .wide { align-items: flex-start; gap: var(--space-9); }
  .grow { flex: 999 1 320px; }
  .between { justify-content: space-between; flex-wrap: nowrap; }
  .meta { color: var(--text-meta); }
  .bright { color: var(--text-bright); }
  .cat { color: var(--role-catalog); }
  .accent { color: var(--role-branch); }
  .in { width: 100%; height: 44px; box-sizing: border-box; padding: 0 var(--space-6); background: var(--surface-terminal);
    color: var(--text-bright); border: 1px solid var(--text-dim); border-radius: 6px; }
  .res { width: 100%; box-sizing: border-box; min-height: 44px; padding: var(--space-2) var(--space-6); border: 1px solid var(--text-dim);
    border-radius: 6px; display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0 var(--space-6); text-align: left; }
  .res:hover, .px button:hover, .chip:hover { background: var(--surface-raised); }
  .picked { display: flex; align-items: baseline; gap: var(--space-6); }
  .chip { min-height: 36px; padding: 0 var(--space-6); border: 1px solid var(--text-dim); border-radius: 6px; color: var(--text-primary); }
  .chip.on, .chip.on:hover { border-color: var(--role-catalog); background: var(--role-catalog); color: var(--text-on-accent); font-weight: 700; }
  .px { display: flex; }
  .px button { width: 44px; height: 44px; border: 1px solid var(--text-dim); border-right-width: 0; }
  .px button:first-child { border-radius: 6px 0 0 6px; }
  .px button:last-child { border-radius: 0 6px 6px 0; border-right-width: 1px; }
  .px button.on, .px button.on:hover { background: var(--role-catalog); border-color: var(--role-catalog); color: var(--text-on-accent); font-weight: 700; }
  .preview { padding: var(--space-6); background: var(--surface-terminal); border-radius: 6px; display: flex; flex-direction: column; gap: var(--space-3); }
  .ico { width: 44px; height: 44px; border-radius: 6px; display: inline-flex; align-items: center; justify-content: center; color: var(--text-bright); flex: none; }
  .ico:hover { background: var(--surface-raised); }
  .primary { background: var(--role-branch); border-color: var(--role-branch); color: var(--text-on-accent); font-weight: 700; }
  .primary:hover { background: var(--role-branch); opacity: .7; }
  .link { color: var(--role-edit); text-decoration: underline; }
  button:disabled { opacity: .4; cursor: default; }
</style>

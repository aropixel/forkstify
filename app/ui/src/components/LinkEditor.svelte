<script lang="ts" module>
  export type Written = { to: string; name: string; strength: number; how: string | null; why: string[] };
</script>

<script lang="ts">
  // One link of mine being written (0055), in a modal as the mockup
  // "Artist card C · add an artist" draws it: towards whom, how strong —
  // the one thing always set —, then, if you like, how they are linked
  // (a type of the catalog) and why (a few words, as tokens). It stays
  // yours: never in a card, never proposed.
  import { onMount } from "svelte";
  import { ask } from "../lib/frontier";
  import { label } from "../lib/wording";
  import { t } from "../lib/i18n/index.svelte";
  import type { Kind } from "../lib/bindings/Kind";
  import Gauge from "./Gauge.svelte";
  import Icon from "./Icon.svelte";

  type Target = { slug: string; name: string };

  let { from, fromName, kinds, words = [], target = null, initial = null, title = null, onsubmit, oncancel }: {
    from: string;
    fromName: string;
    kinds: Kind[];
    /** The tokens of why already used, the most used first. */
    words?: string[];
    /** Fixed when editing or keeping a guess; searched otherwise. */
    target?: Target | null;
    initial?: { strength: number; how: string | null; why: string[] } | null;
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
  let strength = $state(initial?.strength ?? 3);
  // svelte-ignore state_referenced_locally
  let how = $state<string | null>(initial?.how && kinds.some((k) => k.kind === initial!.how) ? initial.how : null);
  // svelte-ignore state_referenced_locally
  let why = $state<string[]>([...(initial?.why ?? [])]);
  let typed = $state("");
  let search = $state<HTMLInputElement | null>(null);
  let field = $state<HTMLInputElement | null>(null);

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

  // a token compares folded, as the core does: "Late night" is "late night"
  const fold = (t: string) => t.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase().trim();
  function addWord(word: string) {
    const w = word.trim();
    if (w && !why.some((x) => fold(x) === fold(w))) why = [...why, w];
    typed = "";
  }
  /** A token back in the field, to be changed — what was being typed is
   * kept as a token first. A reason Claude proposed comes as one token. */
  function edit(i: number) {
    const w = why[i];
    why = why.filter((_, j) => j !== i);
    if (typed.trim()) addWord(typed);
    typed = w;
    field?.focus();
  }
  function typing(e: KeyboardEvent) {
    if ((e.key === "Enter" || e.key === ",") && typed.trim()) { e.preventDefault(); addWord(typed); }
    // backspace in an empty field takes the last token back to change it
    else if (e.key === "Backspace" && !typed && why.length) { e.preventDefault(); edit(why.length - 1); }
  }
  const offered = $derived(words.filter((w) => !why.some((x) => fold(x) === fold(w)) && (!typed.trim() || fold(w).includes(fold(typed)))).slice(0, 8));
  const heading = $derived(title ?? (target ? `${fromName} → ${target.name}` : t("add an artist next to {name}", { name: fromName })));
  const preview = $derived(why.length ? why.join(" · ") : how ? label(how) : t("your link, strength {n}", { n: strength }));
  const submit = () => {
    const all = typed.trim() ? [...why, typed.trim()] : why;
    if (to) onsubmit({ to: to.slug, name: to.name, strength, how, why: all });
  };
</script>

<div class="scrim">
  <button class="away" aria-label={t("close without saving")} onclick={oncancel}></button>
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="link-title">
    <div class="top">
      <div class="col">
        <h2 id="link-title">{heading}</h2>
        <span class="small meta">{t("a branch can then go from one to the other — your link, never proposed")}</span>
      </div>
      <button class="ico" aria-label={t("close")} title={t("close")} onclick={oncancel}><Icon name="close" /></button>
    </div>

    {#if !target}
      <div class="col field">
        <label for="link-q">{t("which artist?")}</label>
        {#if to}
          <div class="picked mono"><b>{to.name}</b> <span class="small cat">{t("in the catalog")}</span>
            <button class="link small" onclick={() => { to = null; query = ""; }}>{t("change")}</button></div>
        {:else}
          <input id="link-q" class="in mono" type="search" placeholder={t("an artist in your catalog")} bind:value={query} bind:this={search} />
          {#each found as artist}
            <button class="res" onclick={() => { to = artist; query = ""; }}>
              <span class="mono bright">{artist.name}</span><span class="small cat">{t("in the catalog")}</span></button>
          {/each}
        {/if}
      </div>
    {/if}

    <div class="col field">
      <span id="link-strength">{t("how strong, for you?")}</span>
      <div class="row">
        <div class="px" role="group" aria-labelledby="link-strength">
          {#each [1, 2, 3, 4, 5] as n}
            <button class="mono" class:on={n === strength} aria-pressed={n === strength} onclick={() => (strength = n)}>{n}</button>
          {/each}
        </div>
        <!-- "close" alone is the button's "fermer": an empty hole keys the strength's "proche" apart -->
        <span class="small meta">{["", t("far"), t("a little"), t("quite close"), t("close|strength"), t("inseparable")][strength]}</span>
      </div>
    </div>

    <div class="col field">
      <span id="link-type">{t("how are they linked?")} <span class="opt">{t("optional")}</span></span>
      <div class="row" role="group" aria-labelledby="link-type">
        {#each kinds as k}
          <button class="chip" class:on={k.kind === how} aria-pressed={k.kind === how} onclick={() => (how = how === k.kind ? null : k.kind)}>{label(k.kind)}</button>
        {/each}
      </div>
    </div>

    <div class="col field">
      <label for="link-why">{t("why?")} <span class="opt">{t("optional · a few words, Enter between them")}</span></label>
      <div class="tokens">
        {#each why as w, i}
          <span class="token"><button class="word" title={t("change it")} onclick={() => edit(i)}>{w}</button><button aria-label={t("remove {w}", { w })} onclick={() => (why = why.filter((_, j) => j !== i))}><Icon name="close" size={12} /></button></span>
        {/each}
        <input id="link-why" class="bare" type="text" placeholder={why.length ? "" : t("late night, the voice…")} bind:value={typed} bind:this={field} class:long={typed.length > 24} onkeydown={typing} />
      </div>
      {#if offered.length}
        <div class="row">
          <span class="small meta">{t("already used:")}</span>
          {#each offered as w}<button class="chip s" onclick={() => addWord(w)}>{w}</button>{/each}
        </div>
      {/if}
    </div>

    <div class="preview">
      <span class="small meta">{t("how it will read at a fork")}</span>
      <div class="row between">
        <div class="col mono">
          <span class="bright"><b>{fromName}</b> <span class="accent" aria-hidden="true">→</span> <b>{to?.name ?? "…"}</b></span>
          <span class="small">{preview}</span>
        </div>
        <Gauge value={strength} kind="mine" />
      </div>
    </div>

    <div class="row">
      <button class="btn primary" disabled={!to} onclick={submit}>{target ? t("save it") : t("add it")}</button>
      <button class="btn" onclick={oncancel}>{t("cancel")}</button>
      <span class="small meta">{t("it stays in your forkstify")}</span>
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
  .chip.on, .chip.on:hover { border-color: var(--role-edit); background: var(--role-edit); color: var(--text-on-accent); font-weight: 700; }
  .px { display: flex; }
  .px button { width: 44px; height: 44px; border: 1px solid var(--text-dim); border-right-width: 0; }
  .px button:first-child { border-radius: 6px 0 0 6px; }
  .px button:last-child { border-radius: 0 6px 6px 0; border-right-width: 1px; }
  .px button.on, .px button.on:hover { background: var(--role-edit); border-color: var(--role-edit); color: var(--text-on-accent); font-weight: 700; }
  .preview { padding: var(--space-6); background: var(--surface-terminal); border-radius: 6px; display: flex; flex-direction: column; gap: var(--space-3); }
  .ico { width: 44px; height: 44px; border-radius: 6px; display: inline-flex; align-items: center; justify-content: center; color: var(--text-bright); flex: none; }
  .ico:hover { background: var(--surface-raised); }
  .primary { background: var(--role-branch); border-color: var(--role-branch); color: var(--text-on-accent); font-weight: 700; }
  .primary:hover { background: var(--role-branch); opacity: .7; }
  .link { color: var(--role-edit); text-decoration: underline; }
  button:disabled { opacity: .4; cursor: default; }
  .opt { font-weight: 400; font-size: var(--text-term); color: var(--text-meta); margin-left: var(--space-3); }
  .chip.s { min-height: 28px; padding: 0 var(--space-5); font-size: var(--text-term); }
  .tokens { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-3); min-height: 44px; box-sizing: border-box;
    padding: var(--space-2) var(--space-5); background: var(--surface-terminal); border: 1px solid var(--text-dim); border-radius: 6px; }
  .tokens:focus-within { outline: var(--border-focus); outline-offset: 2px; }
  .token { display: inline-flex; align-items: center; gap: var(--space-2); padding: 2px var(--space-2) 2px var(--space-5); border-radius: 999px;
    background: color-mix(in oklab, var(--role-edit) 18%, transparent); color: var(--text-bright); }
  .token .word { padding: 0; border-radius: 0; color: inherit; text-align: left; cursor: text; }
  .token .word:hover { text-decoration: underline; }
  .token button:not(.word) { display: inline-flex; padding: 2px; border-radius: 50%; color: var(--text-meta); }
  .token button:not(.word):hover { color: var(--text-bright); }
  .bare { flex: 1 1 120px; min-width: 80px; height: 32px; border: 0; background: none; color: var(--text-bright); font: inherit; outline: none; }
  .bare.long { flex-basis: 100%; }
</style>

<script lang="ts" module>
  export type Written = { to: string; name: string; strength: number; how: string | null; why: string[] };
</script>

<script lang="ts">
  // One link of mine being written (0055), in a modal as the mockup
  // "Artist card C · add an artist" draws it: towards whom, how strong —
  // the one thing always set —, then, if you like, how they are linked
  // (a type of the catalog) and why (a few words, as tokens). It stays
  // yours: never in a card, never proposed.
  import { onMount, type Snippet } from "svelte";
  import { ask } from "../lib/frontier";
  import { label } from "../lib/wording";
  import { t } from "../lib/i18n/index.svelte";
  import type { Kind } from "../lib/bindings/Kind";
  import Gauge from "./Gauge.svelte";
  import Icon from "./Icon.svelte";

  type Target = { slug: string; name: string };

  let { from, fromName, kinds, target = null, initial = null, title = null, about, extra, onsubmit, oncancel }: {
    from: string;
    fromName: string;
    kinds: Kind[];
    /** Fixed when editing or keeping a guess; searched otherwise. */
    target?: Target | null;
    initial?: { strength: number; how: string | null; why: string[] } | null;
    title?: string | null;
    /** What the link is and why it is there, under the heading. */
    about?: Snippet;
    /** More actions beside "save it": remove, dismiss… */
    extra?: Snippet;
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
    {@render about?.()}

    {#if !target}
      <div class="col field">
        <label for="link-q">{t("which artist?")}</label>
        {#if to}
          <div class="picked"><b>{to.name}</b> <span class="small cat">{t("in the catalog")}</span>
            <button class="link small" onclick={() => { to = null; query = ""; }}>{t("change")}</button></div>
        {:else}
          <input id="link-q" class="in mono" type="search" placeholder={t("an artist in your catalog")} bind:value={query} bind:this={search} />
          {#each found as artist}
            <button class="res" onclick={() => { to = artist; query = ""; }}>
              <span class="sg-name bright">{artist.name}</span><span class="small cat">{t("in the catalog")}</span></button>
          {/each}
        {/if}
      </div>
    {/if}

    <div class="col field">
      <span id="link-strength">{t("how strong, for you?")}</span>
      <div class="row">
        <div class="px" role="group" aria-labelledby="link-strength">
          {#each [1, 2, 3, 4, 5] as n}
            <button class:on={n === strength} aria-pressed={n === strength} onclick={() => (strength = n)}>{n}</button>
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
    </div>

    <div class="preview">
      <span class="small meta">{t("how it will read at a fork")}</span>
      <div class="row between">
        <div class="col">
          <span class="bright"><b>{fromName}</b> <span class="accent" aria-hidden="true">→</span> <b>{to?.name ?? "…"}</b></span>
          <span class="small">{preview}</span>
        </div>
        <Gauge value={strength} kind="mine" />
      </div>
    </div>

    <div class="row">
      <button class="btn primary" disabled={!to} onclick={submit}>{target ? t("save it") : t("add it")}</button>
      <button class="btn" onclick={oncancel}>{t("cancel")}</button>
      {@render extra?.()}
      <span class="small meta">{t("it stays in your forkstify")}</span>
    </div>
  </div>
</div>

<style>
  .scrim { position: fixed; inset: 0; z-index: 50; box-sizing: border-box; padding: 36px;
    display: flex; align-items: flex-start; justify-content: center; overflow-y: auto; }
  .away { position: fixed; inset: 0; width: 100%; height: 100%; cursor: default; background: var(--veil-dialog); }
  .dialog { position: relative; margin-top: 120px; width: 100%; max-width: 680px; padding: 26px; border-radius: var(--radius-l);
    background: #12162A; border: 1px solid var(--line-strong); box-shadow: 0 30px 80px rgba(0, 0, 0, .6);
    display: flex; flex-direction: column; gap: 22px; }
  .top { display: flex; align-items: flex-start; justify-content: space-between; gap: var(--space-9); }
  h2 { margin: 0; font-family: var(--font-display); font-weight: 700; font-size: var(--size-title); letter-spacing: var(--track-tight); line-height: 1.15; color: var(--ink); }
  .col { display: flex; flex-direction: column; min-width: 0; }
  .field { gap: var(--space-5); }
  .field > label, .field > span:first-child { font-weight: 600; color: var(--ink); }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-3) var(--space-6); }
  .between { justify-content: space-between; flex-wrap: nowrap; }
  .meta { color: var(--ink-quiet); }
  .bright { color: var(--ink); }
  .cat { color: var(--role-catalog); }
  #link-q { font-family: var(--font-text); font-size: var(--size-text); border-radius: var(--radius-pill); }
  .accent { color: var(--role-branch); }
  .in { width: 100%; height: 44px; padding: 0 16px; background: var(--veil-1); color: var(--ink); border: 1px solid var(--line-strong); border-radius: 12px; font-family: var(--font-mono); font-size: var(--size-meta); }
  .in:focus { outline: none; border-color: var(--role-branch); box-shadow: 0 0 0 4px var(--role-branch-tint); }
  .res { width: 100%; min-height: 44px; padding: 8px 16px; border-radius: 12px; display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0 16px; text-align: left; }
  .res:hover, .px button:hover, .chip:hover { background: var(--veil-2); color: var(--ink); }
  .picked { display: flex; align-items: baseline; gap: var(--space-6); }
  .chip { height: 32px; padding: 0 14px; border: 1px solid var(--line-strong); border-radius: var(--radius-pill); font-size: var(--size-meta); color: var(--ink-quiet); }
  .chip.on, .chip.on:hover { border-color: transparent; background: var(--role-yours-tint); color: var(--role-yours); font-weight: 600; }
  .px { display: flex; gap: 6px; }
  .px button { width: 40px; height: 40px; border-radius: 50%; border: 1px solid var(--line-strong); font-family: var(--font-display); font-weight: 600; color: var(--ink-quiet); }
  .px button.on, .px button.on:hover { background: var(--role-yours); border-color: var(--role-yours); color: var(--ink-on-light); font-weight: 700; box-shadow: 0 0 0 5px var(--role-yours-tint); }
  .preview { padding: 16px 18px; background: var(--veil-1); border: 1px solid var(--line); border-left: 3px solid var(--role-yours); border-radius: var(--radius); display: flex; flex-direction: column; gap: 8px; }
  .ico { width: 36px; height: 36px; border-radius: 50%; display: inline-flex; align-items: center; justify-content: center; color: var(--ink-quiet); flex: none; }
  .ico:hover { background: var(--veil-2); color: var(--ink); }
  .primary { background: var(--grad-action); border-color: transparent; color: #0B0D18; box-shadow: 0 8px 28px rgba(167, 139, 255, .35); }
  .primary:hover { background: var(--grad-action); filter: brightness(1.1); }
  .link { color: var(--role-catalog); text-decoration: underline; text-underline-offset: 3px; }
  button:disabled { opacity: .4; cursor: default; }
  .opt { font-weight: 400; font-size: var(--size-label); color: var(--ink-quiet); margin-left: var(--space-3); }
  .tokens { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; min-height: 44px; padding: 6px 12px; background: var(--veil-1); border: 1px solid var(--line-strong); border-radius: 12px; }
  .tokens:focus-within { border-color: var(--role-branch); box-shadow: 0 0 0 4px var(--role-branch-tint); }
  .token { display: inline-flex; align-items: center; gap: 4px; height: 28px; padding: 0 6px 0 12px; border-radius: var(--radius-pill); background: var(--role-yours-tint); color: var(--role-yours); font-size: var(--size-label); font-weight: 600; }
  .token .word { padding: 0; border-radius: 0; color: inherit; text-align: left; cursor: text; }
  .token .word:hover { text-decoration: underline; }
  .token button:not(.word) { display: inline-flex; padding: 2px; border-radius: 50%; color: var(--role-yours); opacity: .7; }
  .token button:not(.word):hover { opacity: 1; }
  .bare { flex: 1 1 120px; min-width: 80px; height: 30px; border: 0; background: none; color: var(--ink); font: inherit; outline: none; }
  .bare.long { flex-basis: 100%; }
</style>

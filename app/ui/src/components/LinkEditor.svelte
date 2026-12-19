<script lang="ts" module>
  export type Written = { to: string; name: string; strength: number; how: string | null; why: string[] };
  /** Where the link being looked at comes from, said in the head's chip. */
  export type Origin = "yours" | "shared" | "suggestion" | "guessed" | "to confirm" | "patch";
</script>

<script lang="ts">
  // One link of mine being written (0055), in the dialog of the board
  // "Signal 3 · a dialog": towards whom (its cover, where the link comes
  // from in a chip), how close — the one thing always set —, then, if
  // you like, how they are linked (a kind of the catalog) and why (a few
  // words, as tokens). It stays yours: never in a card, never proposed.
  import { onMount, type Snippet } from "svelte";
  import { ask } from "../lib/frontier";
  import { label } from "../lib/wording";
  import { t } from "../lib/i18n/index.svelte";
  import type { Kind } from "../lib/bindings/Kind";
  import Dialog from "./Dialog.svelte";
  import Icon from "./Icon.svelte";

  type Target = { slug: string; name: string; cover?: string | null };


  let { from, fromName, kinds, target = null, initial = null, title = null, origin = null, about, extra, onsubmit, oncancel }: {
    from: string;
    fromName: string;
    kinds: Kind[];
    /** Fixed when editing or keeping a guess; searched otherwise. */
    target?: Target | null;
    initial?: { strength: number; how: string | null; why: string[] } | null;
    title?: string | null;
    origin?: Origin | null;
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
  const CHIPS: Record<Origin, { text: string; tone: "branch" | "yours" | "catalog" | "confirm" | "patch"; title: string }> = {
    yours: { text: t("yours"), tone: "yours", title: t("drawn or changed by you — never proposed") },
    shared: { text: t("shared link"), tone: "catalog", title: t("a link of the shared catalog: what you change here stays yours") },
    suggestion: { text: t("suggestion"), tone: "branch", title: t("proposed for this card: nothing is kept until you keep it") },
    guessed: { text: t("guessed"), tone: "branch", title: t("guessed from the cards: nothing is kept until you keep it") },
    "to confirm": { text: t("to confirm"), tone: "confirm", title: t("people who play one often play the other: not confirmed by anyone yet") },
    patch: { text: t("from a patch"), tone: "patch", title: t("laid by a patch you applied") },
  };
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

  onMount(() => search?.focus());
  /** Where the link comes from, said in a sentence under the head. */
  const FROM: Record<Origin, string> = {
    yours: t("Yours: drawn or changed by you, never proposed."),
    shared: t("From the shared catalog. What you change here stays yours and always wins."),
    suggestion: t("Proposed for this card. Nothing is kept until you keep it."),
    guessed: t("Guessed from the cards. Nothing is kept until you keep it."),
    "to confirm": t("Who listens to one often listens to the other. Nobody has confirmed it yet."),
    patch: t("Laid by a patch you applied. What you change here stays yours and always wins."),
  };
  /** What keeping it does, under the buttons. */
  const after = $derived(!origin ? t("it stays in your forkstify") : origin === "yours" ? t("it stays in your forkstify")
    : origin === "shared" || origin === "patch" ? t("Your version is not sent to the shared catalog.") : t("Kept, it becomes yours and stays in your forkstify only."));
  const keepWord = $derived(!target ? t("add it") : origin === "shared" || origin === "patch" || origin === "yours" ? t("save my version") : t("keep this link"));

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
  const heading = $derived(title ?? (target ? target.name : t("add an artist next to {name}", { name: fromName })));
  const submit = () => {
    const all = typed.trim() ? [...why, typed.trim()] : why;
    if (to) onsubmit({ to: to.slug, name: to.name, strength, how, why: all });
  };
</script>

<Dialog id="link-title" title={heading} sub={target ? t("tied to {name}", { name: fromName }) : t("a branch can then go from one to the other — your link, never proposed")}
  cover={target ? { url: target.cover ?? null, name: target.name, round: true } : null} chip={origin ? CHIPS[origin] : null} hint={after} {oncancel}>
  {#if origin || about}
    <div class="from">
      {#if origin}<span>{FROM[origin]}</span>{/if}
      {@render about?.()}
    </div>
  {/if}

  {#if !target}
    <div class="sg-fld">
      <label class="sg-label" for="link-q">{t("which artist?")}</label>
      {#if to}
        <div class="picked"><b>{to.name}</b> <span class="small cat">{t("in the catalog")}</span>
          <button class="link small" onclick={() => { to = null; query = ""; }}>{t("change")}</button></div>
      {:else}
        <div class="sg-in"><Icon name="search" size={16} /><input id="link-q" class="bare" type="search" placeholder={t("an artist in your catalog")} bind:value={query} bind:this={search} /></div>
        {#each found as artist}
          <button class="res" onclick={() => { to = artist; query = ""; }}>
            <span class="sg-name bright">{artist.name}</span><span class="small cat">{t("in the catalog")}</span></button>
        {/each}
      {/if}
    </div>
  {/if}

  <div class="sg-fld">
    <span class="sg-label" id="link-kind">{t("kind of link")} <span class="opt">{t("optional")}</span></span>
    <div class="kinds" role="radiogroup" aria-labelledby="link-kind">
      <button class="sg-chip kind" role="radio" aria-checked={how === null} class:on={how === null} onclick={() => (how = null)}>{t("just tied")}</button>
      {#each kinds as k}
        <button class="sg-chip kind" role="radio" aria-checked={k.kind === how} class:on={k.kind === how} onclick={() => (how = k.kind)}>{label(k.kind)}</button>
      {/each}
    </div>
  </div>

  <div class="sg-fld">
    <span class="sg-label" id="link-strength">{t("how close")}</span>
    <div class="close">
      <div class="sg-bar" role="radiogroup" aria-labelledby="link-strength">
        {#each [1, 2, 3, 4, 5] as n}
          <button role="radio" class:on={n <= strength} aria-checked={n === strength} aria-label={`${n} / 5`} onclick={() => (strength = n)}></button>
        {/each}
      </div>
      <!-- "close" alone is the button's "fermer": an empty hole keys the strength's "proche" apart -->
      <span class="word"><b>{strength} / 5</b> {["", t("far"), t("a little"), t("quite close"), t("close|strength"), t("inseparable")][strength]}</span>
    </div>
  </div>

  <div class="sg-fld">
    <label class="sg-label" for="link-why">{t("why")} <span class="opt">{t("optional · a few words, Enter between them")}</span></label>
    <div class="tokens">
      {#each why as w, i}
        <span class="token"><button class="word" title={t("change it")} onclick={() => edit(i)}>{w}</button><button aria-label={t("remove {w}", { w })} onclick={() => (why = why.filter((_, j) => j !== i))}><Icon name="close" size={12} /></button></span>
      {/each}
      <input id="link-why" class="bare" type="text" placeholder={why.length ? "" : t("late night, the voice…")} bind:value={typed} bind:this={field} class:long={typed.length > 24} onkeydown={typing} />
    </div>
  </div>

  {#snippet footer()}
    <button class="sg-btn sg-btn-main" disabled={!to} onclick={submit}>{keepWord}</button>
    <button class="sg-btn sg-btn-quiet" onclick={oncancel}>{t("cancel")}</button>
    <span class="sg-sp"></span>
    {@render extra?.()}
  {/snippet}
</Dialog>

<style>
  .bright { color: var(--ink); }
  .cat { color: var(--role-catalog); }
  .close { display: flex; align-items: center; gap: 12px; }
  .res { width: 100%; min-height: 44px; padding: 8px 16px; border-radius: 12px; display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 0 16px; text-align: left; }
  .res:hover { background: var(--veil-2); color: var(--ink); }
  .picked { display: flex; align-items: baseline; gap: 12px; }
  .from { display: flex; flex-direction: column; gap: 4px; padding: 2px 0 2px 16px; border-left: 2px dashed var(--ink-quiet); font-size: 13px; color: var(--ink-quiet); }
  .kinds { display: flex; flex-wrap: wrap; gap: 8px; }
  .kind { height: 32px; padding: 0 14px; font-size: 13px; }
  .kind.on, .kind.on:hover { background: var(--ink); border-color: var(--ink); color: var(--bg); font-weight: 600; }
  .close :global(.sg-bar > *) { height: 12px; border-radius: 4px; }
  .close { gap: 16px; }
  .word { flex: none; font-size: 13px; color: var(--ink-quiet); }
  .word b { font-family: var(--font-display); font-weight: 600; color: var(--ink); padding-right: 6px; }
  .link { color: var(--role-catalog); text-decoration: underline; text-underline-offset: 3px; }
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

<script lang="ts" module>
  // what was asked of the list outlives a visit to a patch and back
  const kept = { query: "", kind: "", grid: false };
</script>

<script lang="ts">
  // The patches (0067, 0068): forkstify's own, as a list by default or a
  // grid (mockups "App-Patches-Official-List" and "-Official"), a to z,
  // no ranking; the ones I applied, in the order they are laid; and any
  // other from its address, looked inside before it is applied.
  import { onMount } from "svelte";
  import { ask, send, onPatches, onNotice } from "../lib/frontier";
  import { go } from "../lib/route.svelte";
  import { patchKind } from "../lib/wording";
  import type { Patches } from "../lib/bindings/Patches";
  import type { PatchRow } from "../lib/bindings/PatchRow";
  import { t, plural } from "../lib/i18n/index.svelte";
  import { startMaking } from "../lib/making.svelte";
  import { reference, bringIn } from "../lib/reference.svelte";
  import type { InsideLink } from "../lib/bindings/InsideLink";

  let page = $state<Patches | null>(null);
  let query = $state(kept.query);
  let kind = $state(kept.kind);
  let grid = $state(kept.grid);
  let address = $state("");
  $effect(() => { kept.query = query; kept.kind = kind; kept.grid = grid; });

  const load = () => ask("Patches").then((r) => { if (typeof r === "object" && "Patches" in r) page = r.Patches; });
  onMount(() => {
    load();
    const off = onPatches(load);
    // the shared catalog's changes brought in: its patches with them
    const offUpdated = onNotice((n) => { if (typeof n === "object" && "CatalogUpdated" in n) load(); });
    return () => { off.then((u) => u()); offUpdated.then((u) => u()); };
  });

  const fold = (s: string) => s.normalize("NFD").replace(/[̀-ͯ]/g, "").toLowerCase();
  /** The kinds the official patches hold, in the format's order. */
  const kinds = $derived(["label", "scene", "era", "family-tree", "style"].filter((k) => page?.official.some((p) => p.kind === k)));
  const shown = $derived.by(() => {
    if (!page) return [];
    const q = fold(query.trim());
    return page.official
      .filter((p) => !kind || p.kind === kind)
      .filter((p) => !q || fold(p.name).includes(q) || fold(p.description).includes(q));
  });

  const open = (p: PatchRow) => go({ name: "patch", slug: p.slug, title: p.name });
  const counts = (p: PatchRow) =>
    `${plural(p.artists, "{n} artist", "{n} artists")} · ${plural(p.links, "{n} link", "{n} links")}` +
    (p.new_artists ? ` · ${plural(p.new_artists, "{n} new to you", "{n} new to you")}` : "");
  const mode = (p: PatchRow) => (p.applied?.follow ? t("followed") : t("pinned"));

  async function move(p: PatchRow, step: number) {
    await send({ MovePatch: { slug: p.slug, step } });
    load();
  }
  // --- made here (0071): what a new version would carry, write it, propose it
  let opened = $state<string | null>(null);
  let moved = $state<InsideLink[] | null>(null);
  let proposing = $state<string | null>(null);
  let word = $state("");
  async function showMoved(p: PatchRow) {
    if (opened === p.slug) { opened = null; return; }
    opened = p.slug;
    moved = null;
    const r = await ask({ PatchRemade: { slug: p.slug } });
    moved = typeof r === "object" && "PatchRemade" in r ? r.PatchRemade : [];
  }
  /** Its artists and its words, to make it again — reviewed, or from my
   * catalog to change who is in it. */
  async function remake(p: PatchRow, where: "review" | "catalog") {
    const r = await ask({ Patch: { slug: p.slug } });
    if (!(typeof r === "object" && "Patch" in r)) return;
    const i = r.Patch;
    startMaking({ slug: p.slug, slugs: i.artists.filter((a) => a.standing !== "NoCard").map((a) => a.slug), made: { name: i.name, kind: i.kind, by: i.by, description: i.description } });
    go(where === "review" ? { name: "patch-make" } : { name: "catalog" });
  }
  function makeNew() {
    startMaking();
    go({ name: "catalog" });
  }
  async function propose(p: PatchRow) {
    await send({ ProposePatch: { slug: p.slug, word: word.trim() || null } });
    proposing = null;
    word = "";
  }
  const movedWord = (l: InsideLink) => {
    if (typeof l.change === "object") return t("proximity changed");
    return t(({ Added: "link added", Removed: "now removed", Same: "its words changed", Aside: "no longer in it", YoursStays: "", } as Record<string, string>)[l.change] ?? "");
  };
  const copy = (text: string) => navigator.clipboard?.writeText(text);

  async function look() {
    const at = address.trim();
    if (!at) return;
    await send({ LookAtPatch: { address: at } });
    go({ name: "patch", address: at });
  }
</script>

<main>
  <section class="top" aria-label={t("patches")}>
    <div class="words">
      <h1 class="mono">{t("patches")}</h1>
      <span class="meta">{t("forkstify's own, and any other from its address")}</span>
    </div>
    <p class="lead">{t("Patches made and kept up by forkstify itself: labels, scenes, eras, family trees. Nothing is applied until you look inside and choose, and you can take one off whenever you want. Nothing here is sponsored, and none is recommended over another.")}</p>
  </section>

  {#if page?.applied.length}
    <section class="band" aria-label={t("applied, in order")}>
      <div class="sub"><h2>{t("applied, in order")}</h2>
        <span class="small meta">{t("each one is laid over the ones before it; your own edits win over all of them")}</span></div>
      <ol class="applied">
        {#each page.applied as p, i (p.slug)}
          <li class="arow">
            <span class="mono small meta n">{i + 1}</span>
            <div class="who">
              <button class="mono name" onclick={() => open(p)}>{p.name}</button>
              <span class="small meta">{patchKind(p.kind)} · v{p.version} · {mode(p)}{#if p.applied?.address} · {t("from its address")}{/if}</span>
            </div>
            <div class="marks">
              {#if p.newer}<span class="small new">{t("v{n} is out", { n: p.newer })}</span>{/if}
              {#if p.gone}<span class="small meta" title={t("the reference no longer carries it: kept as you have it")}>{t("frozen")}</span>{/if}
              <button class="ico" disabled={i === 0} aria-label={t("lay {name} earlier", { name: p.name })} title={t("earlier: the ones after it win")} onclick={() => move(p, -1)}>↑</button>
              <button class="ico" disabled={i === page.applied.length - 1} aria-label={t("lay {name} later", { name: p.name })} title={t("later: it wins over the ones before it")} onclick={() => move(p, 1)}>↓</button>
              <button class="btn s" onclick={() => open(p)}>{t("open")}</button>
            </div>
          </li>
        {/each}
      </ol>
    </section>
  {/if}

  <section class="band" aria-label={t("my patches")}>
    <div class="sub"><h2>{t("my patches")}</h2>
      <span class="small meta">{t("made from your catalog, in its patches/ folder — for others to apply, or to propose to the shared catalog")}</span>
      <button class="btn s push" onclick={makeNew}>{t("make a patch")}</button></div>
    {#if page?.made.length}
      <ul class="applied">
        {#each page.made as p (p.slug)}
          <li class="mrow">
            <div class="arow">
              <div class="who">
                <button class="mono name" onclick={() => open(p)}>{p.name}</button>
                <span class="small meta">{patchKind(p.kind)} · v{p.version} · {counts(p)}</span>
              </div>
              <div class="marks">
                {#if p.moved}<button class="small new" aria-expanded={opened === p.slug} onclick={() => showMoved(p)}>{plural(p.moved, "your catalog has moved: {n} link", "your catalog has moved: {n} links")} {opened === p.slug ? "▴" : "▾"}</button>
                {:else}<button class="small meta" aria-expanded={opened === p.slug} onclick={() => showMoved(p)}>{t("up to date with your catalog")}</button>{/if}
                <button class="btn s" onclick={() => remake(p, "review")}>{t("write v{n}", { n: p.version + 1 })}</button>
                <button class="btn s" onclick={() => remake(p, "catalog")}>{t("change its artists")}</button>
                <button class="btn s" aria-expanded={proposing === p.slug} onclick={() => (proposing = proposing === p.slug ? null : p.slug)}>{t("propose")}</button>
              </div>
            </div>
            {#if p.share}
              <div class="share small"><span class="meta">{t("its address, for others to add:")}</span> <span class="mono">{p.share}</span>
                <button class="small link" onclick={() => copy(p.share ?? "")}>{t("copy")}</button>
                <span class="meta">{t("— online once your catalog has synced")}</span></div>
            {/if}
            {#if proposing === p.slug}
              <form class="line" onsubmit={(e) => { e.preventDefault(); propose(p); }}>
                <input class="in wide" type="text" placeholder={t("a word for whoever reviews it (optional)")} bind:value={word} />
                <button class="btn s primary" type="submit">{t("propose to the shared catalog")}</button>
                <span class="small meta">{t("one pull request: the patch, and the cards only here it needs")}</span>
              </form>
            {/if}
            {#if opened === p.slug}
              <div class="moved">
                {#if moved === null}<span class="small meta">{t("comparing…")}</span>
                {:else if !moved.length}<span class="small meta">{t("Your catalog carries these artists as the patch says: nothing to write.")}</span>
                {:else}
                  <span class="small meta">{t("what v{n} would carry, compared with v{m}", { n: p.version + 1, m: p.version })}</span>
                  <ul>
                    {#each moved as l (l.from + "→" + l.to)}
                      <li class="small"><span class="mono">{l.from_name} → {l.to_name}</span> · {movedWord(l)}{#if typeof l.change === "object"} · {l.change.Strength.was} → {l.strength}{/if}</li>
                    {/each}
                  </ul>
                {/if}
              </div>
            {/if}
          </li>
        {/each}
      </ul>
    {:else if page}
      <p class="small meta">{t("None yet. In my catalog, tick the artists of a scene or a label you know: the links between them, as you have them, make the patch.")}</p>
    {/if}
  </section>

  <section class="list" aria-label={t("forkstify's patches")}>
    <div class="tools">
      <label for="pq" class="hidden">{t("search forkstify's patches")}</label>
      <input id="pq" class="in" type="search" placeholder={t("search forkstify's patches")} bind:value={query} />
      <div class="group" role="group" aria-label={t("only")}><span class="small meta">{t("only:")}</span>
        <button class="btn s" class:on={!kind} aria-pressed={!kind} onclick={() => (kind = "")}>{t("all")}</button>
        {#each kinds as k}
          <button class="btn s" class:on={kind === k} aria-pressed={kind === k} onclick={() => (kind = kind === k ? "" : k)}>{patchKind(k)}</button>
        {/each}
      </div>
      <div class="group right" role="group" aria-label={t("show as")}>
        <button class="btn s" class:on={!grid} aria-pressed={!grid} onclick={() => (grid = false)}>{t("list")}</button>
        <button class="btn s" class:on={grid} aria-pressed={grid} onclick={() => (grid = true)}>{t("grid")}</button>
      </div>
    </div>
    {#if page}
      <span class="small meta">{t("{n} of {m} patches", { n: shown.length, m: page.official.length })} · {t("a to z, no ranking")}</span>
    {/if}

    {#if !page}
      <p class="meta">{t("reading the patches…")}</p>
    {:else if !page.official.length}
      <div class="empty">
        <p class="meta">{t("Your catalog holds no patch yet: they come with the shared catalog's changes.")}
          {#if reference.behind}{plural(reference.behind, "It has {n} change waiting.", "It has {n} changes waiting.")}{/if}</p>
        <button class="btn s" disabled={reference.updating} onclick={bringIn}>{reference.updating ? t("bringing them in…") : t("bring in the shared catalog's changes")}</button>
      </div>
    {:else if !shown.length}
      <p class="meta">{t("No patch of this kind yet.")}</p>
    {:else}
      <div class:grid class:rows={!grid}>
        {#each shown as p (p.slug)}
          <article class="patch" class:on={p.applied}>
            <div class="head">
              <button class="mono name" onclick={() => open(p)}>{p.name}</button>
              <span class="small kind">{patchKind(p.kind)}</span>
            </div>
            <p class="desc">{p.description}</p>
            <span class="small meta">{counts(p)} · v{p.version}</span>
            <div class="foot">
              {#if p.applied}<span class="small done">✓ {t("applied")} · {mode(p)}</span>{/if}
              {#if p.newer}<span class="small new">{t("v{n} is out", { n: p.newer })}</span>{/if}
              <button class="btn s" onclick={() => open(p)}>{p.applied ? t("open") : t("look inside")}</button>
            </div>
          </article>
        {/each}
      </div>
    {/if}

    <form class="address" onsubmit={(e) => { e.preventDefault(); look(); }}>
      <div class="sub"><h2>{t("add a patch from its address")}</h2>
        <span class="small meta">{t("for a patch that is not in this list: a friend's, a label's. Nothing enters your branches until you apply it.")}</span></div>
      <div class="line">
        <label for="pa" class="hidden">{t("the patch's address")}</label>
        <input id="pa" class="in wide" type="url" placeholder="https://…/patch.toml" bind:value={address} />
        <button class="btn" type="submit" disabled={!address.trim()}>{t("see what it would change")}</button>
      </div>
    </form>
  </section>
</main>

<style>
  main { flex-grow: 1; display: flex; flex-direction: column; }
  .top { display: flex; flex-direction: column; gap: var(--space-6); padding: var(--space-9); }
  .words { display: flex; flex-direction: column; gap: var(--space-3); }
  h1 { margin: 0; font-size: var(--text-2xl); line-height: var(--leading-tight); color: var(--text-bright); }
  h2 { margin: 0; font-size: var(--text-lg); color: var(--text-bright); }
  .lead { margin: 0; max-width: 72ch; line-height: 1.5; }
  .sub { display: flex; flex-wrap: wrap; align-items: baseline; gap: var(--space-3) var(--space-6); }
  .band { padding: var(--space-8) var(--space-9); border-top: var(--border-panel); display: flex; flex-direction: column; gap: var(--space-6); }
  .applied { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; }
  .arow { display: flex; align-items: center; gap: var(--space-8); padding: var(--space-3) 0; border-bottom: 1px solid var(--rule-color); }
  .n { width: 2ch; text-align: right; }
  .who { display: flex; flex-direction: column; flex-grow: 1; min-width: 0; }
  .name { font-weight: 700; color: var(--text-bright); text-align: left; }
  .name:hover { opacity: .5; }
  .marks { display: flex; align-items: center; gap: var(--space-3); }
  .ico { width: 36px; height: 36px; border-radius: 6px; font-size: var(--text-lg); }
  .ico:hover:not(:disabled) { background: var(--surface-raised); }
  .ico:disabled { opacity: .3; cursor: default; }
  .list { flex-grow: 1; padding: var(--space-9); border-top: var(--border-panel); background: var(--surface-panel);
    display: flex; flex-direction: column; gap: var(--space-8); }
  .tools { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-6) var(--space-9); }
  .group { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-3); }
  .right { margin-left: auto; }
  .hidden { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  .in { width: 260px; height: 32px; padding: 0 var(--space-5); background: var(--surface-terminal); color: var(--text-bright);
    border: 1px solid var(--text-dim); border-radius: 6px; font: inherit; }
  .in.wide { flex: 1 1 360px; max-width: 640px; }
  .btn.s { min-height: 32px; padding: 0 var(--space-5); font-size: var(--text-term); }
  .btn.on { border-color: var(--role-catalog); background: var(--surface-raised); font-weight: 700; }
  .btn:disabled { opacity: .4; cursor: default; }
  .rows { display: flex; flex-direction: column; }
  .rows .patch { display: grid; grid-template-columns: minmax(0, 1fr) auto; column-gap: var(--space-9); padding: var(--space-6) 0;
    border-bottom: 1px solid var(--rule-color); }
  .rows .patch > :not(.foot) { grid-column: 1; }
  .rows .foot { grid-column: 2; grid-row: 1 / span 3; align-self: center; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(280px, 1fr)); gap: var(--space-8); }
  .grid .patch { display: flex; flex-direction: column; gap: var(--space-3); padding: var(--space-8);
    border: 1px solid var(--text-dim); border-radius: 8px; background: var(--surface-terminal); }
  .grid .foot { margin-top: auto; padding-top: var(--space-5); }
  .patch.on { box-shadow: inset 3px 0 0 var(--role-playing); }
  .rows .patch.on { padding-left: var(--space-6); }
  .head { display: flex; flex-wrap: wrap; align-items: baseline; gap: var(--space-3) var(--space-6); }
  .kind { color: var(--role-catalog); }
  .desc { margin: 0; line-height: 1.5; color: var(--text-primary); }
  .foot { display: flex; flex-wrap: wrap; align-items: center; justify-content: flex-end; gap: var(--space-6); }
  .done { color: var(--role-playing); font-weight: 700; }
  .new { color: var(--role-edit); font-weight: 700; }
  .empty { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-5); }
  .empty p { margin: 0; }
  .mrow { display: flex; flex-direction: column; gap: var(--space-3); padding: var(--space-3) 0; border-bottom: 1px solid var(--rule-color); }
  .mrow .arow { border-bottom: 0; padding: 0; }
  .marks { flex-wrap: wrap; justify-content: flex-end; }
  .push { margin-left: auto; }
  .share { display: flex; flex-wrap: wrap; gap: var(--space-3); align-items: baseline; }
  .share .mono { overflow-wrap: anywhere; }
  .link { color: var(--role-catalog); text-decoration: underline; }
  .moved { padding: var(--space-3) var(--space-6); background: var(--surface-panel); border-radius: 6px; }
  .moved ul { list-style: none; margin: var(--space-3) 0 0; padding: 0; display: flex; flex-direction: column; gap: var(--space-2); }
  .primary { background: var(--role-edit); border-color: var(--role-edit); color: var(--text-on-accent); font-weight: 700; }
  .address { display: flex; flex-direction: column; gap: var(--space-5); padding-top: var(--space-8); border-top: 1px solid var(--rule-color); }
  .line { display: flex; flex-wrap: wrap; gap: var(--space-6); align-items: center; }
</style>

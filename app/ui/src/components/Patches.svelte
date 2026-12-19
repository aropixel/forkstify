<script lang="ts" module>
  // what was asked of the list outlives a visit to a patch and back
  const kept = { query: "", kind: "", grid: false };
</script>

<script lang="ts">
  // The patches (0067, 0068): forkstify's own, as a list by default or a
  // grid (mockups "App-Patches-Official-List" and "-Official"), a to z,
  // no ranking; the ones I applied, in the order they are laid; and any
  // other from its address, looked inside before it is applied.
  import Skeleton from "./Skeleton.svelte";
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
  import Cover from "./Cover.svelte";
  import Icon from "./Icon.svelte";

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
  /** "Listen to it" (0073): a journey framed by the patch. */
  async function listen(slug: string) {
    if ((await send({ ListenToPatch: { slug, address: null } })) !== "Refused") go({ name: "listening" });
  }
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
      <h1 class="sg-h1">{t("patches")}</h1>
      <span class="sub">{t("forkstify's own, and any other from its address")}</span>
      <p class="lead">{t("Patches made and kept up by forkstify itself: labels, scenes, eras, family trees. Nothing is applied until you look inside and choose, and you can take one off whenever you want. Nothing here is sponsored, and none is recommended over another.")}</p>
    </div>
    <div class="side">
      <form class="panel address" onsubmit={(e) => { e.preventDefault(); look(); }}>
        <h3>{t("add a patch from its address")}</h3>
        <span class="small meta">{t("for a patch that is not in this list: a friend's, a label's. Nothing enters your branches until you apply it.")}</span>
        <div class="line">
          <label for="pa" class="hidden">{t("the patch's address")}</label>
          <input id="pa" class="sg-field wide" type="url" placeholder="https://…/patch.toml" bind:value={address} />
          <button class="sg-btn" type="submit" disabled={!address.trim()}>{t("see what it would change")}</button>
        </div>
      </form>

      <section class="panel mine" aria-label={t("my patches")}>
        <div class="sub-h"><div class="col"><h3>{t("my patches")}</h3>
          <span class="small meta">{t("made from your catalog, in its patches/ folder — for others to apply, or to propose to the shared catalog")}</span></div>
          <button class="sg-btn sg-btn-s" onclick={makeNew}><Icon name="plus" size={14} /> {t("make a patch")}</button></div>
        {#if page?.made.length}
          <ul class="made">
            {#each page.made as p (p.slug)}
              <li class="mrow">
                <div class="who">
                  <button class="sg-name name" onclick={() => open(p)}>{p.name}</button>
                  <span class="small meta">{patchKind(p.kind)} · v{p.version} · {counts(p)}</span>
                </div>
                <div class="marks">
                  {#if p.moved}<button class="sg-chip sg-chip-yours" aria-expanded={opened === p.slug} onclick={() => showMoved(p)}>{plural(p.moved, "your catalog has moved: {n} link", "your catalog has moved: {n} links")} <Icon name={opened === p.slug ? "up" : "down"} size={12} /></button>
                  {:else}<button class="sg-chip" aria-expanded={opened === p.slug} onclick={() => showMoved(p)}>{t("up to date with your catalog")}</button>{/if}
                  <button class="sg-btn sg-btn-s" onclick={() => remake(p, "review")}>{t("write v{n}", { n: p.version + 1 })}</button>
                  <button class="sg-btn sg-btn-s" onclick={() => remake(p, "catalog")}>{t("change its artists")}</button>
                  <button class="sg-btn sg-btn-s" class:on={proposing === p.slug} aria-expanded={proposing === p.slug} onclick={() => (proposing = proposing === p.slug ? null : p.slug)}>{t("propose")}</button>
                </div>
                {#if p.share}
                  <div class="share small"><span class="meta">{t("its address, for others to add:")}</span> <span class="mono">{p.share}</span>
                    <button class="small link" onclick={() => copy(p.share ?? "")}>{t("copy")}</button>
                    <span class="meta">{t("— online once your catalog has synced")}</span></div>
                {/if}
                {#if proposing === p.slug}
                  <form class="line" onsubmit={(e) => { e.preventDefault(); propose(p); }}>
                    <input class="sg-field wide" type="text" placeholder={t("a word for whoever reviews it (optional)")} bind:value={word} />
                    <button class="sg-btn sg-btn-s sg-btn-main" type="submit">{t("propose to the shared catalog")}</button>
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
                          <li class="small"><b>{l.from_name} → {l.to_name}</b> · {movedWord(l)}{#if typeof l.change === "object"} · {l.change.Strength.was} → {l.strength}{/if}</li>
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
    </div>
  </section>

  {#if page?.applied.length}
    <section class="panel band" aria-label={t("applied, in order")}>
      <div class="sub-h"><div class="col"><h2 class="sg-title">{t("applied, in order")}</h2>
        <span class="small meta">{t("each one is laid over the ones before it; your own edits win over all of them")}</span></div></div>
      <ol class="applied">
        {#each page.applied as p, i (p.slug)}
          <li class="arow sg-lr">
            <span class="n">{i + 1}</span>
            <div class="who">
              <button class="sg-name name" onclick={() => open(p)}>{p.name}</button>
              <span class="small meta">{patchKind(p.kind)} · v{p.version} · {mode(p)}{#if p.applied?.address} · {t("from its address")}{/if}</span>
            </div>
            <div class="marks">
              {#if p.newer}<span class="sg-chip sg-chip-yours">{t("v{n} is out", { n: p.newer })}</span>{/if}
              {#if p.gone}<span class="sg-chip" title={t("the reference no longer carries it: kept as you have it")}>{t("frozen")}</span>{/if}
              <button class="sg-ico sg-ico-s" disabled={i === 0} aria-label={t("lay {name} earlier", { name: p.name })} title={t("earlier: the ones after it win")} onclick={() => move(p, -1)}><Icon name="up" size={16} /></button>
              <button class="sg-ico sg-ico-s" disabled={i === page.applied.length - 1} aria-label={t("lay {name} later", { name: p.name })} title={t("later: it wins over the ones before it")} onclick={() => move(p, 1)}><Icon name="down" size={16} /></button>
              <button class="sg-btn sg-btn-s" onclick={() => open(p)}>{t("open")}</button>
              <button class="sg-play sg-play-s" aria-label={t("listen to {name}", { name: p.name })} title={t("listen to it")} onclick={() => listen(p.slug)}><Icon name="play" size={14} /></button>
            </div>
          </li>
        {/each}
      </ol>
    </section>
  {/if}

  <section class="list" aria-label={t("forkstify's patches")}>
    <div class="tools">
      <div class="sg-field sg-field-pill find">
        <Icon name="search" size={18} stroke={1.8} />
        <label for="pq" class="hidden">{t("search forkstify's patches")}</label>
        <input id="pq" type="search" placeholder={t("search forkstify's patches")} bind:value={query} />
      </div>
      <div class="group" role="group" aria-label={t("only")}><span class="small meta">{t("only:")}</span>
        <button class="sg-chip" class:on={!kind} aria-pressed={!kind} onclick={() => (kind = "")}>{t("all")}</button>
        {#each kinds as k}
          <button class="sg-chip" class:on={kind === k} aria-pressed={kind === k} onclick={() => (kind = kind === k ? "" : k)}>{patchKind(k)}</button>
        {/each}
      </div>
      <div class="sg-seg right" role="group" aria-label={t("show as")}>
        <button class:on={!grid} aria-pressed={!grid} onclick={() => (grid = false)}>{t("list")}</button>
        <button class:on={grid} aria-pressed={grid} onclick={() => (grid = true)}>{t("grid")}</button>
      </div>
    </div>
    {#if page}
      <span class="small meta">{t("{n} of {m} patches", { n: shown.length, m: page.official.length })} · {t("a to z, no ranking")}</span>
    {/if}

    {#if !page}
      <div class="sg-list"><Skeleton rows={5} label={t("reading the patches…")} /></div>
    {:else if !page.official.length}
      <div class="panel empty">
        <p class="meta">{t("Your catalog holds no patch yet: they come with the shared catalog's changes.")}
          {#if reference.behind}{plural(reference.behind, "It has {n} change waiting.", "It has {n} changes waiting.")}{/if}</p>
        <button class="sg-btn sg-btn-s" aria-busy={reference.updating} disabled={reference.updating} onclick={bringIn}>{reference.updating ? t("bringing them in…") : t("bring in the shared catalog's changes")}</button>
      </div>
    {:else if !shown.length}
      <p class="meta">{t("No patch of this kind yet.")}</p>
    {:else}
      <div class:grid class:rows={!grid} class:sg-list={!grid}>
        {#each shown as p (p.slug)}
          <article class="patch" class:sg-lr={!grid} class:on={p.applied}>
            <button class="pic" tabindex="-1" aria-hidden="true" onclick={() => open(p)}><Cover url={null} name={p.name} size={grid ? 64 : 72} /></button>
            <div class="body">
              <div class="head">
                <button class="name big" onclick={() => open(p)}>{p.name}</button>
                <span class="sg-chip sg-chip-catalog kind">{patchKind(p.kind)}</span>
              </div>
              <p class="desc">{p.description}</p>
              <span class="small meta">{counts(p)} · v{p.version}</span>
            </div>
            <div class="foot">
              {#if p.applied}<span class="sg-chip sg-chip-playing"><Icon name="check" size={12} /> {t("applied")} · {mode(p)}</span>{/if}
              {#if p.newer}<span class="sg-chip sg-chip-yours">{t("v{n} is out", { n: p.newer })}</span>{/if}
              <button class="sg-btn sg-btn-s" onclick={() => open(p)}>{p.applied ? t("open") : t("look inside")}</button>
              <button class="sg-play sg-play-s" aria-label={t("listen to {name}", { name: p.name })} title={t("listen to it")} onclick={() => listen(p.slug)}><Icon name="play" size={14} /></button>
            </div>
          </article>
        {/each}
      </div>
    {/if}
  </section>
</main>

<style>
  main { flex-grow: 1; display: flex; flex-direction: column; gap: 24px; padding: 0 48px 48px; }
  .top { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 20px; align-items: start; padding-top: 8px; }
  .words { display: flex; flex-direction: column; gap: 6px; min-width: 0; }
  .sub { color: var(--ink-quiet); }
  .lead { margin: 0; padding-top: 10px; max-width: 68ch; line-height: 1.5; color: var(--ink); }
  .side { display: flex; flex-direction: column; gap: 14px; min-width: 0; }
  .panel { padding: 20px; border-radius: var(--radius-l); background: var(--veil-1); border: 1px solid var(--line); min-width: 0; }
  .address { display: flex; flex-direction: column; gap: 8px; }
  h2 { margin: 0; }
  h3 { margin: 0; font-family: var(--font-display); font-weight: 600; font-size: var(--size-text); color: var(--ink); }
  .meta { color: var(--ink-quiet); }
  .hidden { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  .line { display: flex; flex-wrap: wrap; gap: 10px; align-items: center; padding-top: 6px; }
  .wide { flex: 1 1 240px; height: 42px; }
  .sub-h { display: flex; align-items: flex-start; gap: 14px; }
  .col { display: flex; flex-direction: column; gap: 2px; flex: 1 1 0; min-width: 0; }
  .made, .applied { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; }
  .made { padding-top: 10px; }
  .mrow { display: flex; flex-direction: column; gap: 8px; padding: 12px 0; }
  .mrow + .mrow { border-top: 1px solid var(--line); }
  .who { display: flex; flex-direction: column; min-width: 0; }
  .name { color: var(--ink); text-align: left; }
  .name:hover { color: var(--role-catalog); }
  .marks { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .sg-btn.on { border-color: var(--role-branch); color: var(--role-branch); }
  .share { display: flex; flex-wrap: wrap; gap: 6px; align-items: baseline; }
  .share .mono { overflow-wrap: anywhere; color: var(--ink); }
  .link { color: var(--role-catalog); text-decoration: underline; text-underline-offset: 3px; }
  .moved { padding: 12px 16px; border-radius: 12px; background: var(--veil-2); }
  .moved ul { list-style: none; margin: 8px 0 0; padding: 0; display: flex; flex-direction: column; gap: 4px; }
  .moved b { font-weight: 600; color: var(--ink); }
  /* applied, in order: the order is the point, so the number leads */
  .band { padding: 24px 28px; display: flex; flex-direction: column; gap: 12px; }
  .arow { grid-template-columns: 30px minmax(0, 1fr) auto; }
  .n { display: inline-flex; align-items: center; justify-content: center; width: 28px; height: 28px; border-radius: 50%;
    border: 2px solid var(--role-branch); font-family: var(--font-display); font-weight: 700; font-size: var(--size-label); color: var(--role-branch); }
  .sg-ico:disabled { opacity: .3; cursor: default; }
  /* forkstify's patches */
  .list { display: flex; flex-direction: column; gap: 12px; }
  .tools { display: flex; flex-wrap: wrap; align-items: center; gap: 10px 16px; }
  .find { width: 300px; height: 40px; color: var(--ink-quiet); }
  .find input { color: var(--ink); }
  .group { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .right { margin-left: auto; }
  .rows { padding: 12px 18px; }
  .rows .patch { grid-template-columns: 72px minmax(0, 1fr) auto; gap: 0 22px; padding: 14px 12px; }
  .pic { display: flex; align-self: start; }
  .pic:hover { opacity: .8; }
  .body { display: flex; flex-direction: column; gap: 4px; min-width: 0; }
  .head { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 10px; }
  .big { font-family: var(--font-display); font-weight: 700; font-size: 20px; letter-spacing: -.02em; }
  .kind { height: 24px; padding: 0 10px; font-size: 11px; }
  .desc { margin: 0; line-height: 1.5; color: var(--ink); }
  .foot { display: flex; flex-wrap: wrap; align-items: center; justify-content: flex-end; gap: 8px; }
  .rows .patch.on { box-shadow: inset 3px 0 0 var(--role-playing); }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(300px, 1fr)); gap: 18px; }
  .grid .patch { display: flex; flex-direction: column; gap: 12px; padding: 20px; border-radius: var(--radius);
    background: var(--veil-1); border: 1px solid var(--line); transition: transform var(--dur) ease, box-shadow var(--dur) ease, background var(--dur) ease; }
  .grid .patch:hover { background: var(--veil-2); border-color: var(--line-strong); transform: translateY(-2px); box-shadow: 0 16px 40px rgba(0, 0, 0, .45); }
  .grid .patch.on { border-color: rgba(61, 242, 176, .4); }
  .grid .foot { margin-top: auto; justify-content: flex-start; }
  .empty { display: flex; flex-wrap: wrap; align-items: center; gap: 14px; }
  .empty p { margin: 0; }
  @media (max-width: 1100px) {
    main { padding: 0 24px 24px; }
    .top { grid-template-columns: minmax(0, 1fr); }
  }
</style>

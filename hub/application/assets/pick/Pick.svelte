<script lang="ts">
  import { untrack } from "svelte";
  // Pick from a catalog, make a patch (0075; the mockup "Website · pick
  // from a catalog, make a patch"): on the left the artists, a to z; in
  // the middle the links of the one looked at; on the right the patch so
  // far. A ticked link brings its other artist; the links between two
  // ticked artists are ticked for you, until you untick one.
  type Artist = { slug: string; name: string; tags: string[]; mine: boolean };
  type Link = { a: string; b: string; strength: number; how: string; why: string[]; by?: boolean };
  type Data = { artists: Artist[]; links: Link[]; name: string; words: boolean };
  let { data, words }: { data: Data; words: Record<string, any> } = $props();

  const key = (l: Link) => `${l.a} ${l.b}`;
  const bySlug = $derived(new Map(data.artists.map((a) => [a.slug, a])));
  const linksOf = $derived.by(() => {
    const m = new Map<string, Link[]>();
    for (const l of data.links) for (const s of [l.a, l.b]) (m.get(s) ?? m.set(s, []).get(s)!).push(l);
    for (const ls of m.values()) ls.sort((x, y) => Number(!!y.by) - Number(!!x.by) || y.strength - x.strength);
    return m;
  });

  let ticked: Set<string> = $state(new Set());
  let on: Set<string> = $state(new Set());
  let leftOut: Set<string> = $state(new Set());
  let look: string | null = $state(null);
  let query = $state("");
  let filter: "all" | "by" | "notMine" | "ticked" = $state("all");
  let name = $state(untrack(() => words.defaultName ?? ""));
  let kind = $state("scene");
  let description = $state("");

  const fold = (t: string) => t.normalize("NFD").replace(/\p{M}/gu, "").replace(/ø/g, "o").toLowerCase();
  const LETTERS = ["#", ..."ABCDEFGHIJKLMNOPQRSTUVWXYZ"];
  const letterOf = (n: string) => { const c = fold(n).charAt(0).toUpperCase(); return c >= "A" && c <= "Z" ? c : "#"; };
  const other = (l: Link, s: string) => (l.a === s ? l.b : l.a);

  function tick(s: string) {
    const t = new Set(ticked); t.add(s); ticked = t;
    const o = new Set(on);
    for (const l of linksOf.get(s) ?? []) if (t.has(other(l, s)) && !leftOut.has(key(l))) o.add(key(l));
    on = o;
  }
  function untick(s: string) {
    const t = new Set(ticked); t.delete(s); ticked = t;
    const o = new Set(on), out = new Set(leftOut);
    for (const l of linksOf.get(s) ?? []) { o.delete(key(l)); out.delete(key(l)); }
    on = o; leftOut = out;
  }
  function toggleArtist(s: string) { if (ticked.has(s)) untick(s); else tick(s); }
  function toggleLink(l: Link) {
    if (on.has(key(l))) {
      const o = new Set(on); o.delete(key(l)); on = o;
      const out = new Set(leftOut); out.add(key(l)); leftOut = out;
      return;
    }
    const out = new Set(leftOut); out.delete(key(l)); leftOut = out;
    for (const s of [l.a, l.b]) if (!ticked.has(s)) tick(s);
    const o = new Set(on); o.add(key(l)); on = o;
  }
  function takeAll(s: string) {
    for (const l of linksOf.get(s) ?? []) if (!on.has(key(l))) toggleLink(l);
  }
  function empty() { ticked = new Set(); on = new Set(); leftOut = new Set(); }

  const shown = $derived.by(() => {
    const q = fold(query.trim());
    return data.artists.filter((a) =>
      (!q || fold(a.name).includes(q) || a.tags.some((t) => fold(t).includes(q))) &&
      (filter === "all" || (filter === "ticked" && ticked.has(a.slug)) || (filter === "notMine" && !a.mine)
        || (filter === "by" && (linksOf.get(a.slug) ?? []).some((l) => l.by))));
  });
  const groups = $derived.by(() => {
    const g = new Map<string, Artist[]>();
    for (const a of shown) { const l = letterOf(a.name); (g.get(l) ?? g.set(l, []).get(l)!).push(a); }
    return LETTERS.filter((l) => g.has(l)).map((l) => ({ letter: l, artists: g.get(l)! }));
  });
  const chosen = $derived(data.artists.filter((a) => ticked.has(a.slug)));
  const chosenLinks = $derived(data.links.filter((l) => on.has(key(l))));
  const lookAt = $derived(look ? bySlug.get(look) : undefined);
  const count = (s: string) => (linksOf.get(s) ?? []).length;
  const countBy = (s: string) => (linksOf.get(s) ?? []).filter((l) => l.by).length;
  const fill = (w: string, n: number) => w.replace("%n%", String(n));

  let list: HTMLElement | undefined = $state();
  function jump(letter: string) {
    list?.querySelector<HTMLElement>(`[data-letter="${letter}"]`)?.scrollIntoView({ block: "start" });
  }
</script>

<div class="pk">
  {#each chosen as a (a.slug)}<input type="hidden" name="artists[]" value={a.slug} />{/each}
  {#each chosenLinks as l (key(l))}<input type="hidden" name="links[]" value={key(l)} />{/each}

  <section class="pk-col card">
    <h2>{words.artistsTitle} <span class="dim small">{data.artists.length} · {words.atoz}</span></h2>
    <input class="pk-find" type="search" bind:value={query} placeholder={words.find} aria-label={words.find} />
    <span class="pk-filter" role="group">
      <button type="button" class:on={filter === "all"} aria-pressed={filter === "all"} onclick={() => (filter = "all")}>{words.all}</button>
      {#if data.words}<button type="button" class:on={filter === "by"} aria-pressed={filter === "by"} onclick={() => (filter = "by")}>{words.by}</button>{/if}
      <button type="button" class:on={filter === "notMine"} aria-pressed={filter === "notMine"} onclick={() => (filter = "notMine")}>{words.notMine}</button>
      <button type="button" class:on={filter === "ticked"} aria-pressed={filter === "ticked"} onclick={() => (filter = "ticked")}>{words.ticked} · {ticked.size}</button>
    </span>
    <div class="pk-listwrap">
      <div class="pk-list" bind:this={list}>
        {#each groups as g (g.letter)}
          <p class="pk-letter" data-letter={g.letter}>{g.letter}</p>
          {#each g.artists as a (a.slug)}
            <div class="pk-row" class:looked={look === a.slug}>
              <input type="checkbox" class="sg-box" checked={ticked.has(a.slug)} onchange={() => toggleArtist(a.slug)} aria-label={(ticked.has(a.slug) ? words.untick : words.tick) + " " + a.name} />
              <button type="button" class="pk-name" onclick={() => (look = a.slug)}>
                <strong>{a.name}</strong><span class="dim small">{a.tags.join(" · ")}</span>
                <span class="dim small">{fill(words.linksN, count(a.slug))}{#if data.words && countBy(a.slug)} · {fill(words.byN, countBy(a.slug))}{/if}</span>
              </button>
            </div>
          {/each}
        {:else}
          <p class="dim small">{words.none}</p>
        {/each}
      </div>
      <nav class="pk-rail" aria-label={words.atoz}>
        {#each LETTERS as l}<button type="button" disabled={!groups.some((g) => g.letter === l)} onclick={() => jump(l)}>{l}</button>{/each}
      </nav>
    </div>
  </section>

  <section class="pk-col card">
    {#if lookAt}
      <h2>{lookAt.name}</h2>
      <p class="dim small">{lookAt.tags.join(" · ")}</p>
      <button type="button" class="sg-btn sg-btn-s" onclick={() => toggleArtist(lookAt.slug)}>{ticked.has(lookAt.slug) ? words.untick : words.tick}</button>
      <div class="pk-head">
        <span class="kick">{fill(words.itsLinks, count(lookAt.slug))}</span>
        <span class="dim small">{words.closest}</span>
        {#if count(lookAt.slug)}<button type="button" class="sg-btn sg-btn-quiet sg-btn-s" onclick={() => takeAll(lookAt.slug)}>{fill(words.takeAll, count(lookAt.slug))}</button>{/if}
      </div>
      <ul class="pk-links">
        {#each linksOf.get(lookAt.slug) ?? [] as l (key(l))}
          {@const o = other(l, lookAt.slug)}
          <li>
            <label>
              <input type="checkbox" class="sg-box" checked={on.has(key(l))} onchange={() => toggleLink(l)} />
              <span class="strength s{l.strength}" aria-hidden="true"></span>
              <span><strong>{bySlug.get(o)?.name}</strong>
                <span class="dim small">{[l.how === "mine" || l.how === "patch" ? "" : l.how, l.why.join(" · "), on.has(key(l)) ? words.inPatch : ticked.has(o) ? "" : words.addsArtist].filter(Boolean).join(" · ")}</span></span>
              <span class="sg-chip" class:sg-chip-yours={l.by}>{l.by ? words.by : words.shared}</span>
            </label>
          </li>
        {/each}
      </ul>
      <p class="dim small">{words.rule}</p>
    {:else}
      <p class="dim">{words.look}</p>
    {/if}
  </section>

  <section class="pk-col card">
    <h2>{words.yourPatch}</h2>
    <label for="pk-name">{words.name}</label>
    <input id="pk-name" type="text" name="name" bind:value={name} maxlength="100" required />
    <label for="pk-kind">{words.kind}</label>
    <select id="pk-kind" name="kind" bind:value={kind}>
      {#each Object.entries(words.kinds) as [k, label]}<option value={k}>{label}</option>{/each}
    </select>
    <label for="pk-desc">{words.description}</label>
    <textarea id="pk-desc" name="description" bind:value={description} rows="2" maxlength="300"></textarea>
    <p class="counts pk-counts">
      <span><strong>{chosen.length}</strong> {words.artists}</span>
      <span><strong>{chosenLinks.length}</strong> {words.links}</span>
      {#if data.words}<span><strong>{chosenLinks.filter((l) => l.by).length}</strong> {words.by}</span>{/if}
    </p>
    {#if chosen.length}
      <ul class="pk-chosen">
        {#each chosen as a (a.slug)}
          <li><button type="button" class="pk-name" onclick={() => (look = a.slug)}><strong>{a.name}</strong>
            <span class="dim small">{fill(words.linksN, chosenLinks.filter((l) => l.a === a.slug || l.b === a.slug).length)}</span></button>
            <button type="button" class="pk-x" aria-label={words.untick + " " + a.name} onclick={() => untick(a.slug)}>×</button></li>
        {/each}
      </ul>
    {:else}
      <p class="dim small">{words.nothing}</p>
    {/if}
    <div class="actions tight">
      <button type="submit" disabled={!chosen.length || !name.trim()}>{words.create}</button>
      <button type="button" class="sg-btn sg-btn-quiet" disabled={!chosen.length} onclick={empty}>{words.empty}</button>
    </div>
    <p class="dim small">{words.changes}</p>
    <p class="dim small">{words.copy}</p>
  </section>
</div>

<style>
  .pk { display: grid; grid-template-columns: minmax(0, 1.1fr) minmax(0, 1.1fr) minmax(0, 1fr); gap: 20px; align-items: start; margin-top: 24px; }
  .pk-col { padding: 20px 22px; min-width: 0; }
  .pk-col h2 { margin: 0 0 10px; font-size: var(--size-name); }
  .pk-find { width: 100%; height: 40px; padding: 0 14px; border-radius: var(--radius-pill); border: 1px solid var(--line-strong); background: var(--veil-1); color: var(--ink); font: inherit; }
  .pk-filter { display: flex; flex-wrap: wrap; gap: 6px; margin: 10px 0; }
  .pk-filter button { height: 28px; padding: 0 12px; border-radius: var(--radius-pill); border: 1px solid var(--line-strong); background: none;
    color: var(--ink-quiet); font: inherit; font-size: var(--size-label); font-weight: 600; cursor: pointer; }
  .pk-filter button.on { background: var(--ink); border-color: var(--ink); color: var(--bg); }
  .pk-listwrap { position: relative; display: grid; grid-template-columns: minmax(0, 1fr) 18px; gap: 6px; }
  .pk-list { max-height: 60vh; overflow-y: auto; padding-right: 4px; scrollbar-color: var(--veil-3) transparent; scrollbar-width: thin; }
  .pk-letter { margin: 12px 0 4px; font-size: var(--size-label); font-weight: 700; color: var(--ink-quiet); letter-spacing: .06em; }
  .pk-row { display: flex; align-items: flex-start; gap: 10px; padding: 6px 8px; border-radius: 10px; }
  .pk-row.looked { background: var(--veil-2); }
  .pk-row input { margin-top: 4px; }
  .pk-name { display: grid; gap: 1px; padding: 0; border: 0; background: none; color: var(--ink); font: inherit; text-align: left; cursor: pointer; }
  .pk-rail { display: flex; flex-direction: column; align-items: center; max-height: 60vh; overflow: hidden; }
  .pk-rail button { padding: 0; border: 0; background: none; font-size: 10px; line-height: 1.5; color: var(--ink-quiet); cursor: pointer; }
  .pk-rail button:disabled { color: var(--ink-faint); opacity: .4; cursor: default; }
  .pk-head { display: flex; flex-wrap: wrap; align-items: baseline; gap: 6px 12px; margin: 18px 0 6px; }
  .pk-head .kick { margin: 0; }
  .pk-links, .pk-chosen { margin: 0 0 12px; padding: 0; list-style: none; }
  .pk-links li { border-top: 1px solid var(--line); }
  .pk-links label { display: grid; grid-template-columns: auto 26px minmax(0, 1fr) auto; align-items: center; gap: 10px; margin: 0; padding: 9px 0; font-weight: 400; color: var(--ink); cursor: pointer; }
  .pk-links label > span:nth-child(3) { display: grid; }
  .strength { display: inline-block; width: 26px; border-top: 2px solid var(--role-catalog); }
  .strength.s1 { border-top-width: 1px; } .strength.s3 { border-top-width: 3px; } .strength.s4 { border-top-width: 4px; } .strength.s5 { border-top-width: 5px; }
  .pk-chosen li { display: flex; justify-content: space-between; align-items: center; padding: 6px 0; border-top: 1px solid var(--line); }
  .pk-x { border: 0; background: none; color: var(--ink-quiet); font-size: 18px; cursor: pointer; }
  .pk-col select { width: 100%; height: 44px; padding: 0 12px; border-radius: 12px; border: 1px solid var(--line-strong); background: var(--veil-1); color: var(--ink); font: inherit; }
  .pk-counts { margin-top: 18px; }
  @media (max-width: 1100px) { .pk { grid-template-columns: 1fr; } }
</style>

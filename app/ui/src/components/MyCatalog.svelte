<script lang="ts" module>
  // what was asked of the list outlives a visit to a card and back
  const kept = { query: "", state: "added" as Standing, only: [] as Only[], sort: "artist" as Sort, desc: false };
  type Standing = "added" | "to discover" | "excluded";
  type Only = "liked" | "never played" | "changed by me";
  type Sort = "artist" | "familiarity" | "links" | "last played";
</script>

<script lang="ts">
  // My catalog, as a list (mockup "My catalog A · list", Joel,
  // 2026-12-04): every card, who it is, how well you know them, what ties
  // them to the rest — your links ringed apart from the shared catalog's
  // links — when they last played, and what you changed. With "changed by
  // me" on, it is where a selection is proposed to the shared catalog
  // (0056): across every state, a box per artist, the change in plain
  // words, one pull request.
  import { onMount } from "svelte";
  import { ask, onReferenceFetched, send } from "../lib/frontier";
  import { go } from "../lib/route.svelte";
  import { label } from "../lib/wording";
  import type { CatalogRow } from "../lib/bindings/CatalogRow";
  import type { CardChange } from "../lib/bindings/CardChange";
  import Cover from "./Cover.svelte";
  import SortHead from "./SortHead.svelte";
  import Icon from "./Icon.svelte";
  import { t, plural } from "../lib/i18n/index.svelte";
  import { making, startMaking, stopMaking } from "../lib/making.svelte";

  let rows = $state<CatalogRow[] | null>(null);
  let query = $state(kept.query);
  let standing = $state<Standing>(kept.state);
  let only = $state<Only[]>(kept.only);
  let sort = $state<Sort>(kept.sort);
  let desc = $state(kept.desc);
  $effect(() => { kept.query = query; kept.state = standing; kept.only = only; kept.sort = sort; kept.desc = desc; });

  const load = () => ask("Catalog").then((r) => { if (typeof r === "object" && "Catalog" in r) rows = r.Catalog; });
  onMount(load);

  // --- "changed by me": propose a selection (0056)
  const proposing = $derived(only.includes("changed by me") && !making.on);
  let changes = $state<Record<string, CardChange> | null>(null);
  let unavailable = $state<string | null>(null);
  /** The boxes unticked: everything is chosen until then. */
  let unticked = $state<string[]>([]);
  /** A state picked while proposing; every state otherwise. */
  let scope = $state<Standing | null>(null);
  let opened = $state<string | null>(null);
  let word = $state("");
  let sending = $state(false);
  const readChanges = () => ask("Changes").then((r) => {
    if (typeof r === "object" && "Changes" in r) {
      changes = Object.fromEntries(r.Changes.cards.map((c) => [c.slug, c]));
      unavailable = r.Changes.unavailable;
    }
  });
  $effect(() => { if (proposing && changes === null) readChanges(); });
  // opening "changed by me" fetches the reference behind: what it took in
  // since (a proposal merged) leaves the list when it answers
  $effect(() => {
    if (!proposing) return;
    const off = onReferenceFetched(readChanges);
    send("FetchReference");
    return () => { off.then((u) => u()); };
  });
  const changed = (a: CatalogRow) => (changes ? a.slug in changes : a.changed !== null);
  const chosen = $derived(proposing && changes ? Object.keys(changes).filter((s) => !unticked.includes(s) && shownSlugs.has(s)) : []);
  const tick = (slug: string) => (unticked = unticked.includes(slug) ? unticked.filter((s) => s !== slug) : [...unticked, slug]);
  async function propose() {
    sending = true;
    await send({ ProposeSelection: { slugs: chosen, word: word.trim() || null } });
    sending = false;
    // the push runs behind; its outcome comes as a notice
  }
  /** What changed, in plain words (0056, 3). */
  function said(c: CardChange): string[] {
    if (c.new) return [t("new artist"), ...(c.what.includes("discography") ? [t("discography")] : [])];
    return c.what.map((w) => {
      switch (w) {
        case "tags": {
          const moved = c.tags_after.filter((t) => !c.tags_before.includes(t)).length + c.tags_before.filter((t) => !c.tags_after.includes(t)).length;
          return plural(moved || 1, "{n} tag", "{n} tags");
        }
        case "mbid": return t("MusicBrainz identity");
        case "spotify": return t("Spotify id");
        // the core's codes: name, doors, dates, origin, description, discography
        default: return t(w);
      }
    });
  }
  // the row's gestures: the artist changes state, the list reads again
  async function gesture(a: CatalogRow, g: "Add" | "Exclude" | "Include") {
    await send({ Artist: { aim: { Card: { slug: a.slug, name: a.name } }, gesture: g } });
    load();
  }
  // "new": brought by the last update of the catalog, still undecided
  const isNew = (a: CatalogRow) => a.arrived !== null && standingOf(a) === "to discover";
  const news = $derived((rows ?? []).filter(isNew));

  // "rosalia" finds ROSALÍA, as the core's search does
  const fold = (t: string) => t.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
  // an artist's state (0053) picks the list, one at a time; the narrower
  // filters add up inside it — "liked" only means something once added
  const standingOf = (a: CatalogRow): Standing => (a.excluded ? "excluded" : a.added ? "added" : "to discover");
  const narrow: Record<Only, (a: CatalogRow) => boolean> = {
    "liked": (a) => a.liked,
    "never played": (a) => a.days === null,
    "changed by me": (a) => changed(a),
  };
  const usable = (o: Only) => o !== "liked" || (standing === "added" && !proposing);
  const toggle = (o: Only) => { if (usable(o)) only = only.includes(o) ? only.filter((x) => x !== o) : [...only, o]; };
  const counts = $derived.by(() => {
    const n: Record<Standing, number> = { "added": 0, "to discover": 0, "excluded": 0 };
    // while proposing, the changed cards in each state
    for (const a of rows ?? []) if (!proposing || changed(a)) n[standingOf(a)]++;
    return n;
  });
  const standings: { s: Standing; tip: string }[] = [
    { s: "added", tip: "in your forkstify: your library, what you liked, the cards you made, what you added" },
    { s: "to discover", tip: "the catalog's cards you have not decided on yet — they come up in your branches now and then" },
    { s: "excluded", tip: "out of your forkstify: never played nor proposed, off the map and the search" },
  ];
  const never = Number.MAX_SAFE_INTEGER;
  // each column's order, and the way a first click sorts it: names from
  // a, the most familiar and the most tied first, the last played first
  const order: Record<Sort, (x: CatalogRow, y: CatalogRow) => number> = {
    "artist": (x, y) => x.name.localeCompare(y.name),
    "familiarity": (x, y) => x.familiarity - y.familiarity,
    "links": (x, y) => x.tied - y.tied,
    "last played": (x, y) => (y.days ?? never) - (x.days ?? never),
  };
  const firstDesc: Record<Sort, boolean> = { "artist": false, "familiarity": true, "links": true, "last played": true };
  const sortBy = (o: Sort) => { if (sort === o) desc = !desc; else { sort = o; desc = firstDesc[o]; } };
  const shown = $derived.by(() => {
    if (!rows) return [];
    const q = fold(query.trim());
    const inState = (a: CatalogRow) => (proposing ? scope === null || standingOf(a) === scope : standingOf(a) === standing);
    const found = rows.filter((a) => inState(a) && only.every((o) => !usable(o) || narrow[o](a)) && (!q || fold(a.name).includes(q) || a.tags.some((t) => fold(t).includes(q))));
    // the core sends them by name: a stable sort keeps that order on ties
    found.sort((x, y) => (desc ? -1 : 1) * order[sort](x, y));
    // the newcomers first, in the list of the undecided
    return standing === "to discover" ? found.sort((x, y) => Number(isNew(y)) - Number(isNew(x))) : found;
  });
  const shownSlugs = $derived(new Set(shown.map((a) => a.slug)));

  function ago(days: number | null): string {
    if (days === null) return t("never played");
    if (days < 1) return t("today");
    if (days < 7) return t("{n}d", { n: days });
    if (days < 60) return t("{n}w", { n: Math.round(days / 7) });
    if (days < 365) return t("{n}mo", { n: Math.round(days / 30) });
    return t("{n}y", { n: Math.round(days / 365) });
  }
  const tieWord = (a: CatalogRow) =>
    // plural fills {n} only: the names go in after
    plural(a.tied, "{n} link: {names}", "{n} links: {names}").replace("{names}", a.ties.map((tie) => tie.name).join(", ")) +
    (a.tied > a.ties.length ? ` ${t("and {n} more", { n: a.tied - a.ties.length })}` : "");
  // --- "make a patch" (0071): a box per artist, none ticked at first;
  // the filters and the search narrow the list, the ticks stay
  const ticked = $derived(new Set(making.slugs));
  const tickPatch = (slug: string) =>
    (making.slugs = ticked.has(slug) ? making.slugs.filter((s) => s !== slug) : [...making.slugs, slug]);
  const allShownTicked = $derived(shown.length > 0 && shown.every((a) => ticked.has(a.slug)));
  function tickShown() {
    if (allShownTicked) making.slugs = making.slugs.filter((s) => !shownSlugs.has(s));
    else making.slugs = [...new Set([...making.slugs, ...shown.map((a) => a.slug)])];
  }
  function toggleMaking() {
    if (making.on) stopMaking();
    else {
      startMaking();
      only = only.filter((o) => o !== "changed by me");
    }
  }
  const boxed = $derived(proposing || making.on);

  // "add an artist": the home's search makes the card of whoever it finds
  function add() {
    go({ name: "home" });
    setTimeout(() => document.getElementById("q")?.focus(), 50);
  }
</script>

<main>
  <section class="top" aria-label={t("my catalog")}>
    <div class="title">
      <h1 class="mono">{t("my catalog")}</h1>
      <span class="meta grow">{rows ? making.on ? t("tick the artists of the patch — {n} shown", { n: shown.length }) : proposing ? t("{n} artists you changed — tick what to propose to the shared catalog", { n: shown.length }) : (standing === "added" ? t("{n} artists in your forkstify", { n: shown.length }) : standing === "to discover" ? t("{n} cards you have not decided on", { n: shown.length }) : t("{n} artists out of your forkstify", { n: shown.length })) : t("reading the cards…")}</span>
      <button class="btn" class:on={making.on} aria-pressed={making.on} onclick={toggleMaking}>{making.on ? t("stop making a patch") : t("make a patch")}</button>
      <button class="btn" onclick={add}><Icon name="plus" size={16} /> {t("add an artist")}</button>
    </div>
    <div class="tools">
      <label for="cq" class="hidden">{t("search my catalog")}</label>
      <input id="cq" class="in" type="search" placeholder={t("an artist or a tag")} bind:value={query} />
      <div class="seg" role="group" aria-label={t("which artists")}>
        {#each standings as { s, tip }}
          {@const on = proposing ? scope === s : standing === s}
          <button class:on class={s === "added" ? "st-added" : s === "to discover" ? "st-disc" : "st-excl"} aria-pressed={on} title={t(tip)}
            onclick={() => (proposing ? (scope = scope === s ? null : s) : (standing = s))}><span class="dot" aria-hidden="true"></span>{t(s)} <span class="n mono">{rows ? counts[s] : ""}</span></button>
        {/each}
      </div>
      {#if !proposing && standing === "to discover" && news.length}
        <p class="news meta"><b>{t("{n} new", { n: news.length })}</b> {t("since the update of the catalog on {date} — add the ones you want in your forkstify, exclude the others; until then they come up in your branches now and then.", { date: news[0].arrived ?? "" })}</p>
      {/if}
      <div class="group" role="group" aria-label={t("only")}><span class="small meta">{t("only:")}</span>
        {#each (making.on ? ["liked", "never played"] as const : ["liked", "never played", "changed by me"] as const) as o}
          <button class="btn s" class:on={usable(o) && only.includes(o)} class:off={!usable(o)} aria-pressed={usable(o) && only.includes(o)} aria-disabled={!usable(o)}
            title={usable(o) ? "" : t("only an artist you added can be liked")} onclick={() => toggle(o)}>{t(`${o}|filter`)}</button>
        {/each}
      </div>
    </div>
  </section>

  <section class="list" aria-label={t("artists")}>
    <div class="row head small meta" class:boxed>{#if making.on}<input type="checkbox" class="box" aria-label={allShownTicked ? t("untick every artist shown") : t("tick every artist shown")}
      title={allShownTicked ? t("untick every artist shown") : t("tick every artist shown")} checked={allShownTicked} onchange={tickShown} />{:else if proposing}<span></span>{/if}<span></span>{#each ["artist", "familiarity", "links", "last played"] as const as o}<SortHead label={t(o)} on={sort === o} {desc} onclick={() => sortBy(o)} />{/each}<span></span></div>
    {#each shown as a (a.slug)}
      {@const c = proposing && changes ? changes[a.slug] : undefined}
      <div class="row" class:boxed class:disc={standingOf(a) === "to discover"} class:excl={a.excluded}>
        {#if making.on}
          <input type="checkbox" class="box" aria-label={t("put {name} in the patch", { name: a.name })} checked={ticked.has(a.slug)} onchange={() => tickPatch(a.slug)} />
        {:else if proposing}
          <input type="checkbox" class="box" aria-label={t("propose {name}", { name: a.name })} disabled={!c} checked={!!c && !unticked.includes(a.slug)} onchange={() => tick(a.slug)} />
        {/if}
        <button class="pic" tabindex="-1" aria-hidden="true" onclick={() => go({ name: "artist", slug: a.slug })}><Cover url={a.cover} size={40} /></button>
        <div class="who">
          <button class="mono name" onclick={() => go({ name: "artist", slug: a.slug })}>{a.name}{#if isNew(a)}<span class="new">{t("new")}</span>{/if}</button>
          <span class="small meta">{a.tags.slice(0, 3).join(" · ")}</span>
        </div>
        <span class="fam" role="img" aria-label={t("familiarity {n} of 5", { n: a.familiarity })} title={t("familiarity {n} of 5", { n: a.familiarity })}>
          {#each [1, 2, 3, 4, 5] as i}<span class="s" class:on={i <= a.familiarity}></span>{/each}
        </span>
        <span class="ties" role="img" aria-label={a.tied ? tieWord(a) : t("no link yet")}>
          {#each a.ties as tie}
            <button class="tie" class:mine={tie.mine} title={`${tie.name} · ${tie.mine ? t("your link") : t("link, {how}", { how: label(tie.kind) })}`}
              onclick={() => go({ name: "artist", slug: tie.slug })}>
              {#if tie.cover}<img src={tie.cover} alt="" loading="lazy" />{:else}<span class="mono">{tie.name.slice(0, 1)}</span>{/if}
            </button>
          {/each}
          {#if a.tied > a.ties.length}<span class="mono small meta more">+{a.tied - a.ties.length}</span>{/if}
          {#if !a.tied}<span class="small dim">—</span>{/if}
        </span>
        <span class="mono small meta">{ago(a.days)}</span>
        <span class="marks">
          {#if standingOf(a) === "to discover"}
            <button class="btn s add" aria-label={t("add {name} to my forkstify", { name: a.name })} onclick={() => gesture(a, "Add")}>{t("add")}</button>
            <button class="btn s quiet" aria-label={t("exclude {name}", { name: a.name })} onclick={() => gesture(a, "Exclude")}>{t("exclude")}</button>
          {:else if a.excluded}
            <button class="btn s" aria-label={t("include {name} again", { name: a.name })} onclick={() => gesture(a, "Include")}>{t("include again")}</button>
          {/if}
          {#if c}
            <button class="small edit what" aria-expanded={opened === a.slug} onclick={() => (opened = opened === a.slug ? null : a.slug)}>{said(c).join(" · ")} <span aria-hidden="true">{opened === a.slug ? "▴" : "▾"}</span></button>
          {:else if a.changed}<span class="small edit">{a.changed === "added" ? t("added by you") : a.changed === "edited" ? t("edited by you") : `${a.changed} by you`}</span>{/if}
          {#if a.liked}<span class="heart" role="img" aria-label={t("liked")}><Icon name="heart" size={16} /></span>{/if}
        </span>
      </div>
      {#if c && opened === a.slug}
        <div class="change">
          {#if c.new}
            <p class="small meta">{t("a card the shared catalog does not have yet")}</p>
            {#if c.tags_after.length}<div class="chips">{#each c.tags_after as t}<span class="chip">{t}</span>{/each}</div>{/if}
            {#if c.tops_after.length}<p class="small"><span class="meta">{t("top tracks")}</span> {c.tops_after.join(" · ")}</p>{/if}
            {#if c.description_after}<p class="small">{c.description_after}</p>{/if}
          {:else}
            {#if c.what.includes("tags")}
              <div class="chips"><span class="small meta">{t("tags")}</span>
                {#each c.tags_after as t}<span class="chip" class:plus={!c.tags_before.includes(t)}>{t}</span>{/each}
                {#each c.tags_before.filter((tag) => !c.tags_after.includes(tag)) as tag}<span class="chip minus" title={t("removed")}>{tag}</span>{/each}
              </div>
            {/if}
            {#if c.what.includes("description")}
              <p class="small"><span class="meta">{t("before")}</span> {c.description_before ?? t("none")}</p>
              <p class="small"><span class="meta">{t("now|description")}</span> {c.description_after ?? t("none")}</p>
            {/if}
            {#if c.what.some((w) => ["mbid", "spotify", "name", "dates", "origin", "doors"].includes(w))}
              <p class="small meta">{t("and its {what} — open the card to see them", { what: c.what.filter((w) => ["mbid", "spotify", "name", "dates", "origin", "doors"].includes(w)).map((w) => t(({ mbid: "MusicBrainz identity", spotify: "Spotify id", doors: "doors" } as Record<string, string>)[w] ?? w)).join(", ") })}</p>
            {/if}
          {/if}
          {#if c.what.includes("discography")}<p class="small meta">{t("its discography — MusicBrainz data, nothing to read")}</p>{/if}
        </div>
      {/if}
    {:else}
      {#if rows}<p class="meta pad">{query.trim() ? t("no artist here for “{q}”", { q: query.trim() }) : t("no artist here")}</p>{/if}
    {/each}
  </section>

  {#if making.on}
    <section class="bar" aria-label={t("make a patch")}>
      <span class="mono"><b>{making.slugs.length}</b> {t("artists ticked")}</span>
      {#if making.slug}<span class="small meta">{t("a new version of {name}", { name: making.made?.name ?? making.slug })}</span>{/if}
      <button class="btn primary" disabled={making.slugs.length < 2} onclick={() => go({ name: "patch-make" })}>{t("see its links, then write it")}</button>
      <span class="small meta">{t("a link goes in when both its artists are ticked — your plays and likes never do")}</span>
    </section>
  {:else if proposing}
    <section class="bar" aria-label={t("propose to the shared catalog")}>
      {#if unavailable}
        <span class="meta">{unavailable}</span>
      {:else}
        <span class="mono"><b>{chosen.length}</b> {t("chosen")}</span>
        <label for="pw" class="hidden">{t("a word for whoever reviews it")}</label>
        <input id="pw" class="in" type="text" placeholder={t("a word for whoever reviews it (optional)")} bind:value={word} />
        <button class="btn primary" disabled={!chosen.length || sending} onclick={propose}>{sending ? t("proposing…") : t("propose to the shared catalog")}</button>
        <span class="small meta">{t("one pull request — your links never go")}</span>
      {/if}
    </section>
  {/if}
</main>

<style>
  main { flex-grow: 1; display: flex; flex-direction: column; }
  .top { display: flex; flex-direction: column; gap: var(--space-8); padding: var(--space-9); }
  .title { display: flex; flex-wrap: wrap; align-items: baseline; gap: var(--space-5) var(--space-8); }
  h1 { margin: 0; font-size: var(--text-2xl); line-height: var(--leading-tight); color: var(--text-bright); }
  .grow { flex-grow: 1; }
  .meta { color: var(--text-meta); }
  .dim { color: var(--text-dim); }
  .pad { padding: var(--space-6) 0; }
  .tools { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-6) var(--space-9); }
  .hidden { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  /* the same size as on the connections map (Joel, 2026-12-09) */
  .in { width: 220px; height: 32px; box-sizing: border-box; padding: 0 var(--space-5);
    background: var(--surface-panel); color: var(--text-bright); border: 1px solid var(--text-dim); border-radius: 6px; font: inherit; }
  .group { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-3); }
  .btn.s { min-height: 32px; padding: 0 var(--space-5); font-size: var(--text-term); }
  .btn.on { border-color: var(--role-branch); background: var(--surface-raised); font-weight: 700; }
  .row.head .box { align-self: center; }
  .btn.off { opacity: .4; cursor: not-allowed; }
  .seg { display: inline-flex; border: 1px solid var(--text-dim); border-radius: 6px; overflow: hidden; }
  .seg button { min-height: 32px; padding: 0 var(--space-5); font-size: var(--text-term); display: inline-flex; align-items: center; gap: var(--space-3);
    border-left: 1px solid var(--text-dim); color: var(--text-meta); }
  .seg button:first-child { border-left: 0; }
  .seg button:hover { background: var(--surface-raised); }
  .seg button.on { background: var(--surface-raised); color: var(--text-bright); font-weight: 700; box-shadow: inset 0 -3px 0 var(--seg); }
  .seg .dot { display: block; width: 8px; height: 8px; border-radius: 50%; background: var(--seg); }
  .seg .st-disc .dot { background: none; border: 2px dashed var(--seg); box-sizing: border-box; }
  .seg .n { font-size: var(--text-term); font-weight: 400; color: var(--text-meta); }
  .st-added { --seg: var(--role-catalog); }
  .news { flex-basis: 100%; margin: 0; }
  .news b { color: var(--role-vector); }
  .new { display: inline-block; margin-left: var(--space-3); padding: 0 6px; border: 1px solid var(--role-vector); border-radius: 4px;
    font-size: var(--text-term); font-weight: 400; line-height: 18px; color: var(--role-vector); }
  .row.disc .pic { outline: 2px dashed var(--role-vector); outline-offset: 2px; border-radius: 6px; }
  .row.excl .pic { filter: grayscale(1); opacity: .5; }
  .row.excl .name { color: var(--text-meta); }
  .btn.add { border-color: var(--role-vector); color: var(--role-vector); }
  .btn.quiet { color: var(--text-meta); }
  .st-disc { --seg: var(--role-vector); }
  .st-excl { --seg: var(--text-dim); }
  .list { flex-grow: 1; box-sizing: border-box; padding: var(--space-9); border-top: var(--border-panel); background: var(--surface-panel);
    display: flex; flex-direction: column; }
  .row { display: grid; grid-template-columns: 40px minmax(0, 1fr) 96px 150px 110px 220px; align-items: center; justify-items: start;
    gap: 0 var(--space-9); padding: 10px 0; border-bottom: 1px solid var(--rule-color); }
  .row > * { min-width: 0; }
  .row.head { padding-top: 0; }
  .pic:hover, .name:hover, .tie:hover { opacity: .5; }
  .who { display: flex; flex-direction: column; }
  .who > * { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; max-width: 100%; text-align: left; }
  .name { font-weight: 700; color: var(--text-bright); }
  .fam { display: inline-flex; gap: 2px; }
  .fam .s { display: block; width: 5px; height: 10px; border-radius: 1px; background: var(--text-dim); }
  .fam .on { background: var(--role-catalog); }
  .ties { display: flex; align-items: center; padding-left: 2px; }
  .tie { flex: none; display: flex; align-items: center; justify-content: center; width: 28px; height: 28px; margin-left: -7px;
    box-sizing: border-box; border-radius: 50%; border: 2px solid var(--role-catalog); box-shadow: 0 0 0 2px var(--surface-panel);
    overflow: hidden; background: var(--surface-raised); color: var(--text-bright); font-size: var(--text-term); padding: 0; }
  .tie:first-child { margin-left: 0; }
  .tie.mine { border-color: var(--role-edit); }
  .tie img { display: block; width: 100%; height: 100%; object-fit: cover; }
  .more { margin-left: var(--space-3); }
  .marks { display: flex; align-items: center; justify-content: flex-end; gap: var(--space-3); justify-self: stretch; white-space: nowrap; }
  .edit { font-weight: 700; color: var(--role-edit); }
  .what { overflow: hidden; text-overflow: ellipsis; max-width: 100%; }
  .what:hover { text-decoration: underline; }
  .row.boxed { grid-template-columns: 20px 40px minmax(0, 1fr) 96px 150px 110px 260px; }
  /* drawn here: WebKitGTK's own box draws a check too big for it */
  .box { appearance: none; -webkit-appearance: none; margin: 0; flex: none; width: 18px; height: 18px; box-sizing: border-box;
    border: 2px solid var(--text-dim); border-radius: 4px; display: grid; place-content: center; cursor: pointer; }
  .box::before { content: ""; width: 9px; height: 5px; box-sizing: border-box; border: solid var(--text-on-accent);
    border-width: 0 0 2px 2px; transform: translateY(-1px) rotate(-45deg); visibility: hidden; }
  .box:checked { background: var(--role-edit); border-color: var(--role-edit); }
  .box:checked::before { visibility: visible; }
  .box:disabled { opacity: .4; cursor: default; }
  .box:focus-visible { outline: var(--border-focus); outline-offset: 2px; }
  .change { display: flex; flex-direction: column; gap: var(--space-3); padding: var(--space-5) var(--space-6) var(--space-6) 76px;
    border-bottom: 1px solid var(--rule-color); background: var(--surface-terminal); }
  .change p { margin: 0; }
  .chips { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-2); }
  .chip { padding: 0 var(--space-4); border-radius: 999px; border: 1px solid var(--text-dim); font-size: var(--text-term); color: var(--text-primary); }
  .chip.plus { border-color: var(--role-edit); color: var(--role-edit); font-weight: 700; }
  .chip.minus { text-decoration: line-through; color: var(--text-meta); }
  .bar { position: sticky; bottom: 0; display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-5) var(--space-8);
    padding: var(--space-6) var(--space-9); background: var(--surface-raised); border-top: 1px solid var(--role-edit); }
  .primary { background: var(--role-edit); border-color: var(--role-edit); color: var(--text-on-accent); font-weight: 700; }
  .primary:disabled { opacity: .4; cursor: default; }
  .heart { display: flex; color: var(--role-playing); }
  .heart :global(svg path) { fill: currentColor; }
</style>

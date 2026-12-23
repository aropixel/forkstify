<script lang="ts" module>
  // what was asked of the list outlives a visit to a card and back
  const kept = { query: "", state: "added" as Standing, only: [] as Only[], sort: "artist" as Sort, desc: false };
  type Standing = "added" | "to discover" | "excluded" | "beyond";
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
  import Skeleton from "./Skeleton.svelte";
  import { onMount, tick as settled } from "svelte";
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
  import { initials } from "../lib/placeholder";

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
  const standingOf = (a: CatalogRow): Standing => (a.excluded ? "excluded" : a.added ? "added" : a.beyond ? "beyond" : "to discover");
  const narrow: Record<Only, (a: CatalogRow) => boolean> = {
    "liked": (a) => a.liked,
    "never played": (a) => a.days === null,
    "changed by me": (a) => changed(a),
  };
  const usable = (o: Only) => o !== "liked" || (standing === "added" && !proposing);
  const toggle = (o: Only) => { if (usable(o)) only = only.includes(o) ? only.filter((x) => x !== o) : [...only, o]; };
  const counts = $derived.by(() => {
    const n: Record<Standing, number> = { "added": 0, "to discover": 0, "excluded": 0, "beyond": 0 };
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
    // by letter first, so each letter's artists stay together under its header
    "artist": (x, y) => LETTERS.indexOf(letterOf(x.name)) - LETTERS.indexOf(letterOf(y.name)) || x.name.localeCompare(y.name),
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

  // --- a to z (mockup "catalog · a to z", Joel, 2026-12-20): a header
  // per letter in the list, a rail of letters on its right edge; under
  // another sort, a letter switches back to a to z
  const LETTERS = ["#", ..."ABCDEFGHIJKLMNOPQRSTUVWXYZ"];
  /** A list this short fits in a glance: no rail. */
  const RAIL = 12;
  // Ørsted under O, Élodie under E; a digit or a sign under #
  function letterOf(name: string): string {
    const c = fold(name.trim()).replace(/^ø/, "o").charAt(0).toUpperCase();
    return c >= "A" && c <= "Z" ? c : "#";
  }
  const perLetter = $derived.by(() => {
    const n = new Map<string, number>();
    for (const a of shown) { const l = letterOf(a.name); n.set(l, (n.get(l) ?? 0) + 1); }
    return n;
  });
  // the newcomers put first break the runs: no headers then, the rail
  // jumps to the first artist of the letter
  const lettered = $derived(sort === "artist" && !(standing === "to discover" && shown.some(isNew)));
  /** Where each letter starts in the list as shown. */
  const firsts = $derived.by(() => {
    const at = new Map<string, string>();
    for (const a of shown) { const l = letterOf(a.name); if (!at.has(l)) at.set(l, a.slug); }
    return at;
  });
  const marks = $derived(new Set(firsts.values()));
  let list = $state<HTMLElement | null>(null);
  let current = $state<string | null>(null);
  let headBottom = $state(0);
  const measureHead = () => (headBottom = document.querySelector(".app > .top")?.getBoundingClientRect().bottom ?? 0);
  // the letter on screen: the last mark above the top of the list's view
  function follow() {
    measureHead();
    if (sort !== "artist" || !list) { current = null; return; }
    let on: string | null = null;
    for (const m of list.querySelectorAll<HTMLElement>("[data-az]")) {
      if (m.getBoundingClientRect().top - headBottom > 24) break;
      on = m.dataset.az ?? null;
    }
    current = on ?? (shown.length ? letterOf(shown[0].name) : null);
  }
  let pending = false;
  const onScroll = () => { if (!pending) { pending = true; requestAnimationFrame(() => { pending = false; follow(); }); } };
  $effect(() => {
    void shown; void sort;
    requestAnimationFrame(follow);
    addEventListener("scroll", onScroll, { passive: true });
    addEventListener("resize", onScroll);
    return () => { removeEventListener("scroll", onScroll); removeEventListener("resize", onScroll); };
  });
  async function jump(l: string) {
    if (sort !== "artist" || desc) { sort = "artist"; desc = false; }
    await settled();
    const m = list?.querySelector<HTMLElement>(`[data-az="${l}"]`);
    if (!m) return;
    measureHead();
    // at once, not smoothly: WebKitGTK has no time to paint the rows a
    // smooth scroll crosses, and shows the window's white for a moment
    scrollTo({ top: m.getBoundingClientRect().top + scrollY - headBottom - 12 });
  }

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

  async function start(slug: string) {
    await send({ Start: { seed: { Artist: slug } } });
    go({ name: "listening" });
  }
  // "add an artist": the home's search makes the card of whoever it finds
  function add() {
    go({ name: "home" });
    setTimeout(() => document.getElementById("q")?.focus(), 50);
  }
</script>

<main>
  <section class="top" aria-label={t("my catalog")}>
    <div class="title">
      <div class="grow words">
      <h1 class="sg-h1">{t("my catalog")}</h1>
      <span class="sub">{rows ? making.on ? t("tick the artists of the patch — {n} shown", { n: shown.length }) : proposing ? t("{n} artists you changed — tick what to propose to the shared catalog", { n: shown.length }) : (standing === "added" ? t("{n} artists in your forkstify", { n: shown.length }) : standing === "to discover" ? t("{n} cards you have not decided on", { n: shown.length }) : t("{n} artists out of your forkstify", { n: shown.length })) : t("reading the cards…")}</span>
      </div>
      <button class="sg-btn" class:making={making.on} aria-pressed={making.on} onclick={toggleMaking}>{making.on ? t("stop making a patch") : t("make a patch")}</button>
      <button class="sg-btn" onclick={add}><Icon name="plus" size={16} /> {t("add an artist")}</button>
    </div>
    <div class="tools">
      <div class="sg-field sg-field-pill find">
        <Icon name="search" size={18} stroke={1.8} />
        <label for="cq" class="hidden">{t("search my catalog")}</label>
        <input id="cq" type="search" placeholder={t("an artist or a tag")} bind:value={query} />
      </div>
      <div class="sg-seg" role="group" aria-label={t("which artists")}>
        {#each standings as { s, tip }}
          {@const on = proposing ? scope === s : standing === s}
          <button class:on class={s === "added" ? "st-added" : s === "to discover" ? "st-disc" : "st-excl"} aria-pressed={on} title={t(tip)}
            onclick={() => (proposing ? (scope = scope === s ? null : s) : (standing = s))}><span class="dot" aria-hidden="true"></span>{t(s)}{#if rows}<span class="sg-count">{counts[s]}</span>{/if}</button>
        {/each}
      </div>
      {#if !proposing && standing === "to discover" && news.length}
        <p class="news meta"><b>{t("{n} new", { n: news.length })}</b> {t("since the update of the catalog on {date} — add the ones you want in your forkstify, exclude the others; until then they come up in your branches now and then.", { date: news[0].arrived ?? "" })}</p>
      {/if}
      <div class="group" role="group" aria-label={t("only")}><span class="small meta">{t("only:")}</span>
        {#each (making.on ? ["liked", "never played"] as const : ["liked", "never played", "changed by me"] as const) as o}
          <button class="sg-chip" class:on={usable(o) && only.includes(o)} class:off={!usable(o)} aria-pressed={usable(o) && only.includes(o)} aria-disabled={!usable(o)}
            title={usable(o) ? "" : t("only an artist you added can be liked")} onclick={() => toggle(o)}>{t(`${o}|filter`)}</button>
        {/each}
      </div>
    </div>
  </section>

  <section class="list sg-list" class:railed={shown.length > RAIL} aria-label={t("artists")} bind:this={list}>
    <div class="row sg-lr sg-lr-head" class:boxed>{#if making.on}<input type="checkbox" class="sg-box" aria-label={allShownTicked ? t("untick every artist shown") : t("tick every artist shown")}
      title={allShownTicked ? t("untick every artist shown") : t("tick every artist shown")} checked={allShownTicked} onchange={tickShown} />{:else if proposing}<span></span>{/if}<span></span>{#each ["artist", "familiarity", "links", "last played"] as const as o}<SortHead label={t(o)} on={sort === o} {desc} onclick={() => sortBy(o)} />{/each}<span></span></div>
    {#each shown as a (a.slug)}
      {@const c = proposing && changes ? changes[a.slug] : undefined}
      {@const first = marks.has(a.slug) ? letterOf(a.name) : null}
      {#if first && lettered}<div class="az-let" data-az={first}>{first} <span>{plural(perLetter.get(first) ?? 0, "{n} artist", "{n} artists")}</span></div>{/if}
      <div class="row sg-lr" data-az={first && !lettered ? first : undefined} class:boxed class:disc={standingOf(a) === "to discover"} class:excl={a.excluded}>
        {#if making.on}
          <input type="checkbox" class="sg-box" aria-label={t("put {name} in the patch", { name: a.name })} checked={ticked.has(a.slug)} onchange={() => tickPatch(a.slug)} />
        {:else if proposing}
          <input type="checkbox" class="sg-box" aria-label={t("propose {name}", { name: a.name })} disabled={!c} checked={!!c && !unticked.includes(a.slug)} onchange={() => tick(a.slug)} />
        {/if}
        <button class="pic" tabindex="-1" aria-hidden="true" onclick={() => go({ name: "artist", slug: a.slug })}><Cover url={a.cover} name={a.name} size={44} round /></button>
        <div class="who">
          <button class="sg-name name" onclick={() => go({ name: "artist", slug: a.slug })}>{a.name}{#if isNew(a)}<span class="new">{t("new")}</span>{/if}</button>
          <span class="small meta">{a.tags.slice(0, 3).join(" · ")}</span>
        </div>
        <span class="fam" role="img" aria-label={t("familiarity {n} of 5", { n: a.familiarity })} title={t("familiarity {n} of 5", { n: a.familiarity })}>
          {#each [1, 2, 3, 4, 5] as i}<span class="s" class:on={i <= a.familiarity}></span>{/each}
        </span>
        <span class="ties" role="img" aria-label={a.tied ? tieWord(a) : t("no link yet")}>
          {#each a.ties as tie}
            <button class="tie" class:mine={tie.mine} title={`${tie.name} · ${tie.mine ? t("your link") : t("link, {how}", { how: label(tie.kind) })}`}
              onclick={() => go({ name: "artist", slug: tie.slug })}>
              {#if tie.cover}<img src={tie.cover} alt="" loading="lazy" />{:else}<span>{initials(tie.name).slice(0, 1)}</span>{/if}
            </button>
          {/each}
          {#if a.tied > a.ties.length}<span class="sg-count more">+{a.tied - a.ties.length}</span>{/if}
          {#if !a.tied}<span class="small dim">{t("no link yet")}</span>{/if}
        </span>
        <span class="small meta tn">{ago(a.days)}</span>
        <span class="marks">
          {#if standingOf(a) === "to discover"}
            <button class="sg-btn sg-btn-s add" aria-label={t("add {name} to my forkstify", { name: a.name })} onclick={() => gesture(a, "Add")}>{t("add")}</button>
            <button class="sg-btn sg-btn-s sg-btn-quiet" aria-label={t("exclude {name}", { name: a.name })} onclick={() => gesture(a, "Exclude")}>{t("exclude")}</button>
          {:else if a.excluded}
            <button class="sg-btn sg-btn-s" aria-label={t("include {name} again", { name: a.name })} onclick={() => gesture(a, "Include")}>{t("include again")}</button>
          {/if}
          {#if c}
            <button class="small edit what" aria-expanded={opened === a.slug} onclick={() => (opened = opened === a.slug ? null : a.slug)}>{said(c).join(" · ")} <span aria-hidden="true">{opened === a.slug ? "▴" : "▾"}</span></button>
          {:else if a.changed}<span class="small edit">{a.changed === "added" ? t("added by you") : a.changed === "edited" ? t("edited by you") : `${a.changed} by you`}</span>{/if}
          {#if a.liked}<span class="heart" role="img" aria-label={t("liked")} title={t("liked")}><Icon name="heart" size={18} /></span>{/if}
          {#if !a.excluded && !boxed}<button class="sg-play sg-play-s" aria-label={t("start a journey from {name}", { name: a.name })} title={t("start a journey")} onclick={() => start(a.slug)}><Icon name="play" size={14} /></button>{/if}
        </span>
      </div>
      {#if c && opened === a.slug}
        <div class="change">
          {#if c.new}
            <p class="small meta">{t("a card the shared catalog does not have yet")}</p>
            {#if c.tags_after.length}<div class="chips">{#each c.tags_after as t}<span class="sg-chip">{t}</span>{/each}</div>{/if}
            {#if c.tops_after.length}<p class="small"><span class="meta">{t("top tracks")}</span> {c.tops_after.join(" · ")}</p>{/if}
            {#if c.description_after}<p class="small">{c.description_after}</p>{/if}
          {:else}
            {#if c.what.includes("tags")}
              <div class="chips"><span class="small meta">{t("tags")}</span>
                {#each c.tags_after as t}<span class="sg-chip" class:plus={!c.tags_before.includes(t)}>{t}</span>{/each}
                {#each c.tags_before.filter((tag) => !c.tags_after.includes(tag)) as tag}<span class="sg-chip minus" title={t("removed")}>{tag}</span>{/each}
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
      {#if !rows}<Skeleton rows={8} round label={t("reading the cards…")} />{:else}<p class="meta pad">{query.trim() ? t("no artist here for “{q}”", { q: query.trim() }) : t("no artist here")}</p>{/if}
    {/each}
    {#if shown.length > RAIL}
      <div class="az-track">
        <nav class="az" aria-label={t("jump to a letter")} style="top: {headBottom + 16}px; height: min(640px, calc(100vh - {headBottom + 32}px))">
          {#each LETTERS as l}
            {@const none = !perLetter.has(l)}
            <button class:on={!none && current === l} class:none disabled={none} aria-current={!none && current === l ? "true" : undefined}
              title={none ? "" : plural(perLetter.get(l) ?? 0, "{n} artist", "{n} artists")} onclick={() => jump(l)}>{l}</button>
          {/each}
        </nav>
      </div>
    {/if}
  </section>

  {#if making.on}
    <section class="bar" aria-label={t("make a patch")}>
      <span><b class="tn">{making.slugs.length}</b> {t("artists ticked")}</span>
      {#if making.slug}<span class="small meta">{t("a new version of {name}", { name: making.made?.name ?? making.slug })}</span>{/if}
      <button class="sg-btn sg-btn-main" disabled={making.slugs.length < 2} onclick={() => go({ name: "patch-make" })}>{t("see its links, then write it")}</button>
      <span class="small meta">{t("a link goes in when both its artists are ticked — your plays and likes never do")}</span>
    </section>
  {:else if proposing}
    <section class="bar" aria-label={t("propose to the shared catalog")}>
      {#if unavailable}
        <span class="meta">{unavailable}</span>
      {:else}
        <span><b class="tn">{chosen.length}</b> {t("chosen")}</span>
        <label for="pw" class="hidden">{t("a word for whoever reviews it")}</label>
        <input id="pw" class="sg-field word" type="text" placeholder={t("a word for whoever reviews it (optional)")} bind:value={word} />
        <button class="sg-btn sg-btn-main" aria-busy={sending} disabled={!chosen.length || sending} onclick={propose}>{sending ? t("proposing…") : t("propose to the shared catalog")}</button>
        <span class="small meta">{t("one pull request — your links never go")}</span>
      {/if}
    </section>
  {/if}
</main>

<style>
  main { flex-grow: 1; display: flex; flex-direction: column; padding: 0 48px 48px; }
  .top { display: flex; flex-direction: column; gap: 20px; padding: 8px 0 20px; }
  .title { display: flex; flex-wrap: wrap; align-items: flex-end; gap: 12px; }
  .words { display: flex; flex-direction: column; gap: 6px; min-width: 0; }
  .sub { color: var(--ink-quiet); }
  .grow { flex: 1 1 420px; }
  .sg-btn.making { border-color: var(--role-yours); background: var(--role-yours-tint); color: var(--role-yours); }
  .meta { color: var(--ink-quiet); }
  .dim { color: var(--ink-faint); }
  .pad { padding: 18px 12px; margin: 0; }
  .tools { display: flex; flex-wrap: wrap; align-items: center; gap: 12px 20px; }
  .hidden { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  .find { width: 300px; height: 40px; color: var(--ink-quiet); }
  .find input { color: var(--ink); }
  .group { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .sg-chip.off { opacity: .4; cursor: not-allowed; }
  /* the three states, one at a time: a dot of each one's colour */
  .sg-seg button { display: inline-flex; align-items: center; gap: 8px; }
  .sg-seg .dot { display: block; width: 8px; height: 8px; border-radius: 50%; background: var(--seg); }
  .sg-seg .st-disc .dot { background: none; border: 2px dashed var(--seg); width: 10px; height: 10px; }
  .sg-seg .sg-count { margin-right: -8px; }
  .sg-seg button.on .sg-count { background: rgba(8, 10, 18, .15); color: var(--bg); }
  .st-added { --seg: var(--role-catalog); }
  .st-disc { --seg: var(--role-comfort); }
  .st-excl { --seg: var(--ink-faint); }
  .news { flex-basis: 100%; margin: 0; }
  .news b { color: var(--role-comfort); }
  .new { display: inline-flex; align-items: center; height: 20px; margin-left: 8px; padding: 0 8px; border-radius: var(--radius-pill);
    background: var(--role-comfort-tint); font-family: var(--font-text); font-size: 11px; font-weight: 600; color: var(--role-comfort); vertical-align: 2px; }
  .row.disc .pic :global(.cover) { outline: 2px dashed var(--role-comfort); outline-offset: 2px; }
  .row.disc .pic { border-radius: 50%; }
  .row.excl .pic { filter: grayscale(1); opacity: .5; }
  .row.excl .name { color: var(--ink-quiet); text-decoration: line-through; }
  .sg-btn.add { border-color: var(--role-comfort); color: var(--role-comfort); }
  .row { grid-template-columns: 44px minmax(0, 1.4fr) 96px 160px 110px minmax(150px, auto); }
  /* a row off screen is neither laid out nor painted: a state may hold
     well over a thousand artists since the reference widened */
  .row { content-visibility: auto; contain-intrinsic-size: auto 61px; }
  .row.boxed { grid-template-columns: 20px 44px minmax(0, 1.4fr) 96px 160px 110px minmax(150px, auto); }
  .pic { display: flex; border-radius: 50%; }
  .pic:hover { opacity: .75; }
  .name:hover, .tie:hover { color: var(--role-catalog); }
  .who { display: flex; flex-direction: column; }
  .who > * { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; max-width: 100%; text-align: left; }
  .who .small { font-size: var(--size-meta); }
  .name { color: var(--ink); }
  /* familiarity in mint, as on the map's panel */
  .fam { display: inline-flex; gap: 2px; }
  .fam .s { display: block; width: 5px; height: 12px; border-radius: 2px; background: var(--veil-3); }
  .fam .on { background: var(--role-playing); }
  /* the artists it is tied to, stacked: yours ringed in yellow */
  .ties { display: flex; align-items: center; }
  .tie { flex: none; display: flex; align-items: center; justify-content: center; width: 26px; height: 26px; margin-left: -8px; padding: 0;
    border-radius: 50%; border: 2px solid var(--panel); overflow: hidden; background: linear-gradient(135deg, #232846, #3B2F74);
    font-family: var(--font-display); font-weight: 700; font-size: 11px; color: var(--ink-quiet); }
  .tie:first-child { margin-left: 0; }
  .tie.mine { border-color: var(--role-yours); }
  .tie img { display: block; width: 100%; height: 100%; object-fit: cover; }
  .more { margin-left: 6px; }
  .marks { display: flex; align-items: center; justify-content: flex-end; gap: 8px; white-space: nowrap; }
  .marks .sg-play { margin: 4px 4px 4px 6px; }
  .edit { font-size: var(--size-label); font-weight: 600; color: var(--role-yours); }
  .what { overflow: hidden; text-overflow: ellipsis; max-width: 100%; }
  .what:hover { text-decoration: underline; }
  .heart { display: flex; color: var(--role-playing); }
  .heart :global(svg path) { fill: currentColor; }
  /* a to z: a header per letter, a rail of letters on the list's right edge */
  .list { position: relative; }
  .list.railed { padding-right: 58px; }
  .az-let { display: flex; align-items: baseline; gap: 10px; padding: 18px 12px 6px; font-family: var(--font-display); font-weight: 700;
    font-size: 18px; letter-spacing: -.02em; color: var(--ink); }
  .az-let span { font-family: var(--font-text); font-weight: 400; font-size: 12px; letter-spacing: 0; color: var(--ink-faint); }
  .sg-lr-head + .az-let { padding-top: 6px; }
  .az-let + :global(.sg-lr) { border-top-color: transparent; }
  .az-track { position: absolute; right: 14px; top: 18px; bottom: 18px; width: 28px; }
  .az { position: sticky; display: flex; flex-direction: column; justify-content: space-between; align-items: center; width: 28px;
    max-height: 100%; padding: 6px 0; border-radius: 14px; background: var(--veil-2); }
  .az button { display: flex; align-items: center; justify-content: center; flex: 0 1 22px; width: 22px; min-height: 14px; border-radius: 50%;
    font-size: 11px; font-weight: 600; color: var(--ink-quiet); }
  .az button:not(.none):hover { color: var(--ink); background: var(--veil-3); }
  .az button.on { background: var(--role-playing); color: #06140F; box-shadow: 0 0 0 4px rgba(61, 242, 176, .14); }
  .az button.none { color: var(--ink-faint); opacity: .5; cursor: default; }
  /* what you changed, opened under its row */
  .change { display: flex; flex-direction: column; gap: 8px; margin: 2px 0 6px; padding: 14px 18px 16px 72px; border-radius: 12px; background: var(--veil-2); }
  .change p { margin: 0; }
  .chips { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; }
  .sg-chip.plus { background: var(--role-yours-tint); border-color: transparent; color: var(--role-yours); font-weight: 600; }
  .sg-chip.minus { text-decoration: line-through; color: var(--ink-faint); }
  /* making a patch, proposing: a glass bar that stays at the bottom */
  .bar { position: sticky; bottom: 16px; display: flex; flex-wrap: wrap; align-items: center; gap: 12px 18px; margin-top: 20px;
    padding: 14px 22px; border-radius: var(--radius-l); background: rgba(15, 18, 32, .88); border: 1px solid var(--line-strong);
    box-shadow: 0 20px 50px rgba(0, 0, 0, .5); backdrop-filter: blur(12px); }
  .bar b { font-family: var(--font-display); font-size: 18px; }
  .word { width: 320px; height: 40px; }
  @media (max-width: 1100px) {
    main { padding: 0 24px 24px; }
    .row { grid-template-columns: 44px minmax(0, 1fr) 96px 110px minmax(120px, auto); }
    .row.boxed { grid-template-columns: 20px 44px minmax(0, 1fr) 96px 110px minmax(120px, auto); }
    .row > .ties, .row.sg-lr-head > :global(.head:nth-last-child(3)) { display: none; }
  }
</style>

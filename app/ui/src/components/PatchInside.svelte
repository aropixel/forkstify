<script lang="ts">
  // A patch looked inside (0067; mockup "App-Patch-Inside"): what it
  // would change in my catalog — or changes, once applied: compared with
  // my catalog without it. Its artists, new ones first; its links by what
  // they do; apply, or take off, follow or pin, move to a newer version.
  import { onMount } from "svelte";
  import { ask, send, onPatchFetched, onPatches } from "../lib/frontier";
  import { go, names } from "../lib/route.svelte";
  import { label, patchKind } from "../lib/wording";
  import type { Inside } from "../lib/bindings/Inside";
  import type { InsideLink } from "../lib/bindings/InsideLink";
  import type { InsideArtist } from "../lib/bindings/InsideArtist";
  import type { Standing } from "../lib/bindings/Standing";
  import Gauge from "./Gauge.svelte";
  import Icon from "./Icon.svelte";
  import PatchMap from "./PatchMap.svelte";
  import { t, plural } from "../lib/i18n/index.svelte";

  let { slug, address }: { slug: string | null; address: string | null } = $props();

  let patch = $state<Inside | null>(null);
  let gone = $state(false);
  let loading = $state(true);
  let why = $state<string | null>(null);
  /** The artist whose links are shown, picked in the list. */
  let picked = $state<string | null>(null);
  let allArtists = $state(false);
  let allLinks = $state(false);
  let busy = $state(false);

  async function load() {
    const r = await ask(address ? { PatchAt: { address } } : { Patch: { slug: slug ?? "" } });
    if (typeof r === "object" && "Patch" in r) {
      patch = r.Patch;
      loading = false;
      why = null;
    } else if (typeof r === "object" && "NoPatch" in r) {
      loading = r.NoPatch.loading;
      why = r.NoPatch.why;
    } else {
      gone = true;
      loading = false;
    }
  }
  onMount(() => {
    load();
    const off = [
      onPatchFetched((at) => { if (at === address) load(); }),
      onPatches(load),
    ];
    return () => off.forEach((p) => p.then((u) => u()));
  });

  /** Applied from an address, it is asked by its slug from then on. */
  const appliedSlug = $derived(patch?.slug ?? slug ?? "");
  async function act(command: Parameters<typeof send>[0], after?: () => void) {
    busy = true;
    const done = await send(command);
    busy = false;
    if (done !== "Refused") after?.();
    // applied from an address, the page now reads the applied copy
    if (address && "ApplyPatchAt" in (command as object) && done !== "Refused") {
      go({ name: "patch", slug: appliedSlug, title: patch?.name }, true);
      return;
    }
    load();
  }
  const apply = () => act(address ? { ApplyPatchAt: { address } } : { ApplyPatch: { slug: appliedSlug } });
  const remove = () => act({ RemovePatch: { slug: appliedSlug } });
  const follow = (on: boolean) => act({ FollowPatch: { slug: appliedSlug, follow: on } });
  const update = () => act({ UpdatePatch: { slug: appliedSlug } });
  /** "Listen to it" (0073): a journey framed by the patch. */
  async function listen() {
    busy = true;
    const done = await send({ ListenToPatch: { slug: appliedSlug, address: isApplied ? null : address } });
    busy = false;
    if (done !== "Refused") go({ name: "listening" });
  }

  const isApplied = $derived(patch?.applied !== null && patch?.applied !== undefined);
  const missing = $derived(patch?.artists.filter((a) => a.standing === "NoCard") ?? []);
  /** From an address, a patch whose artists lack a card is not applied (0070). */
  const blocked = $derived(!!address && missing.length > 0);

  const order: Record<Standing, number> = { NoCard: 0, ToDiscover: 1, Excluded: 2, Added: 3 };
  const artists = $derived([...(patch?.artists ?? [])].sort((x, y) => order[x.standing] - order[y.standing] || x.name.localeCompare(y.name)));
  const ARTISTS_SHOWN = 12;
  const standingWord: Record<Standing, string> = {
    Added: "already yours",
    ToDiscover: "to discover",
    Excluded: "excluded by you",
    NoCard: "no card here",
  };

  type Group = { key: string; title: string; sign: string; cls: string; links: InsideLink[] };
  const kindOf = (l: InsideLink) => (typeof l.change === "string" ? l.change : "Strength");
  const touches = (l: InsideLink) => !picked || l.from === picked || l.to === picked;
  const groups = $derived.by((): Group[] => {
    const links = (patch?.links ?? []).filter(touches);
    const of = (k: string) => links.filter((l) => kindOf(l) === k);
    return [
      { key: "Added", title: t("links added (+)"), sign: "+", cls: "add", links: of("Added") },
      { key: "Strength", title: t("proximities changed (~)"), sign: "~", cls: "chg", links: of("Strength") },
      { key: "Removed", title: t("links removed (−)"), sign: "−", cls: "del", links: of("Removed") },
      { key: "YoursStays", title: t("yours stays"), sign: "=", cls: "mine", links: of("YoursStays") },
      { key: "Same", title: t("already in your catalog"), sign: "·", cls: "same", links: of("Same") },
      { key: "Aside", title: t("left aside: an artist has no card here"), sign: "·", cls: "aside", links: of("Aside") },
    ].filter((g) => g.links.length);
  });
  const LINKS_SHOWN = 30;
  const linksTotal = $derived(groups.reduce((n, g) => n + g.links.length, 0));
  let budget = $derived(allLinks ? Infinity : LINKS_SHOWN);

  const count = (k: string) => (patch?.links ?? []).filter((l) => kindOf(l) === k).length;

  /** The comparison as chips (Signal): the colour of each kind of change. */
  const chips = $derived.by(() => {
    if (!patch) return [];
    return [
      count("Added") && { cls: "sg-chip-playing", text: plural(count("Added"), "+ {n} link added", "+ {n} links added") },
      count("Strength") && { cls: "sg-chip-yours", text: plural(count("Strength"), "{n} proximity changed", "{n} proximities changed") },
      count("Removed") && { cls: "sg-chip-danger", text: plural(count("Removed"), "{n} link removed", "{n} links removed") },
      count("YoursStays") && { cls: "sg-chip-yours keep", text: plural(count("YoursStays"), "{n} link of yours stays", "{n} links of yours stay") },
    ].filter(Boolean) as { cls: string; text: string }[];
  });
  const standings = $derived.by(() => {
    if (!patch) return "";
    const fresh = patch.artists.filter((a) => a.standing === "ToDiscover").length;
    const mine = patch.artists.filter((a) => a.standing === "Added").length;
    return [
      fresh && plural(fresh, "{n} of its artists is still to discover for you.", "{n} of its artists are still to discover for you."),
      mine && plural(mine, "{n} is already yours.", "{n} are already yours."),
      missing.length && plural(missing.length, "{n} has no card here.", "{n} have no card here."),
    ].filter(Boolean).join(" ");
  });
  const how = (l: InsideLink) => (l.how ? label(l.how) : t("linked"));
  function openArtist(a: InsideArtist) {
    if (a.standing === "NoCard") return;
    names[a.slug] = a.name;
    go({ name: "artist", slug: a.slug });
  }
</script>

<main>
  {#if gone}
    <section class="top"><p class="meta">{t("No such patch: it is neither in your catalog nor applied.")}</p></section>
  {:else if !patch}
    <section class="top">
      {#if address}<span class="small meta mono">{address}</span>{/if}
      <p class:meta={!why} class:bad={why}>{why ?? (loading ? t("fetching the patch…") : t("reading the patch…"))}</p>
    </section>
  {:else}
    <section class="top" aria-label={patch.name}>
      <div class="words">
        <span class="sg-kick">{t("patch")} · {patchKind(patch.kind)} · {t("by {by}", { by: patch.by })} · v{patch.version}</span>
        <h1 class="sg-h1">{patch.name}</h1>
        {#if patch.address}<span class="small meta mono addr">{patch.address}</span>{/if}
        {#if patch.description}<p class="desc">{patch.description}</p>{/if}
        <div class="listen">
          <button class="sg-btn sg-btn-go" disabled={busy} onclick={listen}><Icon name="play" size={14} /> {t("listen to it")}</button>
          <span class="small meta">{isApplied
            ? t("a journey through its artists, a few others mixed in")
            : t("a journey through its artists, its links heard before you apply it")}</span>
        </div>
      </div>

      <div class="panel verdict">
        <h3>{t(isApplied ? "compared with your catalog without it" : "compared with your catalog")}</h3>
        <div class="chips">
          {#each chips as c}<span class="sg-chip {c.cls}">{c.text}</span>{:else}<span class="sg-chip">{t("changes nothing in your catalog")}</span>{/each}
        </div>
        {#if standings}<p class="small meta">{standings}</p>{/if}
        <div class="actions">
          {#if !isApplied}
            <button class="sg-btn sg-btn-main" aria-busy={busy} disabled={busy || blocked} onclick={apply}>{t("apply this patch")}</button>
            <span class="small meta grow">{blocked
              ? t("Not applicable yet: a patch from an address brings no cards, and {names} have none here.", { names: missing.map((a) => a.name).join(", ") })
              : t("It will follow its updates; you can pin a version afterwards.")}</span>
          {:else}
            <span class="sg-chip sg-chip-playing"><Icon name="check" size={12} /> {t("applied")} · v{patch.version} · {patch.applied ? t("followed") : t("pinned")}</span>
            <div class="sg-seg" role="group" aria-label={t("its updates")}>
              <button class:on={patch.applied} aria-pressed={patch.applied === true} disabled={busy} onclick={() => follow(true)}>{t("follow its updates")}</button>
              <button class:on={!patch.applied} aria-pressed={patch.applied === false} disabled={busy} onclick={() => follow(false)}>{t("pin v{n}", { n: patch.version })}</button>
            </div>
            {#if patch.newer}
              <button class="sg-btn sg-btn-s new" disabled={busy} onclick={update}>{t("move to v{n}", { n: patch.newer })}</button>
            {:else if patch.address}
              <button class="sg-btn sg-btn-s" disabled={busy} onclick={update}>{t("look for a newer version")}</button>
            {/if}
            <button class="sg-btn sg-btn-s sg-btn-danger" disabled={busy} onclick={remove}>{t("take it off")}</button>
          {/if}
        </div>
        <p class="small meta guard">{isApplied
          ? t("Its layer sits after the patches you applied before it. Your own edits win over all of them, and taking it off never touches your plays.")
          : t("Nothing enters your branches until you apply it. You can take it off whenever you want: your plays are never touched.")}</p>
      </div>
    </section>

    <div class="body">
      <section class="panel artists" aria-label={t("the artists")}>
        <div class="sub"><h2 class="sg-title">{t("the artists")}</h2>
          <span class="small meta">{t("new ones first, then a to z · pick one to see its links")}</span></div>
        <ul>
          {#each artists.slice(0, allArtists ? undefined : ARTISTS_SHOWN) as a (a.slug)}
            <li class="art sg-lr {a.standing}" class:on={picked === a.slug}>
              <button class="pickable" aria-pressed={picked === a.slug} onclick={() => (picked = picked === a.slug ? null : a.slug)}>
                <span class="sg-name aname">{a.name}</span>
                <span class="mark">{t(standingWord[a.standing])}</span>
              </button>
              {#if a.standing !== "NoCard"}
                <button class="card-l" aria-label={t("open {name}'s card", { name: a.name })} onclick={() => openArtist(a)}>{t("card")}</button>
              {/if}
            </li>
          {/each}
        </ul>
        {#if artists.length > ARTISTS_SHOWN}
          <button class="more" onclick={() => (allArtists = !allArtists)}>{allArtists ? t("show fewer") : t("show all {n} artists", { n: artists.length })}</button>
        {/if}
      </section>

      <section class="panel links" aria-label={t("the links")}>
        <div class="sub"><h2 class="sg-title">{t("the links")}</h2>
          <span class="small meta">{picked
            ? t("those of {name}", { name: patch.artists.find((a) => a.slug === picked)?.name ?? picked })
            : plural(patch.links.length, "{n} link", "{n} links")}</span>
          {#if picked}<button class="more" onclick={() => (picked = null)}>{t("all of them")}</button>{/if}
        </div>
        {#if patch.links.length}
          <PatchMap artists={patch.artists} links={patch.links} {picked} onpick={(s) => (picked = s)} />
        {/if}
        {#each groups as g (g.key)}
          {@const before = groups.slice(0, groups.indexOf(g)).reduce((n, x) => n + x.links.length, 0)}
          {#if before < budget}
            <h3 class="gh {g.cls}">{g.title}</h3>
            <ul>
              {#each g.links.slice(0, Math.max(0, budget - before)) as l (l.from + "→" + l.to)}
                <li class="link {g.cls}">
                  <span class="sign" aria-hidden="true">{g.sign}</span>
                  <span class="what">
                    <span><span class="meta">{how(l)}</span> · <b>{l.from_name} → {l.to_name}</b></span>
                    {#if l.strength !== null && kindOf(l) !== "Removed"}
                      <span class="gauges" aria-label={t("proximity {n} of 5", { n: l.strength })}>{#if typeof l.change === "object"}<Gauge value={l.change.Strength.was} kind="cat" /> <span class="meta">{t("to")}</span> {/if}<Gauge value={l.strength} kind={typeof l.change === "object" ? "mine" : "cat"} /></span>
                    {/if}
                    {#if kindOf(l) === "YoursStays"}<span class="small meta">{t("you wrote this link yourself: the patch cannot change it")}</span>{/if}
                    {#if l.why.length}<span class="small meta">{l.why.join(" · ")}</span>{/if}
                  </span>
                </li>
              {/each}
            </ul>
          {/if}
        {/each}
        {#if !groups.length}<p class="meta">{t("No link here.")}</p>{/if}
        {#if linksTotal > LINKS_SHOWN}
          <button class="more" onclick={() => (allLinks = !allLinks)}>{allLinks ? t("show fewer links") : plural(linksTotal - LINKS_SHOWN, "and {n} more link", "and {n} more links")}</button>
        {/if}
      </section>
    </div>
  {/if}
</main>

<style>
  main { flex-grow: 1; display: flex; flex-direction: column; gap: 24px; padding: 0 48px 48px; }
  .top { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 20px; align-items: end; padding-top: 8px; }
  .words { display: flex; flex-direction: column; gap: 12px; min-width: 0; }
  .addr { overflow-wrap: anywhere; }
  h2 { margin: 0; }
  h3 { margin: 0; font-family: var(--font-display); font-weight: 600; font-size: var(--size-text); color: var(--ink); }
  .meta { color: var(--ink-quiet); }
  .desc { margin: 0; max-width: 68ch; line-height: 1.5; color: var(--ink); }
  .bad { color: var(--role-danger); }
  .panel { padding: 22px; border-radius: var(--radius-l); background: var(--veil-1); border: 1px solid var(--line); min-width: 0; }
  .verdict { display: flex; flex-direction: column; gap: 12px; }
  .verdict p { margin: 0; }
  .chips { display: flex; flex-wrap: wrap; gap: 8px; }
  .keep { border: 1px dashed var(--role-yours); }
  .actions { display: flex; flex-wrap: wrap; align-items: center; gap: 10px 14px; padding-top: 4px; }
  .grow { flex: 1 1 200px; }
  .sg-btn.new { border-color: var(--role-yours); color: var(--role-yours); }
  .sg-btn:disabled, .sg-seg button:disabled { opacity: .45; cursor: default; }
  .guard { padding-top: 2px; }
  /* the artists beside the links, as on the board */
  .body { display: grid; grid-template-columns: 400px minmax(0, 1fr); gap: 20px; align-items: start; }
  .artists { padding: 20px; display: flex; flex-direction: column; }
  .links { padding: 28px; display: flex; flex-direction: column; gap: 6px; }
  .sub { display: flex; flex-wrap: wrap; align-items: baseline; gap: 6px 14px; padding-bottom: 14px; }
  ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; }
  .art { grid-template-columns: minmax(0, 1fr) auto; padding: 10px 12px; }
  .art.on { background: var(--role-branch-tint); box-shadow: inset 0 0 0 1px rgba(167, 139, 255, .4); }
  .pickable { min-width: 0; display: flex; flex-direction: column; align-items: flex-start; text-align: left; }
  .aname { color: var(--ink); }
  .mark { font-size: var(--size-label); color: var(--ink-faint); }
  .ToDiscover .mark { color: var(--role-playing); font-weight: 600; }
  .NoCard .mark { color: var(--role-danger); }
  .card-l, .more { font-size: var(--size-meta); color: var(--role-catalog); text-decoration: underline; text-underline-offset: 3px; }
  .card-l:hover, .more:hover { color: var(--ink); }
  .more { align-self: flex-start; margin-top: 12px; }
  .gh { margin: 18px 0 6px; font-size: var(--size-meta); }
  .link { display: flex; gap: 12px; padding: 8px 12px; border-radius: 12px; }
  .link + .link { border-top: 1px solid var(--line); }
  .link:hover { background: var(--veil-2); }
  .sign { flex: none; width: 2ch; font-family: var(--font-display); font-weight: 700; }
  .what { display: flex; flex-direction: column; gap: 4px; min-width: 0; }
  .what b { font-weight: 600; color: var(--ink); }
  .gauges { display: inline-flex; align-items: center; gap: 6px; font-size: var(--size-label); }
  .add .sign, .gh.add { color: var(--role-playing); }
  .chg .sign, .gh.chg { color: var(--role-yours); }
  .del .sign, .gh.del { color: var(--role-danger); }
  .mine .sign, .gh.mine { color: var(--role-yours); }
  .same .sign, .aside .sign, .gh.same, .gh.aside { color: var(--ink-quiet); }
  @media (max-width: 1100px) {
    main { padding: 0 24px 24px; }
    .top, .body { grid-template-columns: minmax(0, 1fr); }
  }
  .listen { display: flex; flex-wrap: wrap; align-items: center; gap: 10px 14px; margin-top: 18px; }
</style>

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
  const summary = $derived.by(() => {
    if (!patch) return "";
    const parts: string[] = [];
    const fresh = patch.artists.filter((a) => a.standing === "ToDiscover").length;
    const mine = patch.artists.filter((a) => a.standing === "Added").length;
    if (count("Added")) parts.push(plural(count("Added"), "adds {n} link", "adds {n} links"));
    if (count("Strength")) parts.push(plural(count("Strength"), "changes {n} proximity", "changes {n} proximities"));
    if (count("Removed")) parts.push(plural(count("Removed"), "removes {n} link", "removes {n} links"));
    if (count("YoursStays")) parts.push(plural(count("YoursStays"), "leaves {n} link of yours as you wrote it", "leaves {n} links of yours as you wrote them"));
    if (!parts.length) parts.push(t("changes nothing in your catalog"));
    let line = `${t(isApplied ? "Compared with your catalog without it, it" : "Compared with your catalog, it")} ${parts.join(", ")}.`;
    if (fresh) line += ` ${plural(fresh, "{n} of its artists is still to discover for you.", "{n} of its artists are still to discover for you.")}`;
    if (mine) line += ` ${plural(mine, "{n} is already yours.", "{n} are already yours.")}`;
    if (missing.length) line += ` ${plural(missing.length, "{n} has no card here.", "{n} have no card here.")}`;
    return line;
  });

  const bar = (n: number | null) => (n === null ? "" : "█".repeat(n) + "░".repeat(5 - n));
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
      <span class="small meta">{t("patch")} · {patchKind(patch.kind)} · {t("by {by}", { by: patch.by })}</span>
      <h1 class="mono">{patch.name}</h1>
      <span class="small meta">v{patch.version}{#if patch.address} · <span class="mono">{patch.address}</span>{/if}</span>
      {#if patch.description}<p class="desc">{patch.description}</p>{/if}
      <p class="summary">{summary}</p>

      <div class="actions">
        {#if !isApplied}
          <button class="btn go" disabled={busy || blocked} onclick={apply}>{t("apply this patch")}</button>
          <span class="small meta">{blocked
            ? t("Not applicable yet: a patch from an address brings no cards, and {names} have none here.", { names: missing.map((a) => a.name).join(", ") })
            : t("It will follow its updates; you can pin a version afterwards.")}</span>
        {:else}
          <span class="done">✓ {t("applied")} · v{patch.version} · {patch.applied ? t("followed") : t("pinned")}</span>
          <div class="group" role="group" aria-label={t("its updates")}>
            <button class="btn s" class:on={patch.applied} aria-pressed={patch.applied === true} disabled={busy} onclick={() => follow(true)}>{t("follow its updates")}</button>
            <button class="btn s" class:on={!patch.applied} aria-pressed={patch.applied === false} disabled={busy} onclick={() => follow(false)}>{t("pin v{n}", { n: patch.version })}</button>
          </div>
          {#if patch.newer}
            <button class="btn s new" disabled={busy} onclick={update}>{t("move to v{n}", { n: patch.newer })}</button>
          {:else if patch.address}
            <button class="btn s" disabled={busy} onclick={update}>{t("look for a newer version")}</button>
          {/if}
          <button class="btn s quiet" disabled={busy} onclick={remove}>{t("take it off")}</button>
        {/if}
      </div>
      <p class="small meta guard">{isApplied
        ? t("Its layer sits after the patches you applied before it. Your own edits win over all of them, and taking it off never touches your plays.")
        : t("Nothing enters your branches until you apply it. You can take it off whenever you want: your plays are never touched.")}</p>
    </section>

    <div class="body">
      <section class="panel artists" aria-label={t("the artists")}>
        <div class="sub"><h2>{t("the artists")}</h2>
          <span class="small meta">{t("new ones first, then a to z · pick one to see its links")}</span></div>
        <ul>
          {#each artists.slice(0, allArtists ? undefined : ARTISTS_SHOWN) as a (a.slug)}
            <li class="art {a.standing}" class:on={picked === a.slug}>
              <button class="pickable" aria-pressed={picked === a.slug} onclick={() => (picked = picked === a.slug ? null : a.slug)}>
                <span class="mono aname">{a.name}</span>
                <span class="small mark">{t(standingWord[a.standing])}</span>
              </button>
              {#if a.standing !== "NoCard"}
                <button class="small card-l" aria-label={t("open {name}'s card", { name: a.name })} onclick={() => openArtist(a)}>{t("card")}</button>
              {/if}
            </li>
          {/each}
        </ul>
        {#if artists.length > ARTISTS_SHOWN}
          <button class="small more" onclick={() => (allArtists = !allArtists)}>{allArtists ? t("show fewer") : t("show all {n} artists", { n: artists.length })}</button>
        {/if}
      </section>

      <section class="panel links" aria-label={t("the links")}>
        <div class="sub"><h2>{t("the links")}</h2>
          <span class="small meta">{picked
            ? t("those of {name}", { name: patch.artists.find((a) => a.slug === picked)?.name ?? picked })
            : plural(patch.links.length, "{n} link", "{n} links")}</span>
          {#if picked}<button class="small more" onclick={() => (picked = null)}>{t("all of them")}</button>{/if}
        </div>
        {#if patch.links.length}
          <PatchMap artists={patch.artists} links={patch.links} {picked} onpick={(s) => (picked = s)} />
        {/if}
        {#each groups as g (g.key)}
          {@const before = groups.slice(0, groups.indexOf(g)).reduce((n, x) => n + x.links.length, 0)}
          {#if before < budget}
            <h3 class="small {g.cls}">{g.title}</h3>
            <ul>
              {#each g.links.slice(0, Math.max(0, budget - before)) as l (l.from + "→" + l.to)}
                <li class="link {g.cls}">
                  <span class="mono sign" aria-hidden="true">{g.sign}</span>
                  <span class="what">
                    <span>{how(l)} · <span class="mono">{l.from_name} → {l.to_name}</span></span>
                    {#if l.strength !== null && kindOf(l) !== "Removed"}
                      <span class="mono bar" aria-label={t("proximity {n} of 5", { n: l.strength })}>{#if typeof l.change === "object"}{bar(l.change.Strength.was)} {t("to")} {/if}{bar(l.strength)}</span>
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
          <button class="small more" onclick={() => (allLinks = !allLinks)}>{allLinks ? t("show fewer links") : plural(linksTotal - LINKS_SHOWN, "and {n} more link", "and {n} more links")}</button>
        {/if}
      </section>
    </div>
  {/if}
</main>

<style>
  main { flex-grow: 1; display: flex; flex-direction: column; }
  .top { display: flex; flex-direction: column; gap: var(--space-3); padding: var(--space-9); }
  h1 { margin: 0; font-size: var(--text-2xl); line-height: var(--leading-tight); color: var(--text-bright); }
  h2 { margin: 0; font-size: var(--text-lg); color: var(--text-bright); }
  h3 { margin: var(--space-6) 0 var(--space-3); font-weight: 700; }
  .desc { margin: var(--space-3) 0 0; max-width: 72ch; line-height: 1.5; color: var(--text-bright); }
  .summary { margin: var(--space-3) 0 0; max-width: 72ch; line-height: 1.5; }
  .bad { color: var(--role-danger); }
  .actions { margin-top: var(--space-6); display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-6); }
  .guard { margin: var(--space-3) 0 0; max-width: 72ch; }
  .btn.go { border: 2px solid var(--role-playing); font-weight: 700; color: var(--text-bright); }
  .btn.s { min-height: 32px; padding: 0 var(--space-5); font-size: var(--text-term); }
  .btn.on { border-color: var(--role-catalog); background: var(--surface-raised); font-weight: 700; }
  .btn.new { border-color: var(--role-edit); color: var(--role-edit); }
  .btn.quiet { color: var(--text-meta); }
  .btn:disabled { opacity: .4; cursor: default; }
  .group { display: flex; gap: var(--space-3); }
  .done { color: var(--role-playing); font-weight: 700; }
  .body { flex-grow: 1; display: grid; grid-template-columns: minmax(260px, 1fr) minmax(0, 2fr); border-top: var(--border-panel);
    background: var(--surface-panel); }
  .panel { padding: var(--space-9); display: flex; flex-direction: column; gap: var(--space-3); min-width: 0; }
  .artists { border-right: var(--border-panel); }
  .sub { display: flex; flex-wrap: wrap; align-items: baseline; gap: var(--space-3) var(--space-6); margin-bottom: var(--space-5); }
  ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; }
  .art { display: flex; align-items: center; gap: var(--space-5); border-bottom: 1px solid var(--rule-color); }
  .art.on { box-shadow: inset 3px 0 0 var(--role-branch); padding-left: var(--space-5); }
  .pickable { flex-grow: 1; min-width: 0; display: flex; flex-direction: column; align-items: flex-start; padding: var(--space-3) 0; text-align: left; }
  .pickable:hover { opacity: .6; }
  .aname { color: var(--text-bright); font-weight: 700; }
  .ToDiscover .mark { color: var(--role-playing); }
  .NoCard .mark { color: var(--role-danger); }
  .Excluded .mark, .Added .mark { color: var(--text-meta); }
  .card-l { color: var(--role-catalog); text-decoration: underline; }
  .card-l:hover, .more:hover { opacity: .5; }
  .more { align-self: flex-start; margin-top: var(--space-5); color: var(--role-catalog); text-decoration: underline; }
  .link { display: flex; gap: var(--space-5); padding: var(--space-3) 0; border-bottom: 1px solid var(--rule-color); }
  .sign { flex: none; width: 2ch; font-weight: 700; }
  .what { display: flex; flex-direction: column; min-width: 0; }
  .bar { color: var(--role-catalog); letter-spacing: 1px; }
  .add .sign, h3.add { color: var(--role-playing); }
  .chg .sign, h3.chg { color: var(--role-edit); }
  .del .sign, h3.del { color: var(--role-danger); }
  .mine .sign, h3.mine { color: var(--role-branch); }
  .same, .aside, h3.same, h3.aside { color: var(--text-meta); }
  @media (max-width: 900px) { .body { grid-template-columns: 1fr; } .artists { border-right: 0; border-bottom: var(--border-panel); } }
</style>

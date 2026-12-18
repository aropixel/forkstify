<script lang="ts">
  // A patch made from my catalog (0071): the ticked artists, the links
  // between them as I have them — each untickable —, a name, a kind, a
  // sentence or two, and its author; written in the catalog's `patches/`.
  // A card only here is flagged: it goes with the patch when proposed.
  import { onMount } from "svelte";
  import { ask, send, profileName } from "../lib/frontier";
  import { go } from "../lib/route.svelte";
  import { label, patchKind } from "../lib/wording";
  import { making, stopMaking } from "../lib/making.svelte";
  import type { Draft } from "../lib/bindings/Draft";
  import type { DraftLink } from "../lib/bindings/DraftLink";
  import { t, plural } from "../lib/i18n/index.svelte";

  const KINDS = ["label", "scene", "era", "family-tree", "style"];
  let draft = $state<Draft | null>(null);
  let name = $state(making.made?.name ?? "");
  let kind = $state(making.made?.kind ?? "scene");
  let description = $state(making.made?.description ?? "");
  let by = $state(making.made?.by ?? "");
  /** The links left out, by pair. */
  let out = $state<string[]>([]);
  let writing = $state(false);

  const pair = (l: { from: string; to: string }) => [l.from, l.to].sort().join("\n");
  onMount(() => {
    if (!making.on || making.slugs.length < 2) { go({ name: "catalog" }, true); return; }
    if (!by) profileName().then((p) => { if (!by) by = p; });
    ask({ PatchDraft: { slugs: making.slugs } }).then((r) => { if (typeof r === "object" && "PatchDraft" in r) draft = r.PatchDraft; });
  });

  const inside = $derived(new Set((draft?.artists ?? []).filter((a) => !a.no_mbid).map((a) => a.slug)));
  const usable = (l: DraftLink) => inside.has(l.from) && inside.has(l.to);
  const kept = $derived((draft?.links ?? []).filter((l) => usable(l) && !out.includes(pair(l))));
  const toggle = (l: DraftLink) => (out = out.includes(pair(l)) ? out.filter((p) => p !== pair(l)) : [...out, pair(l)]);
  type Group = { key: string; title: string; links: DraftLink[] };
  const groups = $derived.by((): Group[] => {
    const links = (draft?.links ?? []).filter(usable);
    const patches = [...new Set(links.flatMap((l) => (typeof l.source === "object" ? [l.source.Patch] : [])))];
    return [
      { key: "cards", title: t("the catalog's links"), links: links.filter((l) => l.source === "Cards") },
      { key: "mine", title: t("your links"), links: links.filter((l) => l.source === "Mine" && !l.removed) },
      ...patches.map((p) => ({ key: `patch:${p}`, title: t("from the patch {name}", { name: p }), links: links.filter((l) => typeof l.source === "object" && l.source.Patch === p) })),
      { key: "removed", title: t("links you took away — they go in as removed"), links: links.filter((l) => l.removed) },
    ].filter((g) => g.links.length);
  });
  const onlyHere = $derived((draft?.artists ?? []).filter((a) => a.only_here && !a.no_mbid));
  const noMbid = $derived((draft?.artists ?? []).filter((a) => a.no_mbid));
  const ready = $derived(!!name.trim() && !!description.trim() && !!by.trim() && inside.size >= 2 && !writing);
  const bar = (n: number | null) => (n === null ? "" : "█".repeat(n) + "░".repeat(5 - n));

  async function write() {
    writing = true;
    const leftOut: [string, string][] = (draft?.links ?? []).filter((l) => out.includes(pair(l))).map((l) => [l.from, l.to]);
    const done = await send({
      MakePatch: {
        slug: making.slug,
        made: { name: name.trim(), kind, by: by.trim(), description: description.trim() },
        artists: making.slugs,
        left_out: leftOut,
      },
    });
    writing = false;
    if (done === "Refused") return;
    const r = await ask("Patches");
    const made = typeof r === "object" && "Patches" in r ? r.Patches.made.find((p) => p.name === name.trim()) : undefined;
    stopMaking();
    if (made) go({ name: "patch", slug: made.slug, title: made.name }, true);
    else go({ name: "patches" }, true);
  }
</script>

<main>
  <section class="top" aria-label={t("the new patch")}>
    <span class="small meta">{making.slug ? t("a new version of a patch made here") : t("a patch made from my catalog")}</span>
    <h1 class="mono">{name.trim() || t("the new patch")}</h1>
    <p class="lead">{t("What it carries is your view of these artists: the links between them as you have them. Nobody receives it: people apply it if they choose to. Your plays, your likes and what came from Spotify never go in.")}</p>
    <form class="form" onsubmit={(e) => { e.preventDefault(); if (ready) write(); }}>
      <label class="field"><span class="small meta">{t("name")}</span>
        <input class="in" type="text" bind:value={name} placeholder={t("Bordeaux, the nineties")} /></label>
      <label class="field"><span class="small meta">{t("kind")}</span>
        <select class="in" bind:value={kind}>{#each KINDS as k}<option value={k}>{patchKind(k)}</option>{/each}</select></label>
      <label class="field"><span class="small meta">{t("by")}</span><input class="in" type="text" bind:value={by} /></label>
      <label class="field wide"><span class="small meta">{t("one or two sentences, in your own words")}</span>
        <textarea class="in" rows="2" bind:value={description}></textarea></label>
      <div class="go">
        <button class="btn primary" type="submit" disabled={!ready}>{writing ? t("writing…") : making.slug ? t("write the new version") : t("write the patch")}</button>
        <button class="btn" type="button" onclick={() => go({ name: "catalog" })}>{t("back to the artists")}</button>
        <span class="small meta">{draft ? `${plural(inside.size, "{n} artist", "{n} artists")} · ${plural(kept.length, "{n} link", "{n} links")} · ${t("in the catalog's patches/ folder")}` : t("reading your catalog…")}</span>
      </div>
    </form>
  </section>

  {#if draft}
    <div class="body">
      <section class="panel" aria-label={t("the artists")}>
        <h2>{t("the artists")}</h2>
        {#if onlyHere.length}
          <p class="small flag">{t("Their card is only here — the patch is written all the same, and they go with it when you propose it to the shared catalog. Elsewhere, it is refused until they have one: {names}.", { names: onlyHere.map((a) => a.name).join(", ") })}</p>
        {/if}
        {#if noMbid.length}
          <p class="small bad">{t("No MusicBrainz id on their card: they stay out — {names}.", { names: noMbid.map((a) => a.name).join(", ") })}</p>
        {/if}
        <ul>
          {#each draft.artists as a (a.slug)}
            <li class="art" class:out={a.no_mbid}>
              <span class="mono aname">{a.name}</span>
              {#if a.no_mbid}<span class="small bad">{t("no MusicBrainz id")}</span>{:else if a.only_here}<span class="small flag">{t("its card is only here")}</span>{/if}
            </li>
          {/each}
        </ul>
      </section>
      <section class="panel links" aria-label={t("the links")}>
        <h2>{t("the links")} <span class="small meta">{t("untick what should not go")}</span></h2>
        {#each groups as g (g.key)}
          <h3 class="small">{g.title} — {g.links.length}</h3>
          <ul>
            {#each g.links as l (pair(l))}
              <li class="link" class:off={out.includes(pair(l))}>
                <input type="checkbox" class="box" checked={!out.includes(pair(l))} onchange={() => toggle(l)}
                  aria-label={t("put {from} → {to} in the patch", { from: l.from_name, to: l.to_name })} />
                <span class="what">
                  <span>{l.removed ? t("removed") : l.how ? label(l.how) : t("linked")} · <span class="mono">{l.from_name} → {l.to_name}</span>{#if l.strength !== null} <span class="mono bar">{bar(l.strength)}</span>{/if}</span>
                  {#if l.why.length}<span class="small meta">{l.why.join(" · ")}</span>{/if}
                </span>
              </li>
            {/each}
          </ul>
        {/each}
        {#if !groups.length}<p class="meta">{t("No link between these artists yet: the patch would only list them.")}</p>{/if}
      </section>
    </div>
  {/if}
</main>

<style>
  main { flex-grow: 1; display: flex; flex-direction: column; }
  .top { display: flex; flex-direction: column; gap: var(--space-3); padding: var(--space-9); }
  h1 { margin: 0; font-size: var(--text-2xl); line-height: var(--leading-tight); color: var(--text-bright); }
  h2 { margin: 0 0 var(--space-5); font-size: var(--text-lg); color: var(--text-bright); }
  h3 { margin: var(--space-6) 0 var(--space-3); font-weight: 700; color: var(--text-meta); }
  .lead { margin: 0; max-width: 72ch; line-height: 1.5; }
  .form { margin-top: var(--space-6); display: flex; flex-wrap: wrap; gap: var(--space-6) var(--space-8); align-items: flex-end; }
  .field { display: flex; flex-direction: column; gap: var(--space-2); }
  .field.wide { flex-basis: 100%; max-width: 72ch; }
  .in { min-width: 220px; min-height: 32px; box-sizing: border-box; padding: var(--space-2) var(--space-5); background: var(--surface-panel);
    color: var(--text-bright); border: 1px solid var(--text-dim); border-radius: 6px; font: inherit; }
  textarea.in { resize: vertical; }
  .in:disabled { opacity: .6; }
  .go { flex-basis: 100%; display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-6); }
  .primary { background: var(--role-edit); border-color: var(--role-edit); color: var(--text-on-accent); font-weight: 700; }
  .primary:disabled { opacity: .4; cursor: default; }
  .body { flex-grow: 1; display: grid; grid-template-columns: minmax(240px, 1fr) minmax(0, 2fr); border-top: var(--border-panel); background: var(--surface-panel); }
  .panel { padding: var(--space-9); min-width: 0; }
  .panel:first-child { border-right: var(--border-panel); }
  ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; }
  .art { display: flex; flex-direction: column; padding: var(--space-3) 0; border-bottom: 1px solid var(--rule-color); }
  .art.out { opacity: .5; }
  .aname { font-weight: 700; color: var(--text-bright); }
  .flag { color: var(--role-edit); }
  .bad { color: var(--role-danger); }
  p.flag, p.bad { margin: 0 0 var(--space-5); max-width: 60ch; line-height: 1.5; }
  .link { display: flex; align-items: flex-start; gap: var(--space-5); padding: var(--space-3) 0; border-bottom: 1px solid var(--rule-color); }
  .link.off .what { opacity: .4; text-decoration: line-through; }
  .what { display: flex; flex-direction: column; min-width: 0; }
  .bar { color: var(--role-catalog); letter-spacing: 1px; }
  .box { appearance: none; -webkit-appearance: none; margin: 3px 0 0; flex: none; width: 18px; height: 18px; box-sizing: border-box;
    border: 2px solid var(--text-dim); border-radius: 4px; display: grid; place-content: center; cursor: pointer; }
  .box::before { content: ""; width: 9px; height: 5px; box-sizing: border-box; border: solid var(--text-on-accent);
    border-width: 0 0 2px 2px; transform: translateY(-1px) rotate(-45deg); visibility: hidden; }
  .box:checked { background: var(--role-edit); border-color: var(--role-edit); }
  .box:checked::before { visibility: visible; }
  @media (max-width: 900px) { .body { grid-template-columns: 1fr; } .panel:first-child { border-right: 0; border-bottom: var(--border-panel); } }
</style>

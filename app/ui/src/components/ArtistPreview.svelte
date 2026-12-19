<script lang="ts">
  // An artist without a card, before it is kept (Joel, 2026-12-04): its
  // card drafted as it would be written — nothing written yet —, its
  // tracks to put in the queue and listen to, who in the catalog points
  // at it; then keep the card, keep it and start a journey from it, or
  // say "not interested" (never offered, never played — undone here).
  import { onMount } from "svelte";
  import { ask, onCardReady, onDiscography, queueTrack, searchWeb, send } from "../lib/frontier";
  import { go } from "../lib/route.svelte";
  import { label } from "../lib/wording";
  import type { Preview } from "../lib/bindings/Preview";
  import Cover from "./Cover.svelte";
  import Gauge from "./Gauge.svelte";
  import Icon from "./Icon.svelte";
  import IdsEditor from "./IdsEditor.svelte";
  import { t } from "../lib/i18n/index.svelte";

  let { slug, hint = null, onkept }: { slug: string; hint?: string | null; onkept: () => void } = $props();
  let p = $state<Preview | null>(null);
  let keeping = $state<"card" | "journey" | null>(null);

  function load() {
    ask({ Preview: { slug } }).then((r) => {
      if (typeof r === "object" && "Preview" in r) p = r.Preview;
      // a card exists after all: the card page takes over
      else onkept();
    });
  }
  const draft = () => send({ Preview: { slug, name: hint, mbid: null, spotify: null } }).then(load);
  /** "Wrong artist?": drafted again from the ids pasted. */
  let identity = $state(false);
  async function redraft(ids: { musicbrainz: string | null; spotify: string | null }) {
    identity = false;
    await send({ Preview: { slug, name: hint ?? p?.name ?? null, mbid: ids.musicbrainz, spotify: ids.spotify } });
    load();
  }

  // MusicBrainz did not answer for the releases: drafted again, from the
  // same ids, since a draft already made is kept otherwise
  const missed = $derived(!!p?.ready && !!p.mbid && p.caveats.some((c) => c.startsWith("no discography")));

  onMount(() => {
    draft();
    const offs = [
      onDiscography((s) => s === slug && load()),
      // the card is written: what was meant for it is the app's (a journey
      // goes to listening); the card itself shows here
      onCardReady((c) => { if (c.slug === slug && c.go !== "listening") onkept(); }),
    ];
    return () => offs.forEach((o) => o.then((u) => u()));
  });

  async function keep(start: boolean) {
    keeping = start ? "journey" : "card";
    if ((await send({ KeepPreview: { slug, start } })) === "Refused") keeping = null;
  }
  async function interested(yes: boolean) {
    await send({ Artist: { aim: { Card: { slug, name: p!.name } }, gesture: yes ? "Include" : "Exclude" } });
    load();
  }
  const kindOf = (kind: string) => (kind === "audience" ? "aud" : "cat");
  const facts = $derived(p ? [p.origin, p.begin?.slice(0, 4)].filter(Boolean).join(" · ") : "");
</script>

{#if p}
  <main>
    <section class="card">
      <div class="who">
        <span class="banner">{t("not in your catalog yet — nothing is written until you keep it")}</span>
        <h1 class="sg-h1">{p.name}</h1>
        {#if facts}<span class="meta">{facts}</span>{/if}
        {#if p.tags.length}<div class="tags">{#each p.tags as tag}<span class="sg-chip">{tag}</span>{/each}</div>{/if}
        {#if p.description}<p class="desc">{p.description}</p>{/if}
        {#if p.drafting}<p class="meta">{t("drafting its card — MusicBrainz takes a few seconds…")}</p>{/if}
        {#if p.failed}<p class="meta">{t("its card could not be drafted:")} {p.failed} <button class="link" onclick={draft}>{t("try again")}</button></p>{/if}
        <div class="acts">
          {#if p.excluded}
            <span class="meta">{t("excluded: out of your forkstify — never offered, never played.")}</span>
            <button class="sg-btn" onclick={() => interested(true)}>{t("include again")}</button>
          {:else}
            <button class="sg-btn sg-btn-main" aria-busy={keeping === "card"} disabled={!p.ready || keeping !== null} onclick={() => keep(false)}>
              {keeping === "card" ? t("writing its card…") : t("keep this card")}</button>
            <button class="sg-btn" disabled={!p.ready || keeping !== null} title={t("keeps the card: a journey starts from a card")}
              aria-busy={keeping === "journey"} onclick={() => keep(true)}><Icon name="go" size={16} /> {keeping === "journey" ? t("writing its card…") : t("keep it and start a journey")}</button>
            <button class="sg-btn sg-btn-danger" disabled={keeping !== null} title={t("out of your forkstify: never offered as a gap or a suggestion, never played")} onclick={() => interested(false)}>{t("exclude")}</button>
          {/if}
          <button class="sg-btn sg-btn-s sg-btn-quiet" title={t("search them on the web")} onclick={() => searchWeb(p!.name)}>{t("web")}</button>
        </div>
        <span class="small meta ids">{p.ready && !p.spotify ? t("no Spotify id found: its albums will not be matched · ") : ""}<button class="idl"
          title={t("paste its MusicBrainz or Spotify link")} disabled={p.drafting} onclick={() => (identity = true)}>{t("wrong artist, or none? paste its links")}</button></span>
      </div>

      <div class="tops panel">
        <div class="head"><h2 class="sg-title">{t("top tracks")}</h2><span class="small meta">{t("listen before keeping: they go in the queue")}</span></div>
        {#each p.tops as tr}
          <div class="row sg-lr">
            <Cover url={tr.cover} name={tr.album ?? tr.title} size={44} alt="" />
            <div class="what"><span class="sg-name t">{tr.title}</span>{#if tr.album}<span class="small meta">{tr.album}</span>{/if}</div>
            <button class="sg-ico sg-ico-s ico" title={t("play it next")} aria-label={t("play {title} next", { title: tr.title })}
              onclick={() => queueTrack({ slug, artist: p!.name, title: tr.title, uri: tr.uri }, true)}><Icon name="next_up" size={18} /></button>
            <button class="sg-ico sg-ico-s ico" title={t("add it to the queue")} aria-label={t("add {title} to the queue", { title: tr.title })}
              onclick={() => queueTrack({ slug, artist: p!.name, title: tr.title, uri: tr.uri }, false)}><Icon name="queue" size={18} /></button>
          </div>
        {:else}
          <span class="small meta">{p.ready ? t("none found") : "…"}</span>
        {/each}
      </div>
    </section>

    <section class="rest">
      <div class="col panel">
        <div class="head"><h2 class="sg-title">{t("who points at it")}</h2><span class="small meta">{t("in your catalog")}</span></div>
        {#each p.pointed as ptr}
          <div class="line">
            <button class="to" onclick={() => go({ name: "artist", slug: ptr.slug })}>{ptr.name}</button>
            <span class="accent">→</span> <span class="kind {kindOf(ptr.kind)}">{label(ptr.kind)}</span>
            <span class="grow"></span><Gauge value={ptr.proximity} kind={kindOf(ptr.kind)} />
          </div>
          {#if ptr.note}<span class="small meta note">{ptr.note}</span>{/if}
        {:else}
          <span class="small meta">{t("no card points at it")}</span>
        {/each}
        {#if p.links.length}
          <div class="head"><h3>{t("its links")}</h3><span class="small meta">{t("as its card would carry them")}</span></div>
          {#each p.links as link}
            <div class="line">
              <span class="kind {kindOf(link.kind)}">{label(link.kind)}</span> <span class="accent">→</span>
              <button class="to" class:dim={!link.carded} onclick={() => go({ name: "artist", slug: link.to })}>{link.name}</button>
              <span class="grow"></span><Gauge value={link.proximity} kind={kindOf(link.kind)} />
            </div>
          {/each}
        {/if}
      </div>
      <div class="col panel">
        <div class="head"><h2 class="sg-title">{t("releases")}</h2><span class="small meta">{t("as MusicBrainz has them")}</span></div>
        {#each p.releases as r}
          <div class="line"><span class="meta year">{r.year ?? "—"}</span><span class="bright">{r.title}</span><span class="small meta">{r.kind}</span></div>
        {:else}
          <span class="small meta">{p.ready ? t("none known") : "…"}</span>
        {/each}
        {#if p.caveats.length}<p class="small meta">{p.caveats.join(" · ")}</p>{/if}
        {#if missed}<button class="sg-btn sg-btn-s again" onclick={() => redraft({ musicbrainz: p!.mbid, spotify: p!.spotify })}>{t("ask MusicBrainz again")}</button>{/if}
      </div>
    </section>
  </main>
  {#if identity}
    <IdsEditor name={p.name} mbid={p.mbid} spotify={p.spotify} oncancel={() => (identity = false)} onsubmit={redraft}
      consequence={t("its card is drafted again from them — still nothing written")} />
  {/if}
{:else}
  <p class="pad meta">…</p>
{/if}

<style>
  main { display: flex; flex-direction: column; gap: 28px; padding: 0 48px 48px; }
  .again { align-self: flex-start; margin-top: 10px; }
  .pad { padding: 24px 48px; margin: 0; }
  .card { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 20px; align-items: start; padding-top: 8px; }
  .who { min-width: 0; display: flex; flex-direction: column; gap: 14px; }
  /* not kept yet: said on a dashed yellow pill, nothing written */
  .banner { align-self: flex-start; display: inline-flex; align-items: center; height: 28px; padding: 0 14px; border-radius: var(--radius-pill);
    border: 1px dashed var(--role-yours); font-size: var(--size-label); font-weight: 600; color: var(--role-yours); }
  .meta { color: var(--ink-quiet); }
  .bright { color: var(--ink); }
  .tags { display: flex; flex-wrap: wrap; gap: 8px; }
  .desc { margin: 0; max-width: 68ch; color: var(--ink); }
  .acts { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; padding-top: 8px; }
  .ids { font-size: var(--size-meta); }
  .panel { padding: 28px; border-radius: var(--radius-l); background: var(--veil-1); border: 1px solid var(--line); min-width: 0; }
  .tops { padding: 20px; display: flex; flex-direction: column; }
  .head { display: flex; flex-wrap: wrap; align-items: baseline; gap: 6px 14px; padding-bottom: 14px; }
  .col .head:not(:first-child) { padding-top: 18px; }
  h2 { margin: 0; }
  h3 { margin: 0; font-family: var(--font-display); font-weight: 600; font-size: var(--size-name); color: var(--ink); }
  .row { grid-template-columns: 44px minmax(0, 1fr) auto auto; gap: 0 6px; }
  .what { min-width: 0; display: flex; flex-direction: column; margin-left: 10px; }
  .what > * { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .t { color: var(--ink); }
  .ico { color: var(--ink-quiet); }
  .ico:hover { color: var(--ink); }
  .rest { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 20px; align-items: start; }
  .col { display: flex; flex-direction: column; gap: 6px; }
  .line { display: flex; align-items: center; gap: 10px; min-height: 32px; }
  .grow { flex-grow: 1; }
  .to { font-family: var(--font-display); font-weight: 600; color: var(--ink); }
  .to.dim { color: var(--ink-quiet); font-weight: 400; }
  .to:hover { color: var(--role-catalog); }
  .accent { color: var(--role-branch); }
  .kind { font-size: var(--size-label); font-weight: 600; }
  .kind.cat { color: var(--role-catalog); }
  .kind.aud { color: var(--ink-quiet); }
  .note { padding-left: 2ch; }
  .year { width: 4ch; font-size: var(--size-meta); font-variant-numeric: tabular-nums; }
  .link, .idl { color: var(--role-catalog); text-decoration: underline; text-underline-offset: 3px; }
  .idl:hover { color: var(--ink); }
  @media (max-width: 1100px) {
    main { padding: 0 24px 24px; }
    .card, .rest { grid-template-columns: minmax(0, 1fr); }
  }
</style>

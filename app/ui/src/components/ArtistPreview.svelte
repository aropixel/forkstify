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
        <span class="banner small">{t("not in your catalog yet — nothing is written until you keep it")}</span>
        <h1 class="mono">{p.name}</h1>
        {#if facts}<span class="meta">{facts}</span>{/if}
        {#if p.tags.length}<div class="tags">{#each p.tags as tag}<span class="tag small mono">{tag}</span>{/each}</div>{/if}
        {#if p.description}<p class="desc">{p.description}</p>{/if}
        {#if p.drafting}<p class="meta">{t("drafting its card — MusicBrainz takes a few seconds…")}</p>{/if}
        {#if p.failed}<p class="meta">{t("its card could not be drafted:")} {p.failed} <button class="link" onclick={draft}>{t("try again")}</button></p>{/if}
        <div class="acts">
          {#if p.excluded}
            <span class="meta">{t("excluded: out of your forkstify — never offered, never played.")}</span>
            <button class="btn" onclick={() => interested(true)}>{t("include again")}</button>
          {:else}
            <button class="btn primary" disabled={!p.ready || keeping !== null} onclick={() => keep(false)}>
              {keeping === "card" ? t("writing its card…") : t("keep this card")}</button>
            <button class="btn" disabled={!p.ready || keeping !== null} title={t("keeps the card: a journey starts from a card")}
              onclick={() => keep(true)}><span class="accent">→</span> {keeping === "journey" ? t("writing its card…") : t("keep it and start a journey")}</button>
            <button class="btn" disabled={keeping !== null} title={t("out of your forkstify: never offered as a gap or a suggestion, never played")} onclick={() => interested(false)}>{t("exclude")}</button>
          {/if}
          <button class="btn" title={t("search them on the web")} onclick={() => searchWeb(p!.name)}>{t("web")}</button>
        </div>
        <span class="small meta">{p.ready && !p.spotify ? t("no Spotify id found: its albums will not be matched · ") : ""}<button class="idl"
          title={t("paste its MusicBrainz or Spotify link")} disabled={p.drafting} onclick={() => (identity = true)}>{t("wrong artist, or none? paste its links")}</button></span>
      </div>

      <div class="tops">
        <div class="head"><h2>{t("top tracks")}</h2><span class="small meta">{t("listen before keeping: they go in the queue")}</span></div>
        {#each p.tops as tr}
          <div class="row">
            <Cover url={tr.cover} size={44} alt="" />
            <div class="mono what"><span class="t">{tr.title}</span>{#if tr.album}<span class="small meta">{tr.album}</span>{/if}</div>
            <button class="ico" title={t("play it next")} aria-label={t("play {title} next", { title: tr.title })}
              onclick={() => queueTrack({ slug, artist: p!.name, title: tr.title, uri: tr.uri }, true)}><Icon name="next_up" size={20} /></button>
            <button class="ico" title={t("add it to the queue")} aria-label={t("add {title} to the queue", { title: tr.title })}
              onclick={() => queueTrack({ slug, artist: p!.name, title: tr.title, uri: tr.uri }, false)}><Icon name="queue" size={20} /></button>
          </div>
        {:else}
          <span class="small meta">{p.ready ? t("none found") : "…"}</span>
        {/each}
      </div>
    </section>

    <section class="rest">
      <div class="col">
        <div class="head"><h2>{t("who points at it")}</h2><span class="small meta">{t("in your catalog")}</span></div>
        {#each p.pointed as ptr}
          <div class="mono line">
            <button class="to" onclick={() => go({ name: "artist", slug: ptr.slug })}>{ptr.name}</button>
            <span class="accent">→</span> <span class="kind {kindOf(ptr.kind)}">{label(ptr.kind)}</span>
            <span class="grow"></span><Gauge value={ptr.proximity} kind={kindOf(ptr.kind)} />
          </div>
          {#if ptr.note}<span class="small meta note">{ptr.note}</span>{/if}
        {:else}
          <span class="small meta">{t("no card points at it")}</span>
        {/each}
        {#if p.links.length}
          <div class="head"><h2>{t("its links")}</h2><span class="small meta">{t("as its card would carry them")}</span></div>
          {#each p.links as link}
            <div class="mono line">
              <span class="kind {kindOf(link.kind)}">{label(link.kind)}</span> <span class="accent">→</span>
              <button class="to" class:dim={!link.carded} onclick={() => go({ name: "artist", slug: link.to })}>{link.name}</button>
              <span class="grow"></span><Gauge value={link.proximity} kind={kindOf(link.kind)} />
            </div>
          {/each}
        {/if}
      </div>
      <div class="col">
        <div class="head"><h2>{t("releases")}</h2><span class="small meta">{t("as MusicBrainz has them")}</span></div>
        {#each p.releases as r}
          <div class="mono line"><span class="meta year">{r.year ?? "—"}</span><span class="bright">{r.title}</span><span class="small meta">{r.kind}</span></div>
        {:else}
          <span class="small meta">{p.ready ? t("none known") : "…"}</span>
        {/each}
        {#if p.caveats.length}<p class="small meta">{p.caveats.join(" · ")}</p>{/if}
        {#if missed}<button class="btn again" onclick={() => redraft({ musicbrainz: p!.mbid, spotify: p!.spotify })}>{t("ask MusicBrainz again")}</button>{/if}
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
  .again { align-self: flex-start; min-height: 32px; margin-top: var(--space-3); font-size: var(--text-term); }
  .pad { padding: var(--space-9); }
  .card { display: flex; flex-wrap: wrap; gap: var(--space-9) 48px; padding: var(--space-9); }
  .who { flex: 1 1 420px; min-width: 0; display: flex; flex-direction: column; gap: var(--space-5); }
  .banner { align-self: flex-start; padding: var(--space-1, 2px) var(--space-5); border: 1px dashed var(--role-edit); border-radius: 6px; color: var(--role-edit); }
  h1 { margin: 0; font-size: var(--text-2xl); line-height: var(--leading-tight); color: var(--text-bright); }
  .meta { color: var(--text-meta); }
  .bright { color: var(--text-bright); }
  .tags { display: flex; flex-wrap: wrap; gap: var(--space-3); }
  .tag { padding: 0 var(--space-3); border: 1px solid var(--text-dim); border-radius: 4px; color: var(--text-primary); }
  .desc { margin: 0; max-width: 60ch; }
  .acts { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-3); margin-top: var(--space-5); }
  .primary { background: var(--role-branch); border-color: var(--role-branch); color: var(--text-on-accent); font-weight: 700; }
  .primary:hover { background: var(--role-branch); opacity: .7; }
  button:disabled { opacity: .4; cursor: default; }
  .accent { color: var(--role-branch); font-weight: 700; }
  .tops { flex: 1 1 360px; min-width: 0; display: flex; flex-direction: column; }
  .head { display: flex; flex-direction: column; margin: var(--space-6) 0 var(--space-5); }
  h2 { margin: 0; font-size: var(--text-cell); color: var(--text-bright); }
  .row { display: flex; align-items: center; gap: var(--space-6); padding: var(--space-2) 0; border-bottom: 1px solid var(--rule-color); }
  .what { flex-grow: 1; min-width: 0; display: flex; flex-direction: column; }
  .t { color: var(--text-bright); font-weight: 700; }
  .ico { width: 36px; height: 36px; border-radius: 6px; display: inline-flex; align-items: center; justify-content: center; color: var(--text-meta); }
  .ico:hover { background: var(--surface-raised); }
  .rest { display: flex; flex-wrap: wrap; gap: var(--space-9) 48px; padding: var(--space-9); border-top: var(--border-panel); background: var(--surface-panel); }
  .col { flex: 1 1 420px; min-width: 0; display: flex; flex-direction: column; gap: var(--space-2); }
  .line { display: flex; align-items: center; gap: var(--space-3); }
  .grow { flex-grow: 1; }
  .to { color: var(--text-bright); font-weight: 700; }
  .to.dim { color: var(--text-meta); font-weight: 400; }
  .to:hover { opacity: .5; }
  .kind.cat { color: var(--role-catalog); }
  .kind.aud { color: var(--text-meta); }
  .note { padding-left: 2ch; }
  .year { width: 4ch; }
  .link { color: var(--role-edit); text-decoration: underline; }
  .idl { color: var(--text-meta); text-decoration: underline; }
  .idl:hover { color: var(--text-bright); }
</style>

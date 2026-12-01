<script lang="ts">
  // An artist's card, as the mockup "C" (step 3.3a: reading and the
  // gestures on the artist; editing the links comes with 3.3b).
  import { ask, onDiscography, send } from "../lib/frontier";
  import { go } from "../lib/route.svelte";
  import { label } from "../lib/wording";
  import type { ArtistCard } from "../lib/bindings/ArtistCard";
  import type { LinkRow } from "../lib/bindings/LinkRow";
  import Gauge from "./Gauge.svelte";
  import Icon from "./Icon.svelte";
  import Cover from "./Cover.svelte";
  import ReleaseTile from "./ReleaseTile.svelte";

  let { slug }: { slug: string } = $props();
  let card = $state<ArtistCard | null>(null);
  let missing = $state(false);

  function load() {
    ask({ Artist: { slug } }).then((r) => {
      if (typeof r === "object" && "Artist" in r) { card = r.Artist; missing = false; } else missing = true;
    });
  }
  $effect(() => {
    load();
    const off = onDiscography((s) => s === slug && load());
    return () => { off.then((u) => u()); };
  });

  async function gesture(g: "Like" | "Unlike" | "Skip" | "Ban") {
    await send({ Artist: { aim: { Card: { slug, name: card!.name } }, gesture: g } });
    load();
  }
  async function startHere() {
    await send({ Start: { seed: { Artist: slug } } });
    go({ name: "listening" });
  }
  async function startTop(title: string, uri: string | null) {
    await send({ Start: { seed: { Track: { slug, title, uri } } } });
    go({ name: "listening" });
  }
  const kindOf = (l: LinkRow) => (l.kind === "audience" ? "aud" : l.kind === "mine" ? "mine" : "cat");
</script>

{#if missing}
  <p class="pad meta">no card for {slug}</p>
{:else if card}
  <main>
    <section class="card">
      <div class="who">
        <span class="meta">artist card{card.origin ? ` · ${card.origin}` : ""}{card.begin ? ` · since ${card.begin.slice(0, 4)}` : ""}</span>
        <h1 class="mono">{card.name}</h1>
        {#if card.tags.length}<div class="tags mono">{#each card.tags as tag}<span class="tag">{tag}</span>{/each}</div>{/if}
        {#if card.description}<p>{card.description}</p>{/if}
        <div class="acts">
          <button class="btn" onclick={startHere}><span class="accent">→</span> start a journey from here</button>
          <div class="group">
            <button class="ico heart" class:liked={card.liked} aria-pressed={card.liked}
              title={card.liked ? "liked — click to remove" : "more often"} aria-label={card.liked ? "remove from the liked" : "more often"}
              onclick={() => gesture(card!.liked ? "Unlike" : "Like")}><Icon name="heart" /></button>
            <button class="ico" title="less often" aria-label="less often: play this artist less" onclick={() => gesture("Skip")}><Icon name="less" /></button>
            <button class="ico danger" class:on={card.banned} title="never again" aria-label="never again: never play this artist" onclick={() => gesture("Ban")}><Icon name="never" /></button>
          </div>
        </div>
      </div>
      <div class="tops">
        <div class="head"><h2>top tracks</h2><span class="small meta">what plays first</span></div>
        {#each card.tops as top}
          <div class="top-row">
            <Cover url={top.cover} size={36} alt="" />
            <span class="mono what"><span class="t">{top.title}{#if top.liked}<span class="heart-s"> ♥</span>{/if}</span>
              {#if top.album}<button class="small meta album" onclick={() => go({ name: "album", slug, title: top.album! })}>{top.album}</button>{/if}</span>
            <button class="go" title="start a journey from this track" onclick={() => startTop(top.title, top.uri)}>→</button>
          </div>
        {/each}
      </div>
    </section>

    <section class="rest">
      <div class="links">
        <span class="meta">where a branch can go from here, and why</span>
        <div class="head"><h2>links</h2><span class="small meta">shared with everyone</span></div>
        {#each card.links as link}
          <article>
            <div class="mono line">
              <span class="kind {kindOf(link)}">{label(link.kind)}</span>
              <span class="accent">→</span>
              {#if link.carded}<button class="to" onclick={() => go({ name: "artist", slug: link.to })}>{link.name}</button>
              {:else}<span class="dim-name" title="no card yet">{link.name}</span>{/if}
              <span class="grow"></span>
              <Gauge value={link.proximity} kind={kindOf(link)} />
            </div>
            {#if link.note}<span class="mono small note">{link.note}</span>{/if}
          </article>
        {:else}
          <span class="small meta">no link yet</span>
        {/each}
        <div class="head"><h2>my connections</h2><span class="small meta">only you: they stay in your catalog</span></div>
        {#each card.connections as link}
          <article>
            <div class="mono line">
              <span class="kind mine">yours</span><span class="accent">→</span>
              {#if link.carded}<button class="to" onclick={() => go({ name: "artist", slug: link.to })}>{link.name}</button>
              {:else}<span class="dim-name">{link.name}</span>{/if}
              <span class="grow"></span>
              <Gauge value={link.proximity} kind="mine" />
            </div>
            {#if link.note}<span class="mono small note">{link.note}</span>{/if}
          </article>
        {:else}
          <span class="small meta">none — adding them comes with the next step</span>
        {/each}
      </div>
      <div class="disco">
        <div class="head"><h2>discography</h2>
          <span class="small meta">{card.loading ? "being fetched from MusicBrainz and Spotify…" : `${card.releases.length} releases, newest first · what the engine draws from`}</span></div>
        <div class="tiles">
          {#each card.releases as release}<ReleaseTile {slug} {release} />{/each}
        </div>
      </div>
    </section>
  </main>
{:else}
  <p class="pad meta">…</p>
{/if}

<style>
  .pad { padding: var(--space-9); }
  .card { display: flex; flex-wrap: wrap; gap: var(--space-9) 48px; padding: var(--space-9); }
  .who { flex: 1 1 420px; min-width: 0; display: flex; flex-direction: column; gap: var(--space-5); }
  h1 { margin: 0; font-size: var(--text-2xl); line-height: var(--leading-tight); color: var(--text-bright); }
  .tags { display: flex; flex-wrap: wrap; gap: var(--space-3); }
  .tag { padding: 0 var(--space-3); border: 1px solid var(--text-dim); border-radius: 4px; font-size: var(--text-term); color: var(--text-meta); }
  p { margin: 0; max-width: 70ch; }
  .acts { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-6) var(--space-9); }
  .accent { color: var(--role-branch); font-weight: 700; }
  .group { display: flex; gap: var(--space-3); }
  .ico { width: 44px; height: 44px; border-radius: 6px; display: inline-flex; align-items: center; justify-content: center; color: var(--text-bright); }
  .ico:hover { background: var(--surface-raised); }
  .heart { color: var(--role-playing); }
  .heart.liked :global(svg path) { fill: currentColor; }
  .danger { color: var(--role-danger); }
  .danger.on { background: var(--role-danger); color: var(--text-on-accent); }
  .tops { flex: 1 1 360px; min-width: 0; display: flex; flex-direction: column; }
  .head { display: flex; flex-direction: column; margin: var(--space-6) 0 var(--space-5); }
  h2 { margin: 0; font-size: var(--text-cell); color: var(--text-bright); }
  .top-row { display: flex; align-items: center; gap: var(--space-6); padding: var(--space-2) 0; border-bottom: 1px solid var(--rule-color); }
  .what { flex-grow: 1; min-width: 0; display: flex; flex-direction: column; }
  .t { color: var(--text-bright); font-weight: 700; }
  .heart-s { color: var(--role-playing); }
  .album { text-align: left; }
  .album:hover { opacity: .5; }
  .go { width: 32px; height: 32px; border-radius: 6px; color: var(--role-branch); font-weight: 700; }
  .go:hover { background: var(--surface-raised); }
  .rest { display: flex; flex-wrap: wrap; gap: var(--space-9) 48px; padding: var(--space-9); border-top: var(--border-panel); background: var(--surface-panel); }
  .links { flex: 1 1 420px; min-width: 0; display: flex; flex-direction: column; gap: var(--space-3); }
  article { display: flex; flex-direction: column; padding: var(--space-3) 0 var(--space-3) var(--space-6); border-left: 2px solid var(--role-catalog); }
  .line { display: flex; align-items: center; gap: var(--gap-cell); }
  .grow { flex-grow: 1; }
  .kind { color: var(--role-catalog); }
  .kind.aud { color: var(--text-meta); }
  .kind.mine { color: var(--role-edit); }
  .to { color: var(--text-bright); font-weight: 700; }
  .to:hover { opacity: .5; }
  .dim-name { color: var(--text-meta); }
  .note { color: var(--text-primary); }
  .disco { flex: 1 1 520px; min-width: 0; }
  .tiles { display: flex; flex-wrap: wrap; gap: var(--space-9) var(--space-8); }
</style>

<script lang="ts">
  // The home (mockup B): the journey to resume, a way to start, the doors
  // in, the collection.
  import { onMount } from "svelte";
  import { ask, onSearched, send } from "../lib/frontier";
  import type { Found } from "../lib/bindings/Found";
  import { go } from "../lib/route.svelte";
  import { bar, block, door } from "../lib/wording";
  import { t } from "../lib/i18n/index.svelte";
  import type { Home } from "../lib/bindings/Home";
  import type { Artist } from "../lib/bindings/Artist";
  import type { Seed } from "../lib/bindings/Seed";
  import Icon from "./Icon.svelte";

  let { comfort }: { comfort: number } = $props();
  let home = $state<Home | null>(null);
  let filter = $state("");
  let found = $state<Artist[]>([]);
  /** What Spotify answered for the query, asked a moment after typing
   * stops — tracks to play, their artist's card made when it has none. */
  let spotify = $state<{ query: string; found: Found[]; why: string | null } | null>(null);
  let making = $state<string | null>(null);

  $effect(() => {
    comfort; // the doors' order follows the dial
    ask("Home").then((r) => { if (typeof r === "object" && "Home" in r) home = r.Home; });
  });
  onMount(() => {
    const off = onSearched((s) => {
      if (s.query === filter.trim()) spotify = { query: s.query, found: s.found ?? [], why: s.why };
    });
    return () => { off.then((u) => u()); };
  });
  $effect(() => {
    const q = filter.trim();
    spotify = null;
    if (q.length < 3) return;
    const wait = setTimeout(() => send({ Search: { query: q } }), 500);
    return () => clearTimeout(wait);
  });
  /** A card for an artist that has none (0016), then: play this track,
   * or open the card. The app moves on its own once it is made. */
  async function makeCard(name: string, spotifyId: string | null, play: [string, string] | null) {
    making = name;
    await send({ MakeCard: { name, spotify: spotifyId, play } });
  }
  function playFound(f: Found) {
    if (!("Track" in f.hit)) return;
    const tr = f.hit.Track;
    if (tr.slug) start({ Track: { slug: tr.slug, title: tr.title, uri: tr.uri || null } });
    else makeCard(tr.artist, tr.spotify, [tr.title, tr.uri]);
  }
  const spotifyNote = (f: Found) =>
    "Spotify" in f.note ? `${f.note.Spotify.album}${f.note.Spotify.year ? ` · ${f.note.Spotify.year}` : ""}${f.note.Spotify.carded ? "" : ` · ${t("no card yet: one will be made")}`}` : "";
  $effect(() => {
    const q = filter.trim();
    if (!q) { found = []; return; }
    ask({ Collection: { filter: q } }).then((r) => {
      if (typeof r === "object" && "Collection" in r && filter.trim() === q) found = r.Collection.slice(0, 12);
    });
  });

  async function start(seed: Seed) {
    await send({ Start: { seed } });
    go({ name: "listening" });
  }
  async function resume() {
    await send("Resume");
    go({ name: "listening" });
  }
  async function drawn() {
    await send("StartDrawn");
    go({ name: "listening" });
  }
  const card = (slug: string | null) => slug && go({ name: "artist", slug });
</script>

{#if home}
  <main>
    <section class="doors-in">
      {#if home.resume}
        <div class="resume">
          <span class="meta">{t("interrupted journey (paused at track {at} of {total})", { at: home.resume.at, total: home.resume.total })}</span>
          <h1 class="mono">{t("resume at {title}", { title: home.resume.title })}</h1>
          <span class="mono">{home.resume.artist}</span>
          <div class="stops">
            {#each home.resume.stops as stop, i}
              <div class="st" class:now={i === 0}>
                <span class="label small">{t(i === 0 ? "here" : i === 1 ? "next" : "then")}</span>
                <span class="mono t">{stop.title}</span>
                <span class="mono small">{stop.artist}</span>
              </div>
            {/each}
          </div>
          <div><button class="btn" onclick={resume}><Icon name="play" size={18} /> {t("resume the journey")}</button></div>
        </div>
      {/if}
      <div class="start">
        <label for="q">{t("start from an artist or a track")}</label>
        <input id="q" class="mono" type="search" placeholder={t("an artist, a track")} bind:value={filter} />
        {#if found.length}
          <div class="found">
            {#each found as artist}
              <div class="line">
                {#if artist.slug}
                  <button class="mono name" onclick={() => card(artist.slug)}>{artist.name}</button>
                  <button class="go" title={t("start a journey from {name}", { name: artist.name })} onclick={() => start({ Artist: artist.slug! })}>→</button>
                {:else}
                  <button class="mono name dim" title={t("no card yet: look at it before keeping it")}
                    onclick={() => go({ name: "artist", slug: artist.key, hint: artist.name })}>{artist.name}</button>
                  <span class="small meta">{t("no card yet")}</span>
                {/if}
              </div>
            {/each}
          </div>
        {:else if filter.trim()}
          <span class="small meta">{t("nothing in the catalog by that name")}</span>
        {/if}
        {#if filter.trim().length >= 3}
          <div class="found">
            <span class="small meta">{spotify ? (spotify.why ? `Spotify: ${spotify.why}` : t(spotify.found.length ? "on Spotify" : "nothing on Spotify")) : t("asking Spotify…")}</span>
            {#each spotify?.found ?? [] as f}
              {#if "Track" in f.hit}
                {@const tr = f.hit.Track}
                <div class="line">
                  <span class="mono what"><span class="t">{tr.title}</span> <span class="meta">— {tr.artist}</span>
                    <span class="small meta">{spotifyNote(f)}</span></span>
                  <button class="go" disabled={making === tr.artist} title={t(tr.slug ? "start a journey from this track" : "make the artist's card, then start from this track")}
                    onclick={() => playFound(f)}>{making === tr.artist ? "…" : "→"}</button>
                </div>
              {/if}
            {/each}
          </div>
        {/if}
        <span class="meta">{t("or let forkstify pick")}</span>
        <div class="pick">
          <button class="btn" onclick={drawn}><Icon name="reroll" size={18} /> {t("start at random")}</button>
          <span class="small meta">{t("weighted toward what you know, at this comfort")}</span>
        </div>
      </div>
    </section>

    <section class="artists">
      {#each home.blocks as b}
        {@const [title, sub] = block(b.block)}
        <div class="col">
          <div class="head"><h2>{title}</h2><span class="small meta">{sub}</span></div>
          {#each b.doors as d}
            <div class="line">
              {#if d.artist}
                <span class="mono"><span class="t">{d.label}</span> <span class="meta">— {d.artist}</span></span>
              {:else}
                <button class="mono name" onclick={() => card("Artist" in d.seed ? d.seed.Artist : null)}>{d.label}</button>
              {/if}
              <button class="go" title={t("start a journey here")} onclick={() => start(d.seed)}>→</button>
            </div>
            <span class="small meta why">{door(d.why)}</span>
          {/each}
        </div>
      {/each}
      <div class="col">
        <div class="head"><h2>{t("collection")}</h2><span class="small meta">{t("liked artists, by familiarity")}</span></div>
        {#each home.collection as artist}
          {@const [full, empty] = bar(artist.familiarity)}
          <div class="line">
            {#if artist.slug}
              <button class="mono name" onclick={() => card(artist.slug)}>{artist.name}</button>
            {:else}
              <button class="mono name dim" title={t("no card yet: look at it before keeping it")}
                onclick={() => go({ name: "artist", slug: artist.key, hint: artist.name })}>{artist.name}</button>
            {/if}
            <span class="mono bar" role="img" aria-label={t("familiarity {n} of 5", { n: artist.familiarity })}><span class="full">{full}</span><span class="dim">{empty}</span></span>
          </div>
        {/each}
      </div>
    </section>
  </main>
{:else}
  <p class="pad meta">…</p>
{/if}

<style>
  main { display: flex; flex-direction: column; }
  .pad { padding: var(--space-9); }
  .doors-in { display: flex; flex-wrap: wrap; gap: var(--space-9) 48px; padding: var(--space-9); }
  .resume { flex: 1 1 420px; display: flex; flex-direction: column; gap: var(--space-3); }
  h1 { margin: 0; font-size: var(--text-xl); color: var(--text-bright); line-height: var(--leading-tight); }
  .stops { display: flex; gap: var(--space-6); margin: var(--space-6) 0; flex-wrap: wrap; }
  .st { flex: 1 1 140px; min-width: 0; display: flex; flex-direction: column; border-top: 2px solid var(--text-dim); padding-top: var(--space-3); }
  .st.now { border-top-color: var(--role-playing); }
  .st .label { color: var(--text-meta); }
  .st.now .label { color: var(--role-playing); }
  .start { flex: 1 1 360px; display: flex; flex-direction: column; gap: var(--space-5); }
  label { color: var(--text-bright); font-weight: 700; }
  input { min-height: 44px; padding: 0 var(--space-6); border: 1px solid var(--text-dim); border-radius: 6px; background: var(--surface-panel); color: inherit; font: inherit; }
  .found { display: flex; flex-direction: column; }
  .pick { display: flex; align-items: center; gap: var(--space-6); flex-wrap: wrap; }
  .artists { display: flex; flex-wrap: wrap; gap: var(--space-9) 48px; padding: var(--space-9); border-top: var(--border-panel); background: var(--surface-panel); flex-grow: 1; }
  .col { flex: 1 1 260px; display: flex; flex-direction: column; }
  .head { border-top: 2px solid var(--text-dim); padding-top: var(--space-3); margin-bottom: var(--space-5); display: flex; flex-direction: column; }
  h2 { margin: 0; font-size: var(--text-cell); color: var(--text-bright); }
  .line { display: flex; align-items: center; justify-content: space-between; gap: var(--space-6); min-height: 32px; }
  .name { color: var(--role-catalog); text-align: left; }
  .name:hover { opacity: .5; }
  .t { color: var(--text-bright); font-weight: 700; }
  .go { width: 32px; height: 32px; border-radius: 6px; color: var(--role-branch); font-weight: 700; }
  .go:hover { background: var(--surface-raised); }
  .why { margin-top: -6px; margin-bottom: var(--space-3); }
  .bar .full { color: var(--role-comfort); }
  .dim { color: var(--text-dim); }
  .what { display: flex; flex-direction: column; min-width: 0; }
  button:disabled { opacity: .5; cursor: default; }
</style>

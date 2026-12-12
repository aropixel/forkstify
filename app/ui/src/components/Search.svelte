<script lang="ts">
  // The search, in the header on every screen (0061): the catalog first,
  // then what the session finds on Spotify (0048, 0049). An artist opens
  // its card or starts a journey; a track plays; an artist without a card
  // gets one first (0016). `/` comes here from anywhere.
  import { onMount } from "svelte";
  import { ask, onSearched, send } from "../lib/frontier";
  import type { Found } from "../lib/bindings/Found";
  import type { Artist } from "../lib/bindings/Artist";
  import type { Seed } from "../lib/bindings/Seed";
  import { go } from "../lib/route.svelte";
  import { t } from "../lib/i18n/index.svelte";

  let filter = $state("");
  let found = $state<Artist[]>([]);
  /** What Spotify answered for the query, asked a moment after typing
   * stops — tracks to play, their artist's card made when it has none. */
  let spotify = $state<{ query: string; found: Found[]; why: string | null } | null>(null);
  let making = $state<string | null>(null);
  let open = $state(false);
  let box = $state<HTMLDivElement | null>(null);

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
  $effect(() => {
    const q = filter.trim();
    if (!q) { found = []; return; }
    ask({ Collection: { filter: q } }).then((r) => {
      if (typeof r === "object" && "Collection" in r && filter.trim() === q) found = r.Collection.slice(0, 12);
    });
  });

  function done() {
    filter = "";
    open = false;
  }
  async function start(seed: Seed) {
    done();
    await send({ Start: { seed } });
    go({ name: "listening" });
  }
  /** A card for an artist that has none (0016), then: play this track,
   * or open the card. The app moves on its own once it is made. */
  async function makeCard(name: string, spotifyId: string | null, play: [string, string] | null) {
    making = name;
    await send({ MakeCard: { name, spotify: spotifyId, play } });
    making = null;
    done();
  }
  function playFound(f: Found) {
    if (!("Track" in f.hit)) return;
    const tr = f.hit.Track;
    if (tr.slug) start({ Track: { slug: tr.slug, title: tr.title, uri: tr.uri || null } });
    else makeCard(tr.artist, tr.spotify, [tr.title, tr.uri]);
  }
  function card(slug: string, hint?: string) {
    done();
    go(hint ? { name: "artist", slug, hint } : { name: "artist", slug });
  }
  const spotifyNote = (f: Found) =>
    "Spotify" in f.note ? `${f.note.Spotify.album}${f.note.Spotify.year ? ` · ${f.note.Spotify.year}` : ""}${f.note.Spotify.carded ? "" : ` · ${t("no card yet: one will be made")}`}` : "";
  const outside = (e: PointerEvent) => { if (open && box && !box.contains(e.target as Node)) open = false; };
</script>

<svelte:window onpointerdown={outside} />
<div class="search" bind:this={box}>
  <label for="q" class="hidden">{t("start from an artist or a track")}</label>
  <input id="q" class="mono" type="search" placeholder={t("start from an artist or a track")} bind:value={filter}
    onfocus={() => (open = true)} oninput={() => (open = true)}
    onkeydown={(e) => { if (e.key === "Escape") { done(); (e.target as HTMLInputElement).blur(); } }} />
  <kbd class="mono" aria-hidden="true">/</kbd>
  {#if open && filter.trim()}
    <div class="results" role="region" aria-label={t("search results")}>
      {#if found.length}
        <div class="found">
          {#each found as artist}
            <div class="line">
              {#if artist.slug}
                <button class="mono name" onclick={() => card(artist.slug!)}>{artist.name}</button>
                <button class="go" title={t("start a journey from {name}", { name: artist.name })} onclick={() => start({ Artist: artist.slug! })}>→</button>
              {:else}
                <button class="mono name dim" title={t("no card yet: look at it before keeping it")}
                  onclick={() => card(artist.key, artist.name)}>{artist.name}</button>
                <span class="small meta">{t("no card yet")}</span>
              {/if}
            </div>
          {/each}
        </div>
      {:else}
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
    </div>
  {/if}
</div>

<style>
  .search { position: relative; display: flex; align-items: center; gap: var(--space-3); }
  .hidden { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  input { width: 280px; max-width: 100%; height: 44px; box-sizing: border-box; padding: 0 var(--space-6); border: 1px solid var(--text-dim);
    border-radius: 6px; background: var(--surface-panel); color: var(--text-bright); font: inherit; }
  kbd { padding: 0 var(--space-3); border: 1px solid var(--text-dim); border-radius: 4px; color: var(--text-meta); font-size: var(--text-term); }
  .results { position: absolute; z-index: 20; top: calc(100% + 6px); left: 0; width: 460px; max-width: calc(100vw - 2 * var(--space-9));
    max-height: 70vh; overflow-y: auto; box-sizing: border-box; padding: var(--space-6) var(--space-8); display: flex; flex-direction: column; gap: var(--space-6);
    background: var(--surface-panel); border: 1px solid var(--text-dim); border-radius: 8px;
    box-shadow: 0 12px 32px color-mix(in oklab, var(--surface-terminal) 70%, transparent); }
  .found { display: flex; flex-direction: column; }
  .line { display: flex; align-items: center; justify-content: space-between; gap: var(--space-6); min-height: 32px; }
  .name { color: var(--role-catalog); text-align: left; }
  .name:hover { opacity: .5; }
  .t { color: var(--text-bright); font-weight: 700; }
  .meta { color: var(--text-meta); }
  .dim { color: var(--text-dim); }
  .what { display: flex; flex-direction: column; min-width: 0; }
  .go { width: 32px; height: 32px; border-radius: 6px; color: var(--role-branch); font-weight: 700; }
  .go:hover { background: var(--surface-raised); }
  button:disabled { opacity: .5; cursor: default; }
</style>

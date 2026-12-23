<script lang="ts">
  // The search, in the header on every screen (0061): the catalog first,
  // then what the session finds on Spotify (0048, 0049). An artist opens
  // its card, starts a journey or is added to my forkstify (0053) — beyond
  // the horizon too (0087), the search is how one steps there; a track
  // plays; an artist without a card gets one first (0016), and a card made
  // here is added. `/` comes here from anywhere.
  import { onMount } from "svelte";
  import { ask, onSearched, send } from "../lib/frontier";
  import type { Found } from "../lib/bindings/Found";
  import type { Artist } from "../lib/bindings/Artist";
  import type { Seed } from "../lib/bindings/Seed";
  import { go } from "../lib/route.svelte";
  import { t } from "../lib/i18n/index.svelte";
  import Icon from "./Icon.svelte";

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
  async function makeCard(name: string, spotifyId: string | null, play: [string, string] | null, mbid: string | null = null) {
    making = name;
    await send({ MakeCard: { name, mbid, spotify: spotifyId, play } });
    making = null;
    done();
  }
  function playFound(f: Found) {
    if (!("Track" in f.hit)) return;
    const tr = f.hit.Track;
    if (tr.slug) start({ Track: { slug: tr.slug, title: tr.title, uri: tr.uri || null } });
    else makeCard(tr.artist, tr.spotify, [tr.title, tr.uri]);
  }
  /** Into my forkstify (0053): the row stays, its "add" gone. */
  async function add(artist: Artist) {
    if (artist.slug) {
      await send({ Artist: { aim: { Card: { slug: artist.slug, name: artist.name } }, gesture: "Add" } });
      found = found.map((a) => (a.key === artist.key ? { ...a, added: true } : a));
    } else {
      await makeCard(artist.name, null, null, artist.mbid);
    }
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
  <span class="sg-field sg-field-pill box">
    <Icon name="search" size={18} stroke={1.8} />
    <input id="q" type="search" placeholder={t("start from an artist or a track")} bind:value={filter}
      onfocus={() => (open = true)} oninput={() => (open = true)}
      onkeydown={(e) => { if (e.key === "Escape") { done(); (e.target as HTMLInputElement).blur(); } }} />
    <span class="sg-key" aria-hidden="true">/</span>
  </span>
  {#if open && filter.trim()}
    <div class="results sg-pop" role="region" aria-label={t("search results")}>
      {#if found.length}
        <div class="found">
          {#each found as artist}
            <div class="line">
              {#if artist.slug}
                <button class="sg-name name" onclick={() => card(artist.slug!)}>{artist.name}</button>
                <span class="acts">
                  {#if !artist.added}
                    <button class="sg-ico sg-ico-s" aria-label={t("add {name} to my forkstify", { name: artist.name })} title={t("add {name} to my forkstify", { name: artist.name })} onclick={() => add(artist)}><Icon name="plus" size={18} stroke={1.8} /></button>
                  {/if}
                  <button class="sg-ico sg-ico-s go" aria-label={t("start a journey from {name}", { name: artist.name })} title={t("start a journey from {name}", { name: artist.name })} onclick={() => start({ Artist: artist.slug! })}><Icon name="go" size={18} stroke={1.8} /></button>
                </span>
              {:else}
                <span class="what"><button class="sg-name name dim" title={t("no card yet: look at it before keeping it")}
                  onclick={() => card(artist.key, artist.name)}>{artist.name}</button>
                  {#if artist.about}<span class="small meta">{artist.about}</span>{/if}</span>
                <span class="acts">
                  <span class="small meta">{t("no card yet")}</span>
                  <button class="sg-ico sg-ico-s" disabled={making === artist.name} aria-busy={making === artist.name}
                    aria-label={t("make {name}'s card and add it to my forkstify", { name: artist.name })} title={t("make {name}'s card and add it to my forkstify", { name: artist.name })}
                    onclick={() => add(artist)}>{#if making === artist.name}<span class="sg-spin"></span>{:else}<Icon name="plus" size={18} stroke={1.8} />{/if}</button>
                </span>
              {/if}
            </div>
          {/each}
        </div>
      {:else}
        <span class="small meta note">{t("nothing in the catalog by that name")}</span>
      {/if}
      {#if filter.trim().length >= 3}
        <div class="found">
          <span class="sg-kick note">{spotify ? (spotify.why ? `Spotify: ${spotify.why}` : t(spotify.found.length ? "on Spotify" : "nothing on Spotify")) : t("asking Spotify…")}</span>
          {#each spotify?.found ?? [] as f}
            {#if "Track" in f.hit}
              {@const tr = f.hit.Track}
              <div class="line">
                <span class="what"><span class="sg-name t">{tr.title}</span>
                  <span class="small meta">{tr.artist} · {spotifyNote(f)}</span></span>
                <button class="sg-ico sg-ico-s go" disabled={making === tr.artist} aria-busy={making === tr.artist}
                  aria-label={t(tr.slug ? "start a journey from this track" : "make the artist's card, then start from this track")}
                  title={t(tr.slug ? "start a journey from this track" : "make the artist's card, then start from this track")}
                  onclick={() => playFound(f)}>{#if making === tr.artist}<span class="sg-spin"></span>{:else}<Icon name="go" size={18} stroke={1.8} />{/if}</button>
              </div>
            {/if}
          {/each}
        </div>
      {/if}
    </div>
  {/if}
</div>

<style>
  .search { position: relative; }
  .hidden { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  .box { width: 100%; height: 40px; color: var(--ink-quiet); }
  .box input { color: var(--ink); }
  .box input::-webkit-search-cancel-button { display: none; }
  .results { position: absolute; z-index: 20; top: calc(100% + 6px); left: 0; width: 470px; max-width: calc(100vw - 96px);
    max-height: 70vh; overflow-y: auto; }
  .found { display: flex; flex-direction: column; }
  .acts { display: inline-flex; align-items: center; gap: 6px; }
  .note { padding: 8px 10px 4px; }
  .line { display: grid; grid-template-columns: minmax(0, 1fr) auto; align-items: center; gap: 0 12px; min-height: 40px; padding: 4px 10px; border-radius: 10px; }
  .line:hover { background: var(--veil-2); }
  .name { text-align: left; color: var(--ink); overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .name:hover { color: var(--role-catalog); }
  .dim { color: var(--ink-quiet); font-weight: 400; }
  .what { display: flex; flex-direction: column; min-width: 0; }
  .what > * { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .meta { color: var(--ink-quiet); }
  .go { color: var(--role-branch); }
</style>

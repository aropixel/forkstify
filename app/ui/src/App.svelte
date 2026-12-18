<script lang="ts">
  // Listening, as the mockup "Mix 5" (0035, step 3.2): the header with the
  // comfort dial, what plays, the journey as a playlist, the next fork.
  import { onMount } from "svelte";
  import { send, onState, onNotice, onUndo, onFailure, onCardReady, setupState } from "./lib/frontier";
  import Setup from "./components/Setup.svelte";
  import { hear, offer } from "./lib/notices.svelte";
  import Notices from "./components/Notices.svelte";
  import ProfilePage from "./components/ProfilePage.svelte";
  import { loadLanguage, t } from "./lib/i18n/index.svelte";
  import type { State } from "./lib/bindings/State";
  import Header from "./components/Header.svelte";
  import NowPlaying from "./components/NowPlaying.svelte";
  import MiniPlayer from "./components/MiniPlayer.svelte";
  import Shortcuts from "./components/Shortcuts.svelte";
  import { onKey } from "./lib/keys";
  import Journey from "./components/Journey.svelte";
  import Home from "./components/Home.svelte";
  import ArtistCard from "./components/ArtistCard.svelte";
  import AlbumCard from "./components/AlbumCard.svelte";
  import MyCatalog from "./components/MyCatalog.svelte";
  import Albums from "./components/Albums.svelte";
  import Connections from "./components/Connections.svelte";
  import Patches from "./components/Patches.svelte";
  import PatchInside from "./components/PatchInside.svelte";
  import PatchMaker from "./components/PatchMaker.svelte";
  import SetupPage from "./components/SetupPage.svelte";
  import EnginePage from "./components/EnginePage.svelte";
  import { back, go, route, whereBack } from "./lib/route.svelte";

  let view = $state<State | null>(null);
  let failure = $state<string | null>(null);
  let shortcuts = $state(false);
  /** The profile has no catalog yet: the assistant comes first (0045). */
  let setup = $state<boolean | null>(null);
  /** Listening's full player, and whether it has scrolled out from under
   * the header: the one-line bar takes its place there. */
  let full = $state<HTMLElement | null>(null);
  let away = $state(false);
  let headerHeight = $state(0);
  $effect(() => {
    if (!full) { away = false; return; }
    const seen = new IntersectionObserver(([e]) => (away = e.intersectionRatio < 0.3),
      { rootMargin: `-${headerHeight}px 0px 0px 0px`, threshold: [0, 0.3, 1] });
    seen.observe(full);
    return () => seen.disconnect();
  });

  onMount(() => {
    loadLanguage();
    setupState().then((s) => (setup = s.needed)).catch(() => (setup = false));
    const off = [
      onState((s) => {
        // the first state decides where the app opens: on what plays, or home
        if (!view && (s.current || s.queue.length)) go({ name: "listening" }, true);
        view = s;
      }),
      onNotice(hear),
      onUndo(offer),
      onFailure((why) => (failure = why)),
      // a card asked for is made: its journey, or the card itself
      onCardReady((c) => {
        if (c.go === "listening") go({ name: "listening" });
        else if (c.go === "artist") go({ name: "artist", slug: c.slug });
      }),
    ];
    // the terminal's keys (0015), on what plays — `lib/keys.ts`
    const keys = (e: KeyboardEvent) => {
      if (onKey(e, view, () => (shortcuts = true))) e.preventDefault();
    };
    window.addEventListener("keydown", keys);
    // back, as everywhere: alt+← and the mouse's back button
    const backKey = (e: KeyboardEvent) => {
      if (e.altKey && e.key === "ArrowLeft" && !document.querySelector("[aria-modal='true']")) { e.preventDefault(); back(); }
    };
    const backButton = (e: MouseEvent) => { if (e.button === 3) { e.preventDefault(); back(); } };
    window.addEventListener("keydown", backKey);
    window.addEventListener("mouseup", backButton);
    return () => {
      off.forEach((p) => p.then((unlisten) => unlisten()));
      window.removeEventListener("keydown", keys);
      window.removeEventListener("keydown", backKey);
      window.removeEventListener("mouseup", backButton);
    };
  });
</script>

{#if setup}
  <Setup ondone={() => (setup = false)} />
{:else if setup === false}
<!-- --stick: where what sticks below the top block stops — the header and the bar -->
<div class="app" style="--stick: {headerHeight + 56}px">
  <div class="top" bind:clientHeight={headerHeight}>
    <Header comfort={view?.journey.comfort ?? 3} onkeys={() => (shortcuts = true)} />
    {#if view?.current && !failure}
      {#if route.screen.name !== "listening"}<MiniPlayer {view} />
      {:else if away}<div class="over"><MiniPlayer {view} /></div>{/if}
    {/if}
  </div>
  <!-- the way back, on every screen once there is one to go back to -->
  {#if !failure && view && route.behind.length}
    <nav class="back"><button class="small" title="{t('back to {where}', { where: whereBack() ?? '' })} (alt+←)" aria-label={t("back to {where}", { where: whereBack() ?? "" })} onclick={back}>← {whereBack()}</button></nav>
  {/if}
  {#if failure}
    <p class="failure">{failure}</p>
  {:else if !view}
    <p class="meta pad">{t("opening the session…")}</p>
  {:else if route.screen.name === "home"}
    <Home comfort={view.journey.comfort} playing={!!view.current} />
  {:else if route.screen.name === "catalog"}
    <MyCatalog />
  {:else if route.screen.name === "albums"}
    <Albums />
  {:else if route.screen.name === "connections"}
    <Connections />
  {:else if route.screen.name === "patch-make"}
    <PatchMaker />
  {:else if route.screen.name === "patches"}
    <Patches />
  {:else if route.screen.name === "patch"}
    {#key (route.screen.slug ?? "") + (route.screen.address ?? "")}<PatchInside slug={route.screen.slug ?? null} address={route.screen.address ?? null} />{/key}
  {:else if route.screen.name === "profile"}
    <ProfilePage />
  {:else if route.screen.name === "setup"}
    <SetupPage comfort={view.journey.comfort} />
  {:else if route.screen.name === "engine"}
    <EnginePage comfort={view.journey.comfort} />
  {:else if route.screen.name === "artist"}
    {#key route.screen.slug}<ArtistCard slug={route.screen.slug} hint={route.screen.hint ?? null} />{/key}
  {:else if route.screen.name === "album"}
    {#key route.screen.slug + route.screen.title + (route.screen.row ?? "")}<AlbumCard slug={route.screen.slug} title={route.screen.title} row={route.screen.row ?? null} track={route.screen.track ?? null} />{/key}
  {:else if !view.current && view.queue.length === 0}
    <section class="pad start">
      <p class="mono big">{t("nothing plays yet")}</p>
      <button class="btn" onclick={() => go({ name: "home" })}>{t("start from the home")}</button>
    </section>
  {:else}
    <main>
      {#if view.current}<div bind:this={full}><NowPlaying {view} /></div>{/if}
      <div class="panel">
        <Journey {view} />
      </div>
    </main>
  {/if}
  {#if shortcuts}<Shortcuts onclose={() => (shortcuts = false)} />{/if}
  <Notices />
</div>
{/if}

<style>
  /* the way back, quiet: a word, not a button (Joel, 2026-12-04) */
  .back { padding: var(--space-5) var(--space-9) 0; line-height: 1; }
  .back button { color: var(--text-meta); }
  .back button:hover { color: var(--text-bright); }
  .app { min-height: 100vh; display: flex; flex-direction: column; }
  /* the header and the bar, always in sight */
  .top { position: sticky; top: 0; z-index: 10; background: var(--surface-terminal); }
  /* on listening the bar lies over the page rather than in its flow: its
     coming and going must not move what it is measured against */
  .over { position: absolute; top: 100%; left: 0; right: 0; }
  main { flex-grow: 1; display: flex; flex-direction: column; }
  .panel { flex-grow: 1; display: flex; border-top: var(--border-panel); background: var(--surface-panel); }
  .pad { padding: var(--space-9); }
  .failure { padding: var(--space-9); color: var(--role-danger); }
  .start { display: flex; flex-direction: column; align-items: flex-start; gap: var(--space-6); }
  .big { font-size: var(--text-xl); color: var(--text-bright); margin: 0; }
</style>

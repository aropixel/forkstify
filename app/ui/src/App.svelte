<script lang="ts">
  // Listening, as the mockup "Mix 5" (0035, step 3.2): the header with the
  // comfort dial, what plays, the journey as a playlist, the next fork.
  import { onMount } from "svelte";
  import { send, profileName, onState, onNotice, onFailure } from "./lib/frontier";
  import { notice as word } from "./lib/wording";
  import type { State } from "./lib/bindings/State";
  import Header from "./components/Header.svelte";
  import NowPlaying from "./components/NowPlaying.svelte";
  import Journey from "./components/Journey.svelte";
  import Branches from "./components/Branches.svelte";

  let view = $state<State | null>(null);
  let said = $state<string[]>([]);
  let failure = $state<string | null>(null);
  let profile = $state("");
  let seed = $state("");

  onMount(() => {
    profileName().then((name) => (profile = name));
    const off = [
      onState((s) => (view = s)),
      onNotice((n) => (said = [word(n), ...said].slice(0, 3))),
      onFailure((why) => (failure = why)),
    ];
    // space plays and pauses, as in the terminal — not while typing
    const keys = (e: KeyboardEvent) => {
      if (e.key === " " && !(e.target instanceof HTMLInputElement)) {
        e.preventDefault();
        send("TogglePause");
      }
    };
    window.addEventListener("keydown", keys);
    return () => {
      off.forEach((p) => p.then((unlisten) => unlisten()));
      window.removeEventListener("keydown", keys);
    };
  });
</script>

<div class="app">
  <Header comfort={view?.journey.comfort ?? 3} {profile} />
  {#if failure}
    <p class="failure">{failure}</p>
  {:else if !view}
    <p class="meta pad">opening the session…</p>
  {:else if !view.current && view.queue.length === 0}
    <section class="pad start">
      <p class="mono big">nothing plays yet</p>
      <button class="btn" onclick={() => send("Resume")}>resume the last journey</button>
      <form onsubmit={(e) => { e.preventDefault(); if (seed.trim()) send({ Start: { seed: { Artist: seed.trim() } } }); }}>
        <input class="mono" bind:value={seed} placeholder="an artist's slug, e.g. the-cure" />
        <button class="btn" type="submit">start a journey</button>
      </form>
      <p class="meta small">the home, to start from what you like, comes with the next step</p>
    </section>
  {:else}
    <main>
      {#if view.current}<NowPlaying {view} />{/if}
      <div class="panel">
        <Journey {view} />
        <Branches {view} />
      </div>
    </main>
  {/if}
  <footer class="mono small">
    {#each said as line, i}<span class:old={i > 0}>{line}</span>{/each}
  </footer>
</div>

<style>
  .app { min-height: 100vh; display: flex; flex-direction: column; }
  main { flex-grow: 1; display: flex; flex-direction: column; }
  .panel { flex-grow: 1; display: flex; flex-wrap: wrap; align-items: stretch; border-top: var(--border-panel); background: var(--surface-panel); }
  .pad { padding: var(--space-9); }
  .failure { padding: var(--space-9); color: var(--role-danger); }
  .start { display: flex; flex-direction: column; align-items: flex-start; gap: var(--space-6); }
  .big { font-size: var(--text-xl); color: var(--text-bright); margin: 0; }
  form { display: flex; gap: var(--space-6); }
  input { min-height: 44px; min-width: 320px; padding: 0 var(--space-6); border: 1px solid var(--text-dim); border-radius: 6px;
    background: var(--surface-terminal); color: inherit; font: inherit; }
  footer { position: sticky; bottom: 0; display: flex; flex-direction: column-reverse; gap: 2px; padding: var(--space-5) var(--space-9);
    border-top: var(--border-panel); background: var(--surface-terminal); min-height: 32px; }
  footer .old { color: var(--text-dim); }
</style>

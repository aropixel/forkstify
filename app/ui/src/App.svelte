<script lang="ts">
  // The skeleton (step 3.1 of 0035): the state as it comes, the playback
  // commands, a way to start. Listening as the mockup "Mix 5" is step 3.2.
  import { onMount } from "svelte";
  import { send, profileName, onState, onNotice, onFailure } from "./lib/frontier";
  import type { State } from "./lib/bindings/State";
  import type { Notice } from "./lib/bindings/Notice";
  import type { Stop } from "./lib/bindings/Stop";

  let view = $state<State | null>(null);
  let notices = $state<Notice[]>([]);
  let failure = $state<string | null>(null);
  let profile = $state("");
  let seed = $state("");

  onMount(() => {
    profileName().then((name) => (profile = name));
    const off = [
      onState((s) => (view = s)),
      onNotice((n) => (notices = [n, ...notices].slice(0, 30))),
      onFailure((why) => (failure = why)),
    ];
    return () => off.forEach((p) => p.then((unlisten) => unlisten()));
  });

  const time = (ms: number) => `${Math.floor(ms / 60000)}:${String(Math.floor(ms / 1000) % 60).padStart(2, "0")}`;
  const line = (stop: Stop) => `${stop.title} — ${stop.artist}`;
</script>

<main>
  <header>
    <strong>forkstify</strong>
    <span class="dim">profile {profile}</span>
  </header>

  {#if failure}
    <p class="failure">{failure}</p>
  {:else if !view}
    <p class="dim">opening the session…</p>
  {:else}
    <section class="now">
      {#if view.current}
        <h1>{view.current.title}</h1>
        <p>{view.current.artist}</p>
        {#if view.needle}
          <p class="dim">{time(view.needle[0])} / {time(view.needle[1])}{view.paused ? " · paused" : ""}{view.loading ? " · looking it up" : ""}</p>
        {/if}
      {:else}
        <p class="dim">nothing plays</p>
      {/if}
      <div class="row">
        <button onclick={() => send("Previous")}>previous</button>
        <button onclick={() => send("TogglePause")}>{view.paused ? "play" : "pause"}</button>
        <button onclick={() => send("Next")}>next</button>
        <button onclick={() => send("Resume")}>resume the saved journey</button>
      </div>
      <form class="row" onsubmit={(e) => { e.preventDefault(); if (seed.trim()) send({ Start: { seed: { Artist: seed.trim() } } }); }}>
        <input bind:value={seed} placeholder="an artist's slug, e.g. the-cure" />
        <button type="submit">start a journey</button>
      </form>
    </section>

    <section class="columns">
      <div>
        <h2>the journey</h2>
        <ol>
          {#each view.past as stop}<li class="dim">{line(stop)}</li>{/each}
          {#if view.current}<li class="current">▶ {line(view.current)}</li>{/if}
          {#each view.queue as stop, i}
            <li>
              {line(stop)}
              <button class="small" onclick={() => send({ RemoveQueued: { row: view!.past.length + (view!.current ? 1 : 0) + i } })}>✕</button>
            </li>
          {/each}
        </ol>
      </div>
      <div>
        <h2>branches{view.wandering ? " — wander" : ""}</h2>
        {#each view.branches as branch, i}
          <div class="branch">
            <button onclick={() => send({ Fork: { branch: i + 1, when: "EndOfBranch" } })}>{i + 1}</button>
            <span>{branch.label}</span>
            <pre class="dim">{JSON.stringify(branch.reason)}</pre>
          </div>
        {/each}
        {#each view.gaps as gap, i}
          <div class="branch dim">
            <button onclick={() => send({ GenerateGap: { n: view!.branches.length + i + 1 } })}>{view.branches.length + i + 1}</button>
            <span>○ {gap.name} — no card yet</span>
          </div>
        {/each}
        <div class="row">
          <button onclick={() => send("Auto")}>let forkstify choose</button>
          <button onclick={() => send("Reroll")}>other branches</button>
        </div>
      </div>
    </section>

    <section>
      <h2>what the session said</h2>
      {#each notices as notice}<pre class="dim">{JSON.stringify(notice)}</pre>{/each}
    </section>
  {/if}
</main>

<style>
  :global(body) { margin: 0; background: #1a1b26; color: #c0caf5; font: 15px/1.5 system-ui, sans-serif; }
  main { padding: 20px 28px; display: flex; flex-direction: column; gap: 18px; }
  header { display: flex; gap: 16px; align-items: baseline; }
  h1 { margin: 0; font-size: 26px; color: #e0e6ff; }
  h2 { margin: 0 0 8px; font-size: 14px; color: #bb9af7; text-transform: lowercase; }
  p { margin: 0; }
  .dim { color: #7a82a6; }
  .failure { color: #f7768e; }
  .row { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 10px; }
  .columns { display: grid; grid-template-columns: 1fr 1fr; gap: 28px; }
  ol { margin: 0; padding-left: 22px; }
  .current { color: #9ece6a; font-weight: 600; }
  .branch { display: flex; gap: 10px; align-items: baseline; flex-wrap: wrap; margin-bottom: 6px; }
  pre { margin: 2px 0; white-space: pre-wrap; font-size: 12px; }
  button { min-height: 34px; padding: 0 12px; border: 1px solid #565f89; border-radius: 6px; background: #24283b; color: inherit; font: inherit; cursor: pointer; }
  button:hover { background: #2f3549; }
  .small { min-height: 22px; padding: 0 6px; font-size: 12px; }
  input { min-height: 34px; padding: 0 10px; border: 1px solid #565f89; border-radius: 6px; background: #16161e; color: inherit; font: inherit; min-width: 280px; }
</style>

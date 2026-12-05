<script lang="ts">
  // The getting-started assistant, direction A of the mockups (0045,
  // slice 2): the frame of ten steps, the welcome, where the catalog lives
  // (step 5), and ready. The other steps come in the next slices; until
  // then the terminal's setup does them.
  import { onMount } from "svelte";
  import { setupState, setupCheck, setupCatalog, setupDone, setupReopen, onSetupProgress } from "../lib/frontier";
  import type { SetupState } from "../lib/bindings/SetupState";
  import type { CatalogChoice } from "../lib/bindings/CatalogChoice";
  import type { Signature } from "../lib/bindings/Signature";

  let { ondone }: { ondone: () => void } = $props();

  let setup = $state<SetupState | null>(null);
  let step = $state<"welcome" | "catalog" | "ready">("welcome");

  // the catalog step
  let where = $state<"local" | "git" | "service">("local");
  let url = $state("");
  let token = $state("");
  let access = $state<{ ok: boolean; text: string } | null>(null);
  let checking = $state(false);
  let address = $state("");
  let name = $state("");
  let mail = $state("");
  let working = $state<null | "browser" | "fetching">(null);
  let browserUrl = $state<string | null>(null);
  let failed = $state<string | null>(null);
  let done = $state<string | null>(null);

  const STEPS = [
    { title: "welcome", now: true },
    { title: "your profile", now: false },
    { title: "sound", now: false },
    { title: "your library, read", now: false },
    { title: "where your catalog lives", now: true },
    { title: "import your library", now: false },
    { title: "playlists you know", now: false },
    { title: "comfort zone", now: false },
    { title: "cover your artists", now: false },
    { title: "ready", now: true },
  ];
  const at = $derived(step === "welcome" ? 1 : step === "catalog" ? 5 : 10);

  function mark(n: number): { mark: string; note: string } {
    if (n === 2) return { mark: "✓", note: setup ? `profile ${setup.profile}` : "" };
    if (!STEPS[n - 1].now) return { mark: "·", note: "later — for now, forkstify in a terminal" };
    if (n < at || (n === 5 && done)) return { mark: "✓", note: n === 5 && done ? done : "" };
    return { mark: n === at ? "●" : "○", note: "" };
  }

  // git signs the catalog's commits: asked only when this computer has no
  // identity of its own
  const unsigned = $derived(!!setup && (!setup.name || !setup.mail) && where !== "service");
  function signature(): Signature | null {
    return unsigned ? { name: name.trim(), mail: mail.trim() } : null;
  }
  const ready = $derived.by(() => {
    if (working || done) return false;
    if (unsigned && (!name.trim() || !mail.trim())) return false;
    if (where === "local") return true;
    if (where === "git") return url.trim() !== "" || !!setup?.gh;
    return address.trim() !== "";
  });

  async function check() {
    checking = true;
    access = null;
    try {
      const found = await setupCheck(url, token.trim() || null);
      access = { ok: true, text: found === "Empty" ? "✓ reachable, empty — the shared catalog will be pushed into it" : "✓ reachable — its catalog will be used" };
    } catch (why) {
      access = { ok: false, text: String(why) };
    } finally {
      checking = false;
    }
  }

  async function go() {
    failed = null;
    working = where === "service" ? "browser" : "fetching";
    const choice: CatalogChoice =
      where === "service" ? { Service: { address: address.trim() } }
      : where === "local" ? { Local: { signature: signature() } }
      : url.trim() ? { Git: { url: url.trim(), token: token.trim() || null, signature: signature() } }
      : { Fork: { signature: signature() } };
    try {
      done = await setupCatalog(choice);
    } catch (why) {
      failed = String(why);
    } finally {
      working = null;
      browserUrl = null;
    }
  }

  async function finish() {
    try {
      await setupDone();
      ondone();
    } catch (why) {
      failed = String(why);
    }
  }

  onMount(() => {
    setupState().then((s) => {
      setup = s;
      name = s.name ?? "";
      mail = s.mail ?? "";
      address = s.service ?? "";
    });
    const off = onSetupProgress((p) => {
      if (p === "Fetching") working = "fetching";
      else { working = "browser"; browserUrl = p.Browser.url; }
    });
    return () => { off.then((unlisten) => unlisten()); };
  });
</script>

<div class="setup">
  <aside>
    <p class="mono meta small">step {at} of 10</p>
    <ol>
      {#each STEPS as s, i}
        {@const m = mark(i + 1)}
        <li class:cur={i + 1 === at} class:later={!s.now && i + 1 !== 2}>
          <span class="mono mark">{m.mark}</span>
          <span><span class="title">{s.title}</span>{#if m.note}<span class="meta small note">{m.note}</span>{/if}</span>
        </li>
      {/each}
    </ol>
  </aside>

  <main>
    {#if step === "welcome"}
      <p class="mono meta">let's get forkstify playing</p>
      <h1>forkstify plays music <em>by branches</em></h1>
      <p>You start from an artist, it plays a few tracks, then offers several directions. You pick one, or let it pick. Either way it tells you why, in one sentence.</p>
      <h2>You need Spotify Premium</h2>
      <p class="meta">forkstify plays through your own Spotify account. A free account can't be used: better to know now than after ten minutes of setup.</p>
      <p class="meta">This first version of the assistant sets up where your catalog lives. Sound, your library and the comfort zone are still set up from forkstify in a terminal.</p>
      <div class="actions"><button class="btn" onclick={() => (step = "catalog")}>start</button></div>

    {:else if step === "catalog"}
      <h1>where should your catalog live?</h1>
      <p class="meta">Your catalog is the artist cards and the links between them: what branches are built from. It starts as a copy of the shared catalog, and it is yours to edit.</p>

      <div class="choices" role="radiogroup" aria-label="where your catalog lives">
        <label class="choice" class:on={where === "local"}>
          <input type="radio" bind:group={where} value="local" disabled={!!working || !!done} />
          <span><strong>on this computer</strong>
            <span class="meta">Nothing to create. It works right away.</span>
          </span>
        </label>

        <label class="choice" class:on={where === "git"}>
          <input type="radio" bind:group={where} value="git" disabled={!!working || !!done} />
          <span><strong>in a git repository of yours</strong>
            <span class="meta">Any host: GitHub, Forgejo, Gitea, your own server. You keep control of the storage and can sync several computers.</span>
          </span>
        </label>
        {#if where === "git" && setup}
          <div class="more">
            <label class="meta small" for="repo">repository address</label>
            <div class="row">
              <input id="repo" class="in mono" type="text" placeholder="git@github.com:you/forkstify-catalog.git" bind:value={url} disabled={!!working || !!done} />
              <button class="btn" onclick={check} disabled={!url.trim() || checking || !!working || !!done}>{checking ? "checking…" : "check access"}</button>
            </div>
            {#if url.trim().startsWith("https://")}
              <label class="meta small" for="token">access token — only if the host asks for one; SSH addresses use your SSH key</label>
              <input id="token" class="in mono" type="password" placeholder="kept on this computer only" bind:value={token} disabled={!!working || !!done} />
            {/if}
            {#if access}<p class="small" class:ok={access.ok} class:warn={!access.ok}>{access.text}</p>{/if}
            {#if !url.trim()}
              <p class="meta small">{setup.gh ? "I don't have one yet: leave the address empty, and forkstify forks the shared catalog on your GitHub account (gh)." : "No repository yet? Create an empty one on your host and paste its address: the shared catalog will be pushed into it."}</p>
            {/if}
          </div>
        {/if}

        <label class="choice" class:on={where === "service"}>
          <input type="radio" bind:group={where} value="service" disabled={!!working || !!done} />
          <span><strong>on a forkstify service</strong>
            <span class="meta">An account, and sync with nothing to manage. You sign in in your browser: no password goes through forkstify.</span>
          </span>
        </label>
        {#if where === "service"}
          <div class="more">
            <label class="meta small" for="service">the service's address</label>
            <input id="service" class="in mono" type="text" placeholder="https://…" bind:value={address} disabled={!!working || !!done} />
          </div>
        {/if}
      </div>

      {#if unsigned && !done}
        <div class="more">
          <p class="meta small">forkstify saves your catalog's changes with git, which signs them. This computer has no git identity yet: it is written in the catalog only.</p>
          <div class="row">
            <input class="in" type="text" placeholder="your name" aria-label="your name" bind:value={name} disabled={!!working} />
            <input class="in" type="email" placeholder="your email" aria-label="your email" bind:value={mail} disabled={!!working} />
          </div>
        </div>
      {/if}

      <p class="meta small">You can change your mind later without losing anything.</p>

      {#if working === "browser"}
        <div class="status">
          <p class="mono">waiting for your browser…</p>
          <p class="meta small">The service's sign-in page has opened in your browser. Sign in or create your account there, then come back here.</p>
          {#if browserUrl}<p class="small"><button class="link" onclick={() => setupReopen()}>open the page again</button></p>{/if}
        </div>
      {:else if working === "fetching"}
        <p class="mono status">getting the shared catalog…</p>
      {:else if done}
        <div class="status"><p class="mono ok">✓ your catalog is ready</p><p class="meta small">{done}</p></div>
      {/if}
      {#if failed}<p class="warn status">{failed}</p>{/if}

      <div class="actions">
        {#if done}
          <button class="btn" onclick={() => (step = "ready")}>continue</button>
        {:else}
          <button class="btn" onclick={go} disabled={!ready}>use this and get the shared catalog</button>
        {/if}
      </div>

    {:else}
      <h1>you're ready</h1>
      <p>Your catalog: {done}.</p>
      <p class="meta">If forkstify has never played on this computer, it will ask you to connect Spotify from your phone, in a terminal, the first time — the assistant's sound step comes next.</p>
      {#if failed}<p class="warn">{failed}</p>{/if}
      <div class="actions"><button class="btn" onclick={finish}>open forkstify</button></div>
    {/if}
  </main>
</div>

<style>
  .setup { min-height: 100vh; display: flex; background: var(--surface-terminal); }
  aside { width: 260px; flex-shrink: 0; padding: var(--space-9) var(--space-6); border-right: var(--border-panel); background: var(--surface-panel); }
  ol { list-style: none; margin: var(--space-5) 0 0; padding: 0; display: flex; flex-direction: column; gap: var(--space-3); }
  li { display: flex; gap: var(--space-3); color: var(--text-primary); }
  li.cur .title { color: var(--text-bright); }
  li.later { color: var(--text-dim); }
  .mark { width: 1.2em; flex-shrink: 0; }
  .note { display: block; }
  main { flex-grow: 1; max-width: 680px; padding: var(--space-9); display: flex; flex-direction: column; gap: var(--space-5); }
  h1 { font-size: var(--text-2xl); color: var(--text-bright); margin: 0; font-weight: normal; }
  h1 em { color: var(--role-branch); font-style: normal; }
  h2 { font-size: var(--text-lg); color: var(--text-bright); margin: var(--space-5) 0 0; font-weight: normal; }
  p { margin: 0; }
  .choices { display: flex; flex-direction: column; gap: var(--space-3); }
  .choice { display: flex; gap: var(--space-5); padding: var(--space-5); border: 1px solid var(--text-dim); border-radius: 6px; cursor: pointer; }
  .choice.on { border-color: var(--role-catalog); background: var(--surface-raised); }
  .choice > span { display: flex; flex-direction: column; gap: var(--space-1); }
  .choice strong { color: var(--text-bright); font-weight: normal; }
  .more { display: flex; flex-direction: column; gap: var(--space-3); padding: 0 var(--space-5); }
  .row { display: flex; gap: var(--space-3); }
  .in { flex-grow: 1; min-height: 44px; padding: 0 var(--space-5); border: 1px solid var(--text-dim); border-radius: 6px;
    background: var(--surface-terminal); color: var(--text-primary); font: inherit; }
  .status { display: flex; flex-direction: column; gap: var(--space-2); }
  .actions { margin-top: var(--space-5); }
  .btn:disabled { opacity: .4; cursor: default; }
  .link { color: var(--role-catalog); }
  .link:hover { opacity: .5; }
  .ok { color: var(--role-playing); }
  .warn { color: var(--role-danger); }
</style>

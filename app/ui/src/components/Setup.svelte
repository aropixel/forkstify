<script lang="ts">
  // The getting-started assistant, direction A of the mockups (0045): the
  // frame of ten steps, the welcome, the sound (step 3), reading the
  // library (step 4), where the catalog lives (step 5), the library
  // imported (6), the playlists that count (7), the comfort zone (8), the
  // cards of the artists played most (9), and ready. With `only`, one step
  // redone on its own from the settings' setup page (B), the session open.
  import { onMount } from "svelte";
  import { setupState, setupCheck, setupCatalog, setupDone, setupReopen, onSetupProgress,
    setupSoundPhone, setupSoundBrowser, setupLibrary, setupCancel, setupImport, setupPlaylists,
    setupCountPlaylists, setupComfort, setupCoverage, setupCover, send } from "../lib/frontier";
  import { COMFORT } from "../lib/wording";
  import type { LibraryAccess } from "../lib/bindings/LibraryAccess";
  import type { Imported } from "../lib/bindings/Imported";
  import type { PlaylistChoice } from "../lib/bindings/PlaylistChoice";
  import type { CoverageView } from "../lib/bindings/CoverageView";
  import type { Covered } from "../lib/bindings/Covered";
  import type { SetupState } from "../lib/bindings/SetupState";
  import type { CatalogChoice } from "../lib/bindings/CatalogChoice";
  import type { Signature } from "../lib/bindings/Signature";

  type Step = "welcome" | "sound" | "library" | "catalog" | "import" | "playlists" | "comfort" | "coverage" | "ready";
  let { ondone = () => {}, only = null, onback = () => {} }: { ondone?: () => void; only?: Step | null; onback?: () => void } = $props();

  let setup = $state<SetupState | null>(null);
  let step = $state<Step>("welcome");
  let skipped = $state<Record<number, boolean>>({});

  // step 3, the sound: the phone's way runs as soon as the step shows
  let sound = $state<"waiting" | "browser" | "hidden" | "failed" | "connected">("waiting");
  let soundWho = $state<string | null>(null);
  let soundWhy = $state<string | null>(null);
  // step 4, reading the library
  let data = $state<"idle" | "waiting" | "ok" | "denied" | "failed">("idle");
  let account = $state<LibraryAccess | null>(null);
  let dataWhy = $state<string | null>(null);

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

  // step 6, the import
  let imp = $state<"idle" | "running" | "cancelled" | "failed" | "done">("idle");
  let bars = $state<Record<string, { done: number; total: number }>>({});
  let imported = $state<Imported | null>(null);
  let impWhy = $state<string | null>(null);
  // step 7, the playlists
  let lists = $state<PlaylistChoice[]>([]);
  let pl = $state<"loading" | "choosing" | "counting" | "failed">("loading");
  let plWhy = $state<string | null>(null);
  let counting = $state<{ source: string; done: number; total: number } | null>(null);
  let counted = $state<number | null>(null);
  // step 8, the comfort zone
  let comfort = $state(3);
  // step 9, the coverage
  let cov = $state<CoverageView | null>(null);
  let covState = $state<"loading" | "idle" | "running" | "vectorizing" | "stopped" | "done" | "failed">("loading");
  let covDone = $state(0);
  let covFailed = $state<{ at: number; why: string }[]>([]);
  let covered = $state<Covered | null>(null);
  let covWhy = $state<string | null>(null);

  const STEPS = [
    { title: "welcome", now: true },
    { title: "your profile", now: false },
    { title: "sound", now: true },
    { title: "your library, read", now: true },
    { title: "where your catalog lives", now: true },
    { title: "import your library", now: true },
    { title: "playlists you know", now: true },
    { title: "comfort zone", now: true },
    { title: "cover your artists", now: true },
    { title: "ready", now: true },
  ];
  const AT: Record<Step, number> = { welcome: 1, sound: 3, library: 4, catalog: 5, import: 6, playlists: 7, comfort: 8, coverage: 9, ready: 10 };
  const at = $derived(AT[step]);

  function mark(n: number): { mark: string; note: string } {
    if (n === 2) return { mark: "✓", note: setup ? `profile ${setup.profile}` : "" };
    if (!STEPS[n - 1].now) return { mark: "·", note: "later — for now, forkstify in a terminal" };
    if (skipped[n] && n !== at) return { mark: "–", note: "skipped" };
    if (n === 3 && sound === "connected") return { mark: "✓", note: soundWho ?? "" };
    if (n === 4 && (data === "ok" || data === "denied")) return { mark: data === "ok" ? "✓" : "–", note: data === "ok" ? "authorized" : "declined" };
    if (n === 5 && done) return { mark: "✓", note: done };
    if (n === 6 && imported) return { mark: "✓", note: `${fmt(imported.artists)} artists` };
    if (n === 7 && counted !== null) return { mark: "✓", note: `${counted} playlists` };
    if (n === 8 && n < at) return { mark: "✓", note: `${comfort} · ${COMFORT[comfort]}` };
    if (n === 9 && covered) return { mark: "✓", note: `${covered.made} cards` };
    if (n < at) return { mark: "✓", note: "" };
    return { mark: n === at ? "●" : "○", note: "" };
  }

  // --- step 3 ---

  function listenForPhone() {
    sound = "waiting";
    soundWhy = null;
    setupSoundPhone()
      .then((who) => { sound = "connected"; soundWho = who; })
      .catch((why) => {
        if (String(why) === "stopped") return;
        sound = "failed";
        soundWhy = String(why);
      });
  }

  function soundThroughBrowser() {
    sound = "browser";
    soundWhy = null;
    setupSoundBrowser()
      .then((who) => { sound = "connected"; soundWho = who; })
      .catch((why) => {
        if (String(why) === "stopped") return;
        sound = "failed";
        soundWhy = String(why);
      });
  }

  // --- step 4 ---

  function askLibrary() {
    if (data === "waiting") { setupReopen(); return; }
    data = "waiting";
    dataWhy = null;
    setupLibrary()
      .then((a) => { account = a; data = "ok"; })
      .catch((why) => {
        if (String(why) === "stopped") return;
        if (String(why) === "declined") { data = "denied"; return; }
        data = "failed";
        dataWhy = String(why);
      });
  }

  const fmt = (n: number) => n.toLocaleString("en-US");
  /** Reading the library is authorized: steps 6, 7 and 9 can work. */
  const readable = $derived(data === "ok" || !!setup?.library);
  /** The library is imported, now or before. */
  const harvested = $derived(imp === "done" || !!setup?.harvested);

  // --- step 6 ---

  function importLibrary() {
    imp = "running";
    impWhy = null;
    bars = {};
    setupImport()
      .then((i) => { imported = i; imp = "done"; })
      .catch((why) => {
        if (String(why) === "stopped") { if (imp === "running") imp = "cancelled"; return; }
        imp = "failed";
        impWhy = String(why);
      });
  }

  function stopImport() {
    imp = "cancelled";
    setupCancel();
  }

  const SOURCES = ["liked tracks", "liked albums", "followed artists"];
  function bar(source: string): { text: string; pct: number; full: boolean } {
    const b = bars[source];
    if (!b) return { text: imp === "done" ? "✓" : "", pct: imp === "done" ? 100 : 0, full: imp === "done" };
    const full = imp === "done" || (b.total > 0 && b.done >= b.total);
    if (b.total === 0) return { text: (full ? "✓ " : "") + fmt(b.done), pct: full ? 100 : 50, full };
    return { text: full ? `✓ ${fmt(b.total)}` : `${fmt(b.done)} of ${fmt(b.total)}`, pct: Math.round((100 * b.done) / b.total), full };
  }

  // --- step 7 ---

  function listPlaylists() {
    pl = "loading";
    plWhy = null;
    setupPlaylists()
      .then((found) => { lists = found; pl = "choosing"; })
      .catch((why) => { pl = "failed"; plWhy = String(why); });
  }

  const ticked = $derived(lists.filter((p) => p.ticked));
  const OWNER: Record<string, string> = { you: "you", spotify: "Spotify", "someone else": "someone else" };

  function countPlaylists() {
    pl = "counting";
    counting = null;
    setupCountPlaylists(lists)
      .then((n) => { counted = n; pl = "choosing"; go_to("comfort"); })
      .catch((why) => {
        pl = "choosing";
        if (String(why) === "stopped") return;
        plWhy = String(why);
      });
  }

  // --- step 8 ---

  const LINES = [
    "Anything in the catalog can come up, known or not.",
    "Almost everything it picks will be new to you.",
    "Mostly new, anchored by names you know.",
    "As much familiar as new.",
    "Mostly what you know, with a new name now and then.",
    "It stays inside what you already know.",
  ];

  // --- step 9 ---

  function readCoverage() {
    covState = "loading";
    covWhy = null;
    setupCoverage()
      .then((c) => { cov = c; covState = "idle"; })
      .catch((why) => { covState = "failed"; covWhy = String(why); });
  }

  function makeCards() {
    covState = "running";
    covWhy = null;
    covered = null;
    setupCover()
      .then((c) => {
        covered = c;
        covState = c.stopped ? "stopped" : "done";
        // the session open behind reads the new cards
        if (only && c.made > 0) send("ReloadCatalog");
      })
      .catch((why) => { covState = "failed"; covWhy = String(why); });
  }

  function cardMark(i: number): string {
    if (covFailed.some((f) => f.at === i)) return "✕";
    if (i < covDone) return "✓";
    return i === covDone && covState === "running" ? "…" : "·";
  }

  /** A step shows: what it starts on its own. */
  function enter(next: Step) {
    step = next;
    if (next === "sound") listenForPhone();
    if (next === "playlists" && readable && harvested) listPlaylists();
    if (next === "coverage" && harvested) readCoverage();
  }

  /** One step redone: back to the setup page, what waits stopped. */
  function leave() {
    setupCancel();
    onback();
  }

  /** Move on: what waits stops, the steps already done are passed. */
  function go_to(next: Step) {
    if (only) { leave(); return; }
    setupCancel();
    if (next === "sound" && setup?.sound) next = "library";
    if (next === "library" && setup?.library) next = "catalog";
    if (next === "catalog" && setup?.catalog) next = "import";
    enter(next);
  }

  const NEXT: Record<Step, Step> = { welcome: "sound", sound: "library", library: "catalog", catalog: "import", import: "playlists", playlists: "comfort", comfort: "coverage", coverage: "ready", ready: "ready" };
  function skip() {
    skipped = { ...skipped, [at]: true };
    go_to(NEXT[step]);
  }

  function setComfort() {
    // the session is open behind the setup page: it takes the dial itself
    if (only) send({ Comfort: { value: comfort } });
    else setupComfort(comfort);
    go_to("coverage");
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
      comfort = s.comfort;
      if (only) enter(only);
    });
    const off = onSetupProgress((p) => {
      if (p === "Fetching") working = "fetching";
      else if (p === "Vectorizing") covState = "vectorizing";
      else if ("Browser" in p) { if (step === "catalog") { working = "browser"; browserUrl = p.Browser.url; } }
      else if ("Harvest" in p) {
        if (step === "import") bars = { ...bars, [p.Harvest.source]: { done: p.Harvest.done, total: p.Harvest.total } };
        else counting = p.Harvest;
      }
      else if ("Card" in p) {
        covDone = p.Card.done;
        if (p.Card.done === 0) covFailed = [];
        const why = p.Card.failed;
        if (why) covFailed = [...covFailed, { at: p.Card.done - 1, why }];
      }
    });
    return () => { setupCancel(); off.then((unlisten) => unlisten()); };
  });
</script>

<div class="setup" class:only>
  {#if !only}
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
  {/if}

  <main>
    {#if only}<p><button class="link small" onclick={leave}>← back to setup</button></p>{/if}
    {#if step === "welcome"}
      <p class="mono meta">let's get forkstify playing</p>
      <h1>forkstify plays music <em>by branches</em></h1>
      <p>You start from an artist, it plays a few tracks, then offers several directions. You pick one, or let it pick. Either way it tells you why, in one sentence.</p>
      <h2>You need Spotify Premium</h2>
      <p class="meta">forkstify plays through your own Spotify account. A free account can't be used: better to know now than after ten minutes of setup.</p>
      <div class="actions"><button class="btn" onclick={() => go_to("sound")}>start</button></div>

    {:else if step === "sound"}
      <h1>connect Spotify for sound</h1>
      <p class="meta">forkstify becomes one of your Spotify devices, like a speaker. You choose it from your phone: nothing to type, and no password ever goes through forkstify.</p>
      <div class="phone-way">
        <div class="phone" aria-label="what you will see on your phone">
          <span class="meta small">on your phone · connect to a device</span>
          <span class="dev">this phone</span>
          <span class="dev mine" class:on={sound === "connected"}>{setup?.device ?? "forkstify"}</span>
          <span class="dev">living room speaker</span>
        </div>
        <ol class="how">
          <li><span class="mono n">1</span> Open <strong>Spotify</strong> on your phone</li>
          <li><span class="mono n">2</span> Tap the <strong>devices</strong> icon</li>
          <li><span class="mono n">3</span> Choose <strong>{setup?.device ?? "forkstify"}</strong></li>
        </ol>
      </div>
      {#if sound === "waiting"}
        <div class="status" role="status">
          <p class="mono">waiting for your phone…</p>
          <p class="small row"><button class="link" onclick={() => (sound = "hidden")}>my phone doesn't show forkstify</button><button class="link" onclick={soundThroughBrowser}>use the browser instead</button></p>
        </div>
      {:else if sound === "browser"}
        <div class="status" role="status">
          <p class="mono">waiting for your browser…</p>
          <p class="meta small">A Spotify page has opened in your browser. Approve it there, then come back here.</p>
          <p class="small row"><button class="link" onclick={() => setupReopen()}>open the page again</button><button class="link" onclick={listenForPhone}>back to the phone way</button></p>
        </div>
      {:else if sound === "hidden"}
        <div class="status">
          <h2>Your phone doesn't show forkstify?</h2>
          <p class="meta">Two usual reasons. Your phone and this computer are not on the same Wi-Fi. Or this computer blocks incoming connections: Windows asks “Allow access?” the first time forkstify opens, and some Linux firewalls block it without asking.</p>
          <p class="meta">You don't have to fix it: the browser way works without it.</p>
          <p class="row"><button class="btn" onclick={soundThroughBrowser}>connect through the browser</button><button class="link" onclick={() => (sound = "waiting")}>keep waiting for my phone</button></p>
        </div>
      {:else if sound === "failed"}
        <div class="status" role="alert">
          <h2 class="warn">Spotify didn't answer</h2>
          <p class="meta">Nothing was changed. Check that this computer is online, then try again.</p>
          {#if soundWhy}<p class="meta small mono">{soundWhy}</p>{/if}
          <p class="row"><button class="btn" onclick={listenForPhone}>try again</button><button class="link" onclick={soundThroughBrowser}>use the browser instead</button></p>
        </div>
      {:else}
        <div class="status" role="status">
          <p class="mono ok">✓ connected as {soundWho}</p>
          <p class="meta small">{setup?.device} is now one of your Spotify devices. You can put your phone down.</p>
        </div>
      {/if}
      <div class="actions"><button class="btn" onclick={() => go_to("library")} disabled={sound !== "connected"}>{only ? "done" : "continue"}</button></div>

    {:else if step === "library"}
      <h1>let forkstify read your library</h1>
      <p>One authorization, in your browser. forkstify reads your liked tracks, liked albums, followed artists and playlists <strong>to know what you already know</strong>. That is what lets it tell familiar from new.</p>
      <p class="meta">It only reads. It never posts, never follows, never changes a playlist.</p>
      {#if data === "idle"}
        <div class="actions"><button class="btn" onclick={askLibrary}>open my browser</button></div>
      {:else if data === "waiting"}
        <div class="status" role="status">
          <p class="mono">waiting for your browser…</p>
          <p class="meta small">A Spotify page has opened. Approve it there, then come back here.</p>
          <p class="small"><button class="link" onclick={() => setupReopen()}>open the page again</button></p>
        </div>
      {:else if data === "ok"}
        <div class="status" role="status">
          <p class="mono ok">✓ authorized{account ? ` · ${account.name}` : ""}</p>
          <p class="meta small">forkstify can read your library. You can withdraw this at any time from your Spotify account page.</p>
        </div>
        {#if account && !account.premium}
          <div class="status" role="alert">
            <h2 class="warn">This account is on Spotify Free</h2>
            <p class="meta">Spotify only lets apps like forkstify play music with Premium. Nothing is wrong on your side, and nothing was changed on your account.</p>
          </div>
        {/if}
      {:else if data === "denied"}
        <div class="status" role="alert">
          <h2 class="warn">You declined on Spotify's page</h2>
          <p class="meta">That's allowed. Without it forkstify can't tell what you already know, so every artist will count as new and the comfort zone will have little to work with. Sound is not affected.</p>
          <p><button class="btn" onclick={askLibrary}>ask again</button></p>
        </div>
      {:else}
        <div class="status" role="alert">
          <h2 class="warn">Spotify didn't answer</h2>
          {#if dataWhy}<p class="meta small mono">{dataWhy}</p>{/if}
          <p><button class="btn" onclick={askLibrary}>try again</button></p>
        </div>
      {/if}
      <div class="actions">
        {#if data !== "ok" && data !== "denied"}{#if !only}<button class="link" onclick={skip}>skip for now</button>{/if}{/if}
        <button class="btn" onclick={() => go_to("catalog")} disabled={data !== "ok" && data !== "denied"}>{only ? "done" : "continue"}</button>
      </div>

    {:else if step === "import"}
      <h1>import your Spotify library</h1>
      <p>What you liked and who you follow become “what you know”. About 2 minutes for 5,000 tracks. You can stop at any time.</p>
      <p class="meta"><strong>Stays on this computer.</strong> What comes from Spotify is never published, not even if you share your catalog later.</p>
      {#if !readable}
        <div class="status" role="alert">
          <h2 class="warn">Reading your library is not authorized</h2>
          <p class="meta">There is nothing to import without it: go back to step 4, or skip. Every artist will count as new until then.</p>
          <p><button class="btn" onclick={() => go_to("library")}>back to step 4</button></p>
        </div>
      {:else}
        <div class="box">
          {#each SOURCES as source}
            {@const b = bar(source)}
            <div class="bar-row">
              <div class="row between"><span>{source}</span><span class="mono small">{b.text}</span></div>
              <div class="bar" class:full={b.full}><span style="width: {b.pct}%"></span></div>
            </div>
          {/each}
        </div>
        {#if imp === "idle"}
          {#if setup?.harvested}<p class="meta small">Imported before, on {setup.harvested}. Importing again replaces it.</p>{/if}
          <div class="actions"><button class="btn" onclick={importLibrary}>import my library</button></div>
        {:else if imp === "running"}
          <p class="row" role="status"><span class="mono">importing…</span><button class="btn" onclick={stopImport}>stop</button></p>
        {:else if imp === "cancelled"}
          <p class="row" role="status"><span>Stopped. Nothing was changed{setup?.harvested ? ": your previous import stays" : ""}.</span><button class="btn" onclick={importLibrary}>start again</button></p>
        {:else if imp === "failed"}
          <div class="status" role="alert">
            <h2 class="warn">Spotify stopped answering on the way</h2>
            <p class="meta">Nothing was changed. Check that this computer is online, then try again.</p>
            {#if impWhy}<p class="meta small mono">{impWhy}</p>{/if}
            <p><button class="btn" onclick={importLibrary}>try again</button></p>
          </div>
        {:else if imported}
          <div class="status" role="status">
            <p class="mono ok">✓ imported</p>
            <p class="meta small">forkstify now knows {fmt(imported.artists)} artists from your library.</p>
          </div>
        {/if}
      {/if}
      <div class="actions">
        {#if imp !== "done"}{#if !only}<button class="link" onclick={skip}>skip for now</button>{/if}{/if}
        <button class="btn" onclick={() => go_to("playlists")} disabled={imp !== "done"}>{only ? "done" : "continue"}</button>
      </div>

    {:else if step === "playlists"}
      <h1>which playlists count as known?</h1>
      <p>Tracks in the playlists you check count as music you know, like your liked tracks. Leave out the ones you only follow out of curiosity.</p>
      {#if !readable || !harvested}
        <p class="meta">{readable ? "Import your library first (step 6): the playlists add to it." : "Reading your library is not authorized (step 4)."}</p>
      {:else if pl === "loading"}
        <p class="mono" role="status">listing your playlists…</p>
      {:else if pl === "failed" && lists.length === 0}
        <div class="status" role="alert">
          <h2 class="warn">Spotify didn't answer</h2>
          {#if plWhy}<p class="meta small mono">{plWhy}</p>{/if}
          <p><button class="btn" onclick={listPlaylists}>try again</button></p>
        </div>
      {:else}
        <div class="lists" role="group" aria-label="your playlists">
          <div class="pl head meta small" aria-hidden="true"><span></span><span>playlist</span><span>tracks</span><span>by</span></div>
          {#each lists as p}
            <button role="checkbox" aria-checked={p.ticked} class="pl" class:on={p.ticked} disabled={pl === "counting"} onclick={() => (p.ticked = !p.ticked)}>
              <span class="chk mono" aria-hidden="true">{p.ticked ? "✓" : ""}</span><span class="mono name">{p.name}</span><span class="mono small">{fmt(p.tracks)}</span><span class="small meta">{OWNER[p.owner] ?? p.owner}</span>
            </button>
          {:else}
            <p class="meta">You have no playlists.</p>
          {/each}
        </div>
        <p><strong>{ticked.length} playlists count as known · {fmt(ticked.reduce((n, p) => n + p.tracks, 0))} tracks</strong> <span class="meta">· your choice is remembered for next time.</span></p>
        {#if pl === "counting"}
          <p class="mono" role="status">counting{counting ? ` ${counting.source} · ${fmt(counting.done)} of ${fmt(counting.total)}` : "…"}</p>
        {/if}
        {#if plWhy}<p class="warn small">{plWhy}</p>{/if}
      {/if}
      <div class="actions">
        {#if !only}<button class="link" onclick={skip}>skip for now</button>{/if}
        <button class="btn" onclick={countPlaylists} disabled={!readable || !harvested || pl !== "choosing"}>{only ? "done" : "continue"}</button>
      </div>

    {:else if step === "comfort"}
      <h1>how far may it go on its own?</h1>
      <p>When a fork comes and you don't choose, <strong>forkstify chooses on its own</strong>. The comfort zone says how close to what you know it has to stay. You can change it at any moment while listening.</p>
      <div class="box" role="group" aria-label="comfort zone">
        <div class="row between"><span class="meta">comfort zone</span><span class="mono dial-word">{comfort} · {COMFORT[comfort]}</span></div>
        <div class="cells">
          {#each COMFORT as word, n}
            <button class="cell mono" class:fill={n <= comfort} class:cur={n === comfort} aria-label="comfort {n}, {word}" aria-pressed={n === comfort} onclick={() => (comfort = n)}><span class="cbar"></span>{n}</button>
          {/each}
        </div>
        <div class="row between small meta"><span>0 · {COMFORT[0]}</span><span>5 · {COMFORT[5]}</span></div>
        <p>{LINES[comfort]}</p>
      </div>
      <div class="actions"><button class="btn" onclick={setComfort}>{only ? "done" : "continue"}</button></div>

    {:else if step === "coverage"}
      <h1>cover the artists you play most</h1>
      {#if !harvested}
        <p class="meta">Import your library first (step 6): the cards to make come from it.</p>
      {:else if covState === "loading"}
        <p class="mono" role="status">looking at your catalog…</p>
      {:else if covState === "failed" && !cov}
        <div class="status" role="alert">
          <h2 class="warn">That didn't work</h2>
          {#if covWhy}<p class="meta small mono">{covWhy}</p>{/if}
          <p><button class="btn" onclick={readCoverage}>try again</button></p>
        </div>
      {:else if cov}
        {@const n = cov.missing.length}
        <p>A branch can only start from an artist that has a card. <strong>{cov.top_with} of your {cov.top} most present artists already have one.</strong>
          {#if n > 0}forkstify can create {n} more cards to cover the rest, about 3 seconds each.{/if}</p>
        {#if n === 0}
          <p class="mono ok">✓ every artist you play often has a card</p>
        {:else if covState === "idle"}
          {#if cov.more > 0}<p class="meta small">{cov.more} more after these, for another time.</p>{/if}
          <div class="actions"><button class="btn" onclick={makeCards}>create {n} cards</button></div>
        {:else}
          <div class="box">
            <div class="row between">
              <h2 class="box-t">{covState === "running" ? "creating cards…" : covState === "vectorizing" ? `vectorizing${cov.model_cached ? "…" : " — the first time, the model downloads (241 MB)"}` : covState === "stopped" ? `stopped · ${covered?.made ?? 0} cards kept` : covState === "done" ? `✓ ${covered?.made ?? 0} cards created` : "stopped"}</h2>
              <span class="mono small">{covDone} of {n}</span>
            </div>
            <div class="bar" class:full={covDone >= n}><span style="width: {Math.round((100 * covDone) / n)}%"></span></div>
            <div class="names">
              {#each cov.missing as name, i}
                <span class="mono small" class:ok={cardMark(i) === "✓"} class:warn={cardMark(i) === "✕"}><span aria-hidden="true">{cardMark(i)}</span> {name}</span>
              {/each}
            </div>
            {#if covState === "running"}
              <p class="row"><button class="btn" onclick={() => setupCancel()}>stop here</button><span class="meta small">cards already created are kept</span></p>
            {:else if covState === "stopped"}
              <p class="row"><button class="btn" onclick={makeCards}>create the rest</button><span class="meta small">or continue: you can do it later from setup, in the header</span></p>
            {/if}
            {#each covFailed as f}<p class="meta small">✕ {f.why}</p>{/each}
            {#if covered?.note}<p class="warn small">{covered.note}</p>{/if}
            {#if covWhy}<p class="warn small">{covWhy}</p>{/if}
          </div>
        {/if}
      {/if}
      <div class="actions">
        {#if covState !== "done" && covState !== "stopped" && (cov?.missing.length ?? 1) > 0}{#if !only}<button class="link" onclick={skip}>skip for now</button>{/if}{/if}
        <button class="btn" onclick={() => go_to("ready")}
          disabled={covState === "running" || covState === "vectorizing" || (harvested && covState !== "done" && covState !== "stopped" && (cov?.missing.length ?? 1) > 0)}>{only ? "done" : "continue"}</button>
      </div>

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
          <button class="btn" onclick={() => go_to("import")}>{only ? "done" : "continue"}</button>
        {:else}
          <button class="btn" onclick={go} disabled={!ready}>use this and get the shared catalog</button>
        {/if}
      </div>

    {:else}
      <h1>you're ready</h1>
      <dl class="summary">
        <dt class="meta">sound</dt><dd>{soundWho ? `connected · ${soundWho}` : "connected"}</dd>
        <dt class="meta">library access</dt><dd class:meta={!readable}>{data === "denied" ? "declined" : skipped[4] ? "skipped" : account ? `authorized · ${account.name}` : "authorized"}</dd>
        <dt class="meta">catalog</dt><dd>{done ?? "ready"}</dd>
        <dt class="meta">what you know</dt><dd class:meta={!harvested}>{imported ? `${fmt(imported.artists)} artists` : harvested ? `imported on ${setup?.harvested}` : "skipped"}{counted !== null ? ` · ${counted} playlists` : ""}</dd>
        <dt class="meta">comfort zone</dt><dd>{comfort} · {COMFORT[comfort]}</dd>
        <dt class="meta">coverage</dt><dd class:meta={!covered}>{covered ? `${covered.made} cards created for your most played artists` : cov && cov.missing.length === 0 ? "every artist you play often has a card" : "skipped"}</dd>
      </dl>
      <p class="meta small">Anything skipped can be done later from setup, in the header.</p>
      {#if failed}<p class="warn">{failed}</p>{/if}
      <div class="actions"><button class="btn" onclick={finish}>open forkstify</button></div>
    {/if}
  </main>
</div>

<style>
  .setup { min-height: 100vh; display: flex; background: var(--surface-terminal); }
  .setup.only { min-height: 0; }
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
  .status h2 { margin: 0; }
  .row { display: flex; gap: var(--space-5); flex-wrap: wrap; align-items: center; }
  .phone-way { display: flex; gap: var(--space-9); align-items: flex-start; flex-wrap: wrap; }
  .phone { width: 236px; box-sizing: border-box; padding: var(--space-6) var(--space-5); border: 2px solid var(--text-dim); border-radius: 26px;
    display: flex; flex-direction: column; gap: var(--space-2); }
  .dev { padding: var(--space-2) var(--space-5); color: var(--text-meta); }
  .dev.mine { color: var(--text-bright); border: 1px solid var(--role-catalog); border-radius: 6px; }
  .dev.mine.on { color: var(--role-playing); border-color: var(--role-playing); }
  .how { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: var(--space-5); flex: 1 1 260px; }
  .how .n { display: inline-block; width: 1.6em; color: var(--role-catalog); }
  .summary { display: grid; grid-template-columns: max-content 1fr; gap: var(--space-2) var(--space-6); margin: 0; }
  .summary dd { margin: 0; }
  .actions { margin-top: var(--space-5); display: flex; gap: var(--space-6); align-items: center; justify-content: flex-end; }
  .between { justify-content: space-between; }
  .box { display: flex; flex-direction: column; gap: var(--space-5); padding: var(--space-6); border: 1px solid var(--text-dim); border-radius: 6px; }
  .box-t { margin: 0; font-size: var(--text-cell); }
  .bar-row { display: flex; flex-direction: column; gap: var(--space-2); }
  .bar { height: 4px; background: var(--surface-raised); border-radius: 2px; overflow: hidden; }
  .bar span { display: block; height: 100%; background: var(--role-catalog); transition: width .3s; }
  .bar.full span { background: var(--role-playing); }
  .lists { display: flex; flex-direction: column; max-height: 360px; overflow-y: auto; }
  .pl { display: grid; grid-template-columns: 2em 1fr 5em 8em; gap: var(--space-3); align-items: center; min-height: 40px;
    padding: 0 var(--space-3); text-align: left; background: none; border: none; border-bottom: 1px solid var(--surface-raised); color: var(--text-meta); cursor: pointer; }
  .pl.head { cursor: default; min-height: 32px; }
  .pl.on { color: var(--text-primary); }
  .pl .name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .chk { width: 1.2em; height: 1.2em; border: 1px solid var(--text-dim); border-radius: 3px; display: inline-flex; align-items: center; justify-content: center; }
  .pl.on .chk { background: var(--role-comfort); border-color: var(--role-comfort); color: var(--text-on-accent); }
  .dial-word { font-size: var(--text-lg); font-weight: 700; color: var(--role-comfort); }
  .cells { display: grid; grid-template-columns: repeat(6, 1fr); gap: var(--space-2); }
  .cell { display: flex; flex-direction: column; gap: var(--space-2); align-items: center; min-height: 44px; background: none; border: none; color: var(--text-meta); cursor: pointer; }
  .cbar { width: 100%; height: 10px; border-radius: 3px; background: var(--surface-raised); }
  .cell.fill .cbar { background: var(--role-comfort); }
  .cell.cur { color: var(--role-comfort); font-weight: 700; }
  .names { display: grid; grid-template-columns: repeat(auto-fill, minmax(180px, 1fr)); gap: var(--space-2) var(--space-5); color: var(--text-meta); }
  .btn:disabled { opacity: .4; cursor: default; }
  .link { color: var(--role-catalog); }
  .link:hover { opacity: .5; }
  .ok { color: var(--role-playing); }
  .warn { color: var(--role-danger); }
</style>

<script lang="ts">
  // The getting-started assistant, direction A of the mockups (0045): the
  // rail of ten steps, the welcome, the sound (step 3), reading the
  // library (step 4), where the catalog lives (step 5), the library
  // imported (6), the playlists that count (7), the comfort zone (8), the
  // cards of the artists played most (9), and ready — the mockup's frame:
  // a kicker, the step, a footer with back, skip and continue. A step done
  // before shows as done. With `only`, one step redone on its own from the
  // settings' setup page (B), the session open.
  import { onMount } from "svelte";
  import { setupState, setupCheck, setupCatalog, setupDone, setupReopen, onSetupProgress,
    setupSoundPhone, setupSoundBrowser, setupLibrary, setupCancel, setupImport, setupPlaylists,
    setupCountPlaylists, setupComfort, setupCoverage, setupCover, send } from "../lib/frontier";
  import { COMFORT } from "../lib/wording";
  import type { LibraryAccess } from "../lib/bindings/LibraryAccess";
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

  // step 5, the catalog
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
  let artists = $state<number | null>(null);
  let before = $state<string | null>(null);
  let impWhy = $state<string | null>(null);
  // step 7, the playlists
  let lists = $state<PlaylistChoice[]>([]);
  let pl = $state<"idle" | "loading" | "choosing" | "counting" | "failed">("idle");
  let plWhy = $state<string | null>(null);
  let counting = $state<{ source: string; done: number; total: number } | null>(null);
  let counted = $state<number | null>(null);
  // step 8, the comfort zone
  let comfort = $state(3);
  // step 9, the coverage
  let cov = $state<CoverageView | null>(null);
  let covState = $state<"idle" | "loading" | "ready" | "running" | "vectorizing" | "stopped" | "done" | "failed">("idle");
  let covDone = $state(0);
  let covFailed = $state<{ at: number; why: string }[]>([]);
  let covered = $state<Covered | null>(null);
  let covWhy = $state<string | null>(null);

  const TITLES = ["welcome", "your profile", "sound", "library access", "your catalog", "your library", "your playlists", "comfort zone", "coverage", "first listen"];
  const ORDER: Step[] = ["welcome", "sound", "library", "catalog", "import", "playlists", "comfort", "coverage", "ready"];
  const AT: Record<Step, number> = { welcome: 1, sound: 3, library: 4, catalog: 5, import: 6, playlists: 7, comfort: 8, coverage: 9, ready: 10 };
  const OF: Record<number, Step> = { 1: "welcome", 3: "sound", 4: "library", 5: "catalog", 6: "import", 7: "playlists", 8: "comfort", 9: "coverage", 10: "ready" };
  const at = $derived(AT[step]);

  const fmt = (n: number) => n.toLocaleString("en-US");
  /** Reading the library is authorized: steps 6, 7 and 9 can work. */
  const readable = $derived(data === "ok" || !!setup?.library);
  /** The library is imported, now or before. */
  const harvested = $derived(imp === "done" || !!setup?.harvested);

  // --- the frame ---

  const rail = $derived(TITLES.map((title, i) => {
    const n = i + 1;
    const cur = n === at;
    const skip = n < at && !!skipped[n];
    const isDone = n === 2 || (n < at && !skip);
    return {
      n, title, cur,
      mark: isDone ? "✓" : skip ? "–" : String(n),
      note: n === 2 && setup ? `profile ${setup.profile}` : skip ? "skipped" : n === 3 ? "required" : "",
      cls: cur ? "cur" : isDone ? "done" : skip ? "skip" : "",
      // back to a step already passed; the profile is not a step here yet
      can: n < at && n !== 2 && !(n === 5 && setup?.catalog && !done),
    };
  }));

  const kicker = $derived(`step ${at} of 10 · ` + (at === 3 || at === 5 ? "required" : at === 1 || at === 10 ? TITLES[at - 1] : "can be skipped"));

  /** What lets a step go on. */
  const complete = $derived.by((): boolean => {
    switch (step) {
      case "sound": return sound === "connected";
      case "library": return data === "ok" || data === "denied";
      case "catalog": return !!done;
      case "import": return imp === "done";
      case "playlists": return readable && harvested && pl === "choosing";
      case "coverage": return covState === "done" || covState === "stopped" || (!!cov && cov.missing.length === 0 && covState === "ready");
      default: return true;
    }
  });
  const NEED: Partial<Record<Step, string>> = {
    sound: "connect sound to continue",
    library: "authorize, or skip for now",
    catalog: "get the catalog to continue",
    import: "import, or skip for now",
    playlists: "nothing to pick yet: skip for now",
    coverage: "create the cards, or skip for now",
  };
  const canSkip = $derived(!only && [4, 6, 7, 9].includes(at) && !complete);
  const busy = $derived(!!working || imp === "running" || pl === "counting" || covState === "running" || covState === "vectorizing");

  /** A step shows: a step done before shows as done; what it starts on its own. */
  function enter(next: Step) {
    step = next;
    if (next === "sound") {
      if (setup?.sound && !only && sound !== "connected") sound = "connected";
      else if (sound !== "connected" || only) listenForPhone();
    }
    if (next === "library" && setup?.library && !only && data === "idle") data = "ok";
    if (next === "catalog" && setup?.catalog && !done) done = setup.catalog_where ?? "ready";
    if (next === "import" && setup?.harvested && !only && imp === "idle") {
      imp = "done";
      artists = setup.artists;
      before = setup.harvested;
    }
    if (next === "playlists" && readable && harvested && pl === "idle") listPlaylists();
    if (next === "coverage" && harvested && covState === "idle") readCoverage();
  }

  /** One step redone: back to the setup page, what waits stopped. */
  function leave() {
    setupCancel();
    onback();
  }

  function advance() {
    if (only) { leave(); return; }
    setupCancel();
    enter(ORDER[ORDER.indexOf(step) + 1]);
  }

  function next() {
    if (!complete || busy) return;
    if (step === "playlists") countPlaylists();
    else if (step === "comfort") setComfort();
    else advance();
  }

  function previous() {
    setupCancel();
    let i = ORDER.indexOf(step) - 1;
    // the catalog chosen before this launch is not chosen again
    if (ORDER[i] === "catalog" && setup?.catalog && !done) i -= 1;
    enter(ORDER[Math.max(0, i)]);
  }

  function skip() {
    skipped = { ...skipped, [at]: true };
    advance();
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

  // --- step 5 ---

  // git signs the catalog's commits: asked only when this computer has no
  // identity of its own
  const unsigned = $derived(!!setup && (!setup.name || !setup.mail) && where !== "service");
  function signature(): Signature | null {
    return unsigned ? { name: name.trim(), mail: mail.trim() } : null;
  }
  const choosable = $derived.by(() => {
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

  async function getCatalog() {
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

  // --- step 6 ---

  function importLibrary() {
    imp = "running";
    impWhy = null;
    bars = {};
    before = null;
    setupImport()
      .then((i) => { artists = i.artists; imp = "done"; })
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
      .then((n) => { counted = n; pl = "choosing"; advance(); })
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

  function setComfort() {
    // the session is open behind the setup page: it takes the dial itself
    if (only) send({ Comfort: { value: comfort } });
    else setupComfort(comfort);
    advance();
  }

  // --- step 9 ---

  function readCoverage() {
    covState = "loading";
    covWhy = null;
    setupCoverage()
      .then((c) => { cov = c; covState = "ready"; })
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

  // --- step 10 ---

  const summary = $derived.by((): { label: string; value: string; off: boolean }[] => {
    const sk = (n: number) => (skipped[n] ? "skipped · redo it from setup, in the header" : null);
    return [
      { label: "profile", value: setup?.profile ?? "", off: false },
      { label: "sound", value: soundWho ? `connected as ${soundWho}` : "connected", off: false },
      { label: "library access", value: sk(4) ?? (data === "denied" ? "declined" : account ? `authorized · ${account.name}` : "authorized"), off: !!skipped[4] || data === "denied" },
      { label: "catalog", value: done ?? "ready", off: false },
      { label: "what you know", value: sk(6) ?? (artists !== null ? `${fmt(artists)} artists` + (counted !== null ? ` · ${counted} playlists` : sk(7) ? "" : "") : "nothing imported"), off: !!skipped[6] || artists === null },
      { label: "comfort zone", value: `${comfort} · ${COMFORT[comfort]}`, off: false },
      { label: "coverage", value: sk(9) ?? (covered ? `${covered.made} cards created for your most played artists` : cov && cov.missing.length === 0 ? "every artist you play often has a card" : "nothing created"), off: !!skipped[9] || !covered },
    ];
  });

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

{#snippet pulse()}<span class="pulse" aria-hidden="true"></span>{/snippet}
{#snippet lock()}<svg viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" class="ico"><rect x="3" y="7" width="10" height="7" rx="1.5"></rect><path d="M5.5 7V5a2.5 2.5 0 0 1 5 0v2"></path></svg>{/snippet}
{#snippet devices()}<svg viewBox="0 0 16 16" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" class="ico inline"><rect x="1.5" y="3" width="9" height="7" rx="1"></rect><path d="M4 13h4"></path><rect x="11.5" y="6" width="3.5" height="7.5" rx="1"></rect></svg>{/snippet}

<div class="su" class:only>
  {#if !only}
    <aside class="rail" aria-label="setup steps">
      <span class="mono wordmark">forkstify</span>
      <ol class="steps">
        {#each rail as r}
          <li>
            <button class="step {r.cls}" aria-current={r.cur ? "step" : undefined} disabled={!r.can || busy}
              aria-label="step {r.n}, {r.title}{r.cls === 'done' ? ', done' : r.cls === 'skip' ? ', skipped' : r.cur ? ', current' : ''}"
              onclick={() => { setupCancel(); enter(OF[r.n]); }}>
              <span class="dot" aria-hidden="true">{r.mark}</span>
              <span class="step-t">{r.title}</span>
              {#if r.note}<span class="step-s">{r.note}</span>{/if}
            </button>
          </li>
        {/each}
      </ol>
      <p class="rail-foot">About 5 minutes. Everything but sound can be skipped, and redone later from setup, in the header.</p>
    </aside>
  {/if}

  <main class="stage">
    <div class="col">
      {#if only}
        <button class="lnk back" onclick={leave}>← back to setup</button>
      {:else}
        <span class="kick">{kicker}</span>
      {/if}

      {#if step === "welcome"}
        <h1 class="h">let's get forkstify playing</h1>
        <p class="p">forkstify plays music <span class="b">by branches</span>: you start from an artist, it plays a few tracks, then offers several directions. You pick one, or let it pick. Either way it tells you why, in one sentence.</p>
        <div class="box"><h2 class="box-t">You need Spotify Premium</h2><p class="p">forkstify plays through your own Spotify account. A free account can't be used: better to know now than after ten minutes of setup.</p></div>
        <div class="stack">
          <p class="p b">What this setup does</p>
          <div class="row top"><span class="n">1</span><p class="p grow"><span class="b">Connects Spotify for sound.</span> The only step you can't skip. Nothing to type.</p></div>
          <div class="row top"><span class="n">2</span><p class="p grow"><span class="b">Learns what you already know</span> from your library and playlists. It stays on this computer.</p></div>
          <div class="row top"><span class="n">3</span><p class="p grow"><span class="b">Sets how adventurous it may be</span> when it chooses for you.</p></div>
        </div>
        <p class="p meta">About 5 minutes. Anything you skip can be done later, on its own, from setup, in the header.</p>

      {:else if step === "sound"}
        <h1 class="h">connect Spotify for sound</h1>
        <p class="p">forkstify becomes one of your Spotify devices, like a speaker. You choose it from your phone: nothing to type, and no password ever goes through forkstify.</p>
        <div class="row top wide">
          <div class="phone" aria-label="what you will see on your phone">
            <span class="small meta phone-t">on your phone · connect to a device</span>
            <span class="dev">this phone</span>
            <span class="dev me" class:on={sound === "connected"}>{@render devices()}<span class="mono">{setup?.device ?? "forkstify"}</span></span>
            <span class="dev">living room speaker</span>
          </div>
          <div class="stack how">
            <div class="row"><span class="n">1</span><span>Open <span class="b">Spotify</span> on your phone</span></div>
            <div class="row"><span class="n">2</span><span>Tap the <span class="b">devices</span> icon {@render devices()}</span></div>
            <div class="row"><span class="n">3</span><span>Choose <span class="mono b">{setup?.device ?? "forkstify"}</span></span></div>
            {#if sound === "waiting"}
              <div class="box" role="status"><h2 class="box-t">{@render pulse()}waiting for your phone…</h2>
                <div class="row"><button class="lnk" onclick={() => (sound = "hidden")}>my phone doesn't show forkstify</button><button class="lnk" onclick={soundThroughBrowser}>use the browser instead</button></div></div>
            {:else if sound === "browser"}
              <div class="box" role="status"><h2 class="box-t">{@render pulse()}waiting for your browser…</h2><p class="p">A Spotify page has opened in your browser. Approve it there, then come back here.</p>
                <div class="row"><button class="lnk" onclick={() => setupReopen()}>open the page again</button><button class="lnk" onclick={listenForPhone}>back to the phone way</button></div></div>
            {:else if sound === "hidden"}
              <div class="box"><h2 class="box-t">Your phone doesn't show forkstify?</h2>
                <p class="p">Two usual reasons. Your phone and this computer are not on the same Wi-Fi. Or this computer blocks incoming connections: Windows asks “Allow access?” the first time forkstify opens, and some Linux firewalls block it without asking.</p>
                <p class="p">You don't have to fix it: the browser way works without it.</p>
                <div class="row"><button class="btn pri" onclick={soundThroughBrowser}>connect through the browser</button><button class="btn" onclick={listenForPhone}>keep waiting for my phone</button></div></div>
            {:else if sound === "failed"}
              <div class="box bad" role="alert"><h2 class="box-t">Spotify didn't answer</h2><p class="p">Nothing was changed. Check that this computer is online, then try again.</p>
                {#if soundWhy}<p class="p small meta mono">{soundWhy}</p>{/if}
                <div class="row"><button class="btn" onclick={listenForPhone}>try again</button><button class="lnk" onclick={soundThroughBrowser}>use the browser instead</button></div></div>
            {:else}
              <div class="box ok" role="status"><h2 class="box-t">✓ connected{soundWho ? ` as ${soundWho}` : ""}</h2><p class="p">{setup?.device} is {soundWho ? "now" : "already"} one of your Spotify devices. You can put your phone down.</p></div>
            {/if}
          </div>
        </div>

      {:else if step === "library"}
        <h1 class="h">let forkstify read your library</h1>
        <p class="p">One authorization, in your browser. forkstify reads your liked tracks, liked albums, followed artists and playlists <span class="b">to know what you already know</span>. That is what lets it tell familiar from new.</p>
        <p class="p row top">{@render lock()}<span class="grow">It only reads. It never posts, never follows, never changes a playlist.</span></p>
        {#if data === "idle"}
          <div class="row"><button class="btn pri" onclick={askLibrary}>open my browser</button></div>
        {:else if data === "waiting"}
          <div class="box" role="status"><h2 class="box-t">{@render pulse()}waiting for your browser…</h2><p class="p">A Spotify page has opened. Approve it there, then come back here.</p>
            <div class="row"><button class="lnk" onclick={() => setupReopen()}>open the page again</button></div></div>
        {:else if data === "ok"}
          <div class="box ok" role="status"><h2 class="box-t">✓ authorized{account ? ` · ${account.name}` : ""}</h2><p class="p">forkstify can read your library. You can withdraw this at any time from your Spotify account page.</p></div>
          {#if account && !account.premium}
            <div class="box bad" role="alert"><h2 class="box-t">This account is on Spotify Free</h2><p class="p">Spotify only lets apps like forkstify play music with Premium. Nothing is wrong on your side, and nothing was changed on your account.</p></div>
          {/if}
        {:else if data === "denied"}
          <div class="box bad" role="alert"><h2 class="box-t">You declined on Spotify's page</h2><p class="p">That's allowed. Without it forkstify can't tell what you already know, so every artist will count as new and the comfort zone will have little to work with. Sound is not affected.</p>
            <div class="row"><button class="btn" onclick={askLibrary}>ask again</button></div></div>
        {:else}
          <div class="box bad" role="alert"><h2 class="box-t">Spotify didn't answer</h2><p class="p">Nothing was changed. Check that this computer is online, then try again.</p>
            {#if dataWhy}<p class="p small meta mono">{dataWhy}</p>{/if}
            <div class="row"><button class="btn" onclick={askLibrary}>try again</button></div></div>
        {/if}

      {:else if step === "catalog"}
        <h1 class="h">where should your catalog live?</h1>
        <p class="p">Your catalog is the artist cards and the links between them: what branches are built from. It starts as a copy of the shared catalog, and it is yours to edit.</p>
        {#if !done}
          <div role="radiogroup" aria-label="where your catalog lives" class="stack">
            <button role="radio" aria-checked={where === "local"} class="opt" class:on={where === "local"} disabled={!!working} onclick={() => (where = "local")}>
              <span class="radio" aria-hidden="true"></span><span class="stack tight"><span class="b">on this computer</span><span>Nothing to create. It works right away.</span></span></button>
            <button role="radio" aria-checked={where === "git"} class="opt" class:on={where === "git"} disabled={!!working} onclick={() => (where = "git")}>
              <span class="radio" aria-hidden="true"></span><span class="stack tight"><span class="b">in a git repository of yours</span><span>Any host: GitHub, Forgejo, Gitea, your own server. You keep control of the storage and can sync several computers.</span></span></button>
            {#if where === "git" && setup}
              <div class="stack indent">
                <label for="repo" class="small meta">repository address</label>
                <div class="row"><input id="repo" class="field grow" type="text" placeholder="https://… or git@…" bind:value={url} disabled={!!working} />
                  <button class="btn" onclick={check} disabled={!url.trim() || checking || !!working}>{checking ? "checking…" : "check access"}</button></div>
                {#if url.trim().startsWith("https://")}
                  <label class="small meta" for="token">access token — only if the host asks for one; SSH addresses use your SSH key</label>
                  <input id="token" class="field" type="password" placeholder="kept on this computer only" bind:value={token} disabled={!!working} />
                {/if}
                {#if access}<p class="p small" class:okc={access.ok} class:warn={!access.ok}>{access.text}</p>{/if}
                {#if !url.trim()}
                  <p class="p small meta">{setup.gh ? "I don't have one yet: leave the address empty, and forkstify forks the shared catalog on your GitHub account (gh)." : "No repository yet? Create an empty one on your host and paste its address: the shared catalog will be pushed into it."}</p>
                {/if}
              </div>
            {/if}
            <button role="radio" aria-checked={where === "service"} class="opt" class:on={where === "service"} disabled={!!working} onclick={() => (where = "service")}>
              <span class="radio" aria-hidden="true"></span><span class="stack tight"><span class="b">on a forkstify service</span><span>An account, and sync with nothing to manage. You sign in in your browser: no password goes through forkstify.</span></span></button>
            {#if where === "service"}
              <div class="stack indent">
                <label class="small meta" for="service">the service's address</label>
                <input id="service" class="field" type="text" placeholder="https://…" bind:value={address} disabled={!!working} />
              </div>
            {/if}
          </div>
          {#if unsigned}
            <div class="stack">
              <p class="p small meta">forkstify saves your catalog's changes with git, which signs them. This computer has no git identity yet: it is written in the catalog only.</p>
              <div class="row">
                <input class="field grow" type="text" placeholder="your name" aria-label="your name" bind:value={name} disabled={!!working} />
                <input class="field grow" type="email" placeholder="your email" aria-label="your email" bind:value={mail} disabled={!!working} />
              </div>
            </div>
          {/if}
          <p class="p meta">You can change your mind later without losing anything.</p>
        {/if}
        {#if working === "browser"}
          <div class="box" role="status"><h2 class="box-t">{@render pulse()}waiting for your browser…</h2><p class="p">The service's sign-in page has opened in your browser. Sign in or create your account there, then come back here.</p>
            {#if browserUrl}<div class="row"><button class="lnk" onclick={() => setupReopen()}>open the page again</button></div>{/if}</div>
        {:else if working === "fetching"}
          <div class="box" role="status"><h2 class="box-t">{@render pulse()}getting the shared catalog…</h2></div>
        {:else if done}
          <div class="box ok" role="status"><h2 class="box-t">✓ your catalog is ready</h2><p class="p">{done}.</p></div>
        {:else}
          <div class="row"><button class="btn pri" onclick={getCatalog} disabled={!choosable}>use this and get the shared catalog</button></div>
        {/if}
        {#if failed}<div class="box bad" role="alert"><h2 class="box-t">That didn't work</h2><p class="p small mono">{failed}</p></div>{/if}

      {:else if step === "import"}
        <h1 class="h">import your Spotify library</h1>
        <p class="p">What you liked and who you follow become “what you know”. About 2 minutes for 5,000 tracks. You can stop at any time.</p>
        <p class="p row top">{@render lock()}<span class="grow"><span class="b">Stays on this computer.</span> What comes from Spotify is never published, not even if you share your catalog later.</span></p>
        {#if !readable}
          <div class="box bad" role="alert"><h2 class="box-t">Reading your library is not authorized</h2><p class="p">There is nothing to import without it: go back to step 4, or skip. Every artist will count as new until then.</p>
            {#if !only}<div class="row"><button class="btn" onclick={() => { setupCancel(); enter("library"); }}>back to step 4</button></div>{/if}</div>
        {:else}
          <div class="box">
            {#each SOURCES as source}
              {@const b = bar(source)}
              <div class="stack bar-row">
                <div class="row between"><span class="b">{source}</span><span class="mono small">{b.text}</span></div>
                <div class="bar" class:full={b.full}><span style="width: {b.pct}%"></span></div>
              </div>
            {/each}
          </div>
          {#if imp === "idle"}
            <div class="row"><button class="btn pri" onclick={importLibrary}>import my library</button></div>
          {:else if imp === "running"}
            <div class="row" role="status">{@render pulse()}<span>importing…</span><button class="btn" onclick={stopImport}>cancel</button></div>
          {:else if imp === "cancelled"}
            <div class="row" role="status"><span>Stopped. Nothing was changed{setup?.harvested ? ": your previous import stays" : ""}.</span><button class="btn" onclick={importLibrary}>start again</button></div>
          {:else if imp === "failed"}
            <div class="box bad" role="alert"><h2 class="box-t">Spotify stopped answering on the way</h2><p class="p">Nothing was changed. Check that this computer is online, then try again.</p>
              {#if impWhy}<p class="p small meta mono">{impWhy}</p>{/if}
              <div class="row"><button class="btn" onclick={importLibrary}>try again</button></div></div>
          {:else}
            <div class="box ok" role="status"><h2 class="box-t">✓ imported</h2>
              <p class="p">forkstify {before ? "knows" : "now knows"} {fmt(artists ?? 0)} artists from your library{before ? `, imported on ${before}` : ""}.</p>
              {#if before}<div class="row"><button class="btn" onclick={importLibrary}>import again</button></div>{/if}</div>
          {/if}
        {/if}

      {:else if step === "playlists"}
        <h1 class="h">which playlists count as known?</h1>
        <p class="p">Tracks in the playlists you check count as music you know, like your liked tracks. Leave out the ones you only follow out of curiosity.</p>
        {#if !readable || !harvested}
          <div class="box"><p class="p">{readable ? "Import your library first (step 6): the playlists add to it." : "Reading your library is not authorized (step 4): there is nothing to pick."}</p></div>
        {:else if pl === "loading" || pl === "idle"}
          <div class="row" role="status">{@render pulse()}<span>listing your playlists…</span></div>
        {:else if pl === "failed" && lists.length === 0}
          <div class="box bad" role="alert"><h2 class="box-t">Spotify didn't answer</h2>
            {#if plWhy}<p class="p small meta mono">{plWhy}</p>{/if}
            <div class="row"><button class="btn" onclick={listPlaylists}>try again</button></div></div>
        {:else}
          <div class="stack lists">
            <div class="pl head small" aria-hidden="true"><span></span><span>playlist</span><span>tracks</span><span>by</span></div>
            {#each lists as p}
              <button role="checkbox" aria-checked={p.ticked} class="pl" class:on={p.ticked} disabled={pl === "counting"} onclick={() => (p.ticked = !p.ticked)}>
                <span class="chk" aria-hidden="true">✓</span><span class="pl-n mono">{p.name}</span><span class="mono small">{fmt(p.tracks)}</span><span class="small">{OWNER[p.owner] ?? p.owner}</span>
              </button>
            {:else}
              <p class="p meta">You have no playlists.</p>
            {/each}
          </div>
          <p class="p"><span class="b">{ticked.length} playlists count as known · {fmt(ticked.reduce((n, p) => n + p.tracks, 0))} tracks</span> <span class="meta">· your choice is remembered for next time.</span></p>
          {#if pl === "counting"}
            <div class="row" role="status">{@render pulse()}<span class="mono">counting{counting ? ` ${counting.source} · ${fmt(counting.done)} of ${fmt(counting.total)}` : "…"}</span></div>
          {/if}
          {#if plWhy}<p class="p small warn">{plWhy}</p>{/if}
        {/if}

      {:else if step === "comfort"}
        <h1 class="h">how far may it go on its own?</h1>
        <p class="p">When a fork comes and you don't choose, <span class="b">forkstify chooses on its own</span>. The comfort zone says how close to what you know it has to stay. You can change it at any moment while listening.</p>
        <div class="box" role="group" aria-label="comfort zone">
          <div class="row between base"><span class="meta">comfort zone</span><span class="mono dial-word">{comfort} · {COMFORT[comfort]}</span></div>
          <div class="cbs">
            {#each COMFORT as word, n}
              <button class="cb" class:fill={n <= comfort} class:cur={n === comfort} class:first={n === 0} class:last={n === 5}
                aria-label="comfort {n}, {word}" aria-pressed={n === comfort} onclick={() => (comfort = n)}><span class="cb-bar"></span><span>{n}</span></button>
            {/each}
          </div>
          <div class="row between small meta"><span>0 · {COMFORT[0]}</span><span>5 · {COMFORT[5]}</span></div>
          <p class="p">{LINES[comfort]}</p>
        </div>

      {:else if step === "coverage"}
        <h1 class="h">cover the artists you play most</h1>
        {#if !harvested}
          <div class="box"><p class="p">Import your library first (step 6): the cards to make come from it.</p></div>
        {:else if covState === "loading" || covState === "idle"}
          <div class="row" role="status">{@render pulse()}<span>looking at your catalog…</span></div>
        {:else if covState === "failed" && !cov}
          <div class="box bad" role="alert"><h2 class="box-t">That didn't work</h2>
            {#if covWhy}<p class="p small meta mono">{covWhy}</p>{/if}
            <div class="row"><button class="btn" onclick={readCoverage}>try again</button></div></div>
        {:else if cov}
          {@const n = cov.missing.length}
          <p class="p">A branch can only start from an artist that has a card. <span class="b">{cov.top_with} of your {cov.top} most present artists already have one.</span>
            {#if n > 0}forkstify can create {n} more cards to cover the rest, about 3 seconds each.{/if}</p>
          {#if n === 0}
            <div class="box ok" role="status"><h2 class="box-t">✓ every artist you play often has a card</h2></div>
          {:else if covState === "ready"}
            {#if cov.more > 0}<p class="p small meta">{cov.more} more after these, for another time.</p>{/if}
            <div class="row"><button class="btn pri" onclick={makeCards}>create {n} cards</button></div>
          {:else}
            <div class="box">
              <div class="row between">
                <h2 class="box-t">{#if covState === "running" || covState === "vectorizing"}{@render pulse()}{/if}{covState === "running" ? "creating cards…" : covState === "vectorizing" ? `vectorizing${cov.model_cached ? "…" : " — the first time, the model downloads (241 MB)"}` : covState === "stopped" ? `stopped · ${covered?.made ?? 0} cards kept` : covState === "done" ? `✓ ${covered?.made ?? 0} cards created` : "stopped"}</h2>
                <span class="mono small">{covDone} of {n}</span>
              </div>
              <div class="bar cat" class:full={covDone >= n}><span style="width: {Math.round((100 * covDone) / n)}%"></span></div>
              <div class="cv">
                {#each cov.missing as artist, i}
                  {@const m = cardMark(i)}
                  <span class="cv-i" class:cv-done={m === "✓"} class:cv-now={m === "…"} class:cv-bad={m === "✕"}><span class="cv-m" aria-hidden="true">{m}</span><span class="mono">{artist}</span></span>
                {/each}
              </div>
              {#if covState === "running"}
                <div class="row"><button class="btn" onclick={() => setupCancel()}>stop here</button><span class="meta">cards already created are kept</span></div>
              {:else if covState === "stopped"}
                <div class="row"><button class="btn" onclick={makeCards}>create the rest</button><span class="meta">or continue: you can do it later from setup, in the header</span></div>
              {/if}
              {#each covFailed as f}<p class="p small meta">✕ {f.why}</p>{/each}
              {#if covered?.note}<p class="p small warn">{covered.note}</p>{/if}
              {#if covWhy}<p class="p small warn">{covWhy}</p>{/if}
            </div>
          {/if}
        {/if}

      {:else}
        <h1 class="h">you're ready</h1>
        <div class="stack sums">
          {#each summary as r}<div class="sum" class:sum-off={r.off}><span class="meta">{r.label}</span><span class="sum-v mono">{r.value}</span></div>{/each}
        </div>
        <div class="stack go-row">
          <button class="btn go" onclick={finish}>open forkstify</button>
          <span class="meta">Then pick an artist on the home page, or let forkstify draw one.</span>
        </div>
        {#if failed}<p class="p warn">{failed}</p>{/if}
      {/if}
    </div>

    {#if step !== "ready"}
      <div class="foot">
        {#if only}
          <button class="btn" onclick={leave}>back to setup</button>
        {:else if at > 1}
          <button class="btn" onclick={previous} disabled={busy}>back</button>
        {/if}
        <span class="grow"></span>
        {#if canSkip}<button class="lnk" onclick={skip} disabled={busy}>skip for now</button>{/if}
        <button class="btn pri" class:off={!complete || busy} aria-disabled={!complete || busy} title={complete ? "" : NEED[step] ?? ""}
          onclick={next}>{only ? "done" : step === "welcome" ? "get started" : "continue"}</button>
      </div>
    {/if}
  </main>
</div>

<style>
  .su { display: flex; min-height: 100vh; background: var(--surface-terminal); }
  .su.only { min-height: 0; }
  .rail { flex: none; width: 300px; padding: var(--space-9); border-right: var(--border-panel); background: var(--surface-panel);
    display: flex; flex-direction: column; gap: var(--space-8); }
  .wordmark { font-weight: 700; color: var(--text-bright); }
  .steps { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 2px; }
  .step { display: grid; grid-template-columns: 26px minmax(0, 1fr); column-gap: var(--space-5); align-items: center; width: 100%;
    min-height: 44px; padding: 4px 8px; border-radius: 6px; text-align: left; color: var(--text-meta); }
  .step:not(:disabled):hover { background: var(--surface-raised); }
  .step:disabled { cursor: default; }
  .dot { grid-row: 1 / 3; width: 26px; height: 26px; border-radius: 50%; border: 1.5px solid var(--text-dim);
    display: inline-flex; align-items: center; justify-content: center; font-family: var(--font-mono); font-size: 12px; }
  .step-t { grid-column: 2; }
  .step-s { grid-column: 2; font-size: 12px; color: var(--text-meta); }
  .step.cur { color: var(--text-bright); font-weight: 700; background: var(--surface-raised); }
  .step.cur .dot { border-color: var(--text-bright); background: var(--text-bright); color: var(--surface-terminal); }
  .step.done .dot { border-color: var(--role-playing); color: var(--role-playing); }
  .step.skip .dot { border-style: dashed; }
  .rail-foot { margin: auto 0 0; font-size: var(--text-term); color: var(--text-meta); }

  .stage { flex: 1; min-width: 0; display: flex; flex-direction: column; }
  .col { flex: 1; width: 100%; max-width: 800px; margin: 0 auto; padding: 32px var(--space-9) var(--space-9);
    display: flex; flex-direction: column; gap: var(--space-8); }
  .foot { display: flex; align-items: center; gap: var(--space-5); padding: var(--space-6) var(--space-9); border-top: var(--border-panel); }
  .kick { font-size: var(--text-term); color: var(--text-meta); }
  .back { align-self: flex-start; }
  .h { margin: 0; font-family: var(--font-mono); font-size: var(--text-2xl); line-height: var(--leading-tight); color: var(--text-bright); font-weight: normal; }
  .p { margin: 0; max-width: 66ch; }
  .b { color: var(--text-bright); font-weight: 700; }
  .grow { flex: 1 1 0; }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-5) var(--space-6); }
  .row.top { align-items: flex-start; }
  .row.wide { gap: var(--space-9); }
  .row.between { justify-content: space-between; }
  .row.base { align-items: baseline; }
  .stack { display: flex; flex-direction: column; gap: var(--space-5); }
  .stack.tight { gap: 0; }
  .indent { margin-left: calc(18px + var(--space-6) + var(--space-8)); }
  .ico { flex: none; display: block; }
  .ico.inline { display: inline-block; vertical-align: -3px; }
  .btn:disabled { opacity: .35; cursor: not-allowed; }
  .pri { background: var(--text-bright); border-color: var(--text-bright); color: var(--surface-terminal); font-weight: 700; }
  .pri:hover { background: var(--text-bright); opacity: .7; }
  .off, .off:hover { opacity: .35; cursor: not-allowed; }
  .go { min-height: 56px; padding: 0 var(--space-9); background: var(--role-playing); border-color: var(--role-playing);
    color: var(--text-on-accent); font-weight: 700; font-size: var(--text-lg); }
  .go:hover { background: var(--role-playing); opacity: .7; }
  .go-row { align-items: flex-start; gap: var(--space-6); margin-top: var(--space-6); }
  .lnk { min-height: 32px; color: var(--text-bright); text-decoration: underline; text-underline-offset: 3px; text-decoration-color: var(--text-dim); }
  .lnk:hover { opacity: .5; }
  .box { padding: var(--space-8); border: 1px solid var(--text-rule); border-radius: 8px; background: var(--surface-panel);
    display: flex; flex-direction: column; gap: var(--space-5); }
  .box-t { display: flex; align-items: center; gap: var(--space-5); margin: 0; font-size: var(--text-cell); font-weight: 700; color: var(--text-bright); }
  .box.ok { border-color: var(--role-playing); }
  .box.ok .box-t { color: var(--role-playing); }
  .box.bad { border-color: var(--role-danger); }
  .box.bad .box-t { color: var(--role-danger); }
  .pulse { flex: none; width: 10px; height: 10px; border-radius: 50%; background: var(--text-bright); animation: pulse 1.2s ease-in-out infinite; }
  @keyframes pulse { 50% { opacity: .2; } }
  @media (prefers-reduced-motion: reduce) { .pulse { animation: none; } }
  .n { flex: none; width: 26px; height: 26px; border-radius: 50%; border: 1.5px solid var(--text-dim); display: inline-flex;
    align-items: center; justify-content: center; font-family: var(--font-mono); font-size: 12px; color: var(--text-bright); }
  .phone { flex: none; width: 236px; padding: var(--space-6) var(--space-5); border: 2px solid var(--text-dim); border-radius: 26px;
    display: flex; flex-direction: column; gap: var(--space-2); }
  .phone-t { padding: 0 var(--space-5) var(--space-3); }
  .dev { display: flex; align-items: center; gap: var(--space-5); min-height: 44px; padding: 0 var(--space-5); border-radius: 6px; color: var(--text-meta); }
  .dev.me { border: 1px solid var(--text-bright); color: var(--text-bright); font-weight: 700; }
  .dev.on { border-color: var(--role-playing); color: var(--role-playing); }
  .how { flex: 1 1 300px; min-width: 0; gap: var(--space-6); }
  .opt { display: flex; align-items: flex-start; gap: var(--space-6); width: 100%; padding: var(--space-6) var(--space-8);
    border: 1px solid var(--text-dim); border-radius: 8px; text-align: left; }
  .opt:hover { background: var(--surface-panel); }
  .opt.on { border-color: var(--role-catalog); background: var(--surface-panel); }
  .radio { flex: none; width: 18px; height: 18px; margin-top: 2px; border-radius: 50%; border: 1.5px solid var(--text-dim); }
  .opt.on .radio { border: 5px solid var(--role-catalog); }
  .field { height: 44px; padding: 0 var(--space-6); background: var(--surface-terminal); color: var(--text-bright);
    border: 1px solid var(--text-dim); border-radius: 6px; font: inherit; font-family: var(--font-mono); min-width: 0; }
  .bar-row { gap: var(--space-3); }
  .bar { height: 6px; border-radius: 3px; background: var(--text-dim); overflow: hidden; }
  .bar span { display: block; height: 100%; background: var(--text-bright); transition: width .3s; }
  .bar.cat span { background: var(--role-catalog); }
  .bar.full span { background: var(--role-playing); }
  .lists { gap: 0; max-height: 420px; overflow-y: auto; }
  .pl { display: grid; grid-template-columns: 18px minmax(0, 1fr) 80px 90px; gap: 0 var(--space-8); align-items: center; width: 100%;
    min-height: 44px; text-align: left; border-bottom: 1px solid var(--text-rule); color: var(--text-meta); }
  .pl:not(.head):hover { background: var(--surface-panel); }
  .pl.head { min-height: 32px; cursor: default; }
  .pl-n { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .chk { width: 18px; height: 18px; border-radius: 4px; border: 1.5px solid var(--text-dim); display: inline-flex;
    align-items: center; justify-content: center; font-size: 12px; line-height: 1; color: transparent; }
  .pl.on .chk { background: var(--text-bright); border-color: var(--text-bright); color: var(--surface-terminal); }
  .pl.on .pl-n { color: var(--text-bright); font-weight: 700; }
  .dial-word { font-size: var(--text-lg); font-weight: 700; color: var(--role-comfort); }
  .cbs { display: flex; gap: 3px; }
  .cb { flex: 1; display: flex; flex-direction: column; gap: 8px; min-height: 44px; text-align: center; font-family: var(--font-mono); color: var(--text-meta); }
  .cb:hover { opacity: .6; }
  .cb-bar { display: block; height: 12px; background: var(--text-dim); }
  .cb.fill .cb-bar { background: var(--role-comfort); }
  .cb.first .cb-bar { border-radius: 6px 0 0 6px; }
  .cb.last .cb-bar { border-radius: 0 6px 6px 0; }
  .cb.cur { color: var(--role-comfort); font-weight: 700; }
  .cv { display: grid; grid-template-columns: repeat(auto-fill, minmax(200px, 1fr)); gap: var(--space-3) var(--space-8); }
  .cv-i { display: flex; align-items: center; gap: var(--space-5); min-height: 28px; color: var(--text-meta); }
  .cv-m { flex: none; width: 16px; text-align: center; font-family: var(--font-mono); }
  .cv-done { color: var(--text-bright); }
  .cv-done .cv-m { color: var(--role-playing); }
  .cv-now { color: var(--text-bright); font-weight: 700; }
  .cv-bad .cv-m { color: var(--role-danger); }
  .sums { gap: 0; }
  .sum { display: grid; grid-template-columns: 150px minmax(0, 1fr); gap: 0 var(--space-8); padding: var(--space-5) 0; border-bottom: 1px solid var(--text-rule); }
  .sum-v { color: var(--text-bright); font-weight: 700; }
  .sum-off .sum-v { color: var(--text-meta); font-family: inherit; font-weight: 400; }
  .okc { color: var(--role-playing); }
  .warn { color: var(--role-danger); }

  @media (max-width: 1000px) {
    .su { flex-direction: column; }
    .rail { width: auto; flex-direction: row; align-items: center; gap: var(--space-6); padding: var(--space-5) var(--space-8); border-right: 0; border-bottom: var(--border-panel); }
    .steps { flex-direction: row; flex: 1; gap: 0; }
    .step { display: flex; width: auto; min-width: 36px; justify-content: center; padding: 4px; background: none; }
    .step-t, .step-s, .rail-foot { display: none; }
  }
</style>

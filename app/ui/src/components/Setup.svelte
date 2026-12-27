<script lang="ts">
  // The getting-started assistant, direction A of the mockups (0045): the
  // rail of nine steps, the welcome, the sound (step 3), where the catalog
  // lives (step 4), the library imported (5), the playlists that count
  // (6), the comfort zone (7), the cards of the artists played most (8),
  // and ready — the mockup's frame, less its step "library access": the
  // library is read with the sound's sign-in (0048).
  // a kicker, the step, a footer with back, skip and continue. A step done
  // before shows as done. With `only`, one step redone on its own from the
  // settings' setup page (B), the session open.
  import { onMount } from "svelte";
  import { setupState, setupCheck, setupCatalog, setupDone, setupReopen, onSetupProgress,
    setupSoundPhone, setupSoundBrowser, setupCancel, setupImport, setupPlaylists,
    setupCountPlaylists, setupComfort, setupCoverage, setupCover, send } from "../lib/frontier";
  import { COMFORT } from "../lib/wording";
  import { t, plural, fill, lang, LANGUAGES, setLanguage, type Language } from "../lib/i18n/index.svelte";
  import type { PlaylistChoice } from "../lib/bindings/PlaylistChoice";
  import type { CoverageView } from "../lib/bindings/CoverageView";
  import type { Covered } from "../lib/bindings/Covered";
  import type { SetupState } from "../lib/bindings/SetupState";
  import type { CatalogChoice } from "../lib/bindings/CatalogChoice";
  import type { Signature } from "../lib/bindings/Signature";
  import type { Reach } from "../lib/bindings/Reach";

  type Step = "welcome" | "sound" | "catalog" | "import" | "playlists" | "comfort" | "coverage" | "ready";
  let { ondone = () => {}, only = null, onback = () => {} }: { ondone?: () => void; only?: Step | null; onback?: () => void } = $props();

  let setup = $state<SetupState | null>(null);
  let step = $state<Step>("welcome");
  let skipped = $state<Record<number, boolean>>({});

  // the welcome opens on the language (0058): the steps after it are read in it
  let langWhy = $state<string | null>(null);
  function speak(code: Language) {
    langWhy = null;
    setLanguage(code).catch((why) => (langWhy = String(why)));
  }

  // step 3, the sound: the phone's way runs as soon as the step shows
  let sound = $state<"waiting" | "browser" | "hidden" | "failed" | "connected">("waiting");
  let soundWho = $state<string | null>(null);
  let soundWhy = $state<string | null>(null);
  // does the phone reach this computer, as the core watches it (0083)
  let reach = $state<Reach | null>(null);
  let copied = $state(false);
  function copyCommand(command: string) {
    navigator.clipboard?.writeText(command).then(() => (copied = true));
  }

  // step 4, the catalog
  let where = $state<"local" | "git" | "hub">("local");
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

  // step 5, the import
  let imp = $state<"idle" | "running" | "cancelled" | "failed" | "done">("idle");
  let bars = $state<Record<string, { done: number; total: number }>>({});
  let artists = $state<number | null>(null);
  let before = $state<string | null>(null);
  let impWhy = $state<string | null>(null);
  // step 6, the playlists
  let lists = $state<PlaylistChoice[]>([]);
  let pl = $state<"idle" | "loading" | "choosing" | "counting" | "failed">("idle");
  let plWhy = $state<string | null>(null);
  let counting = $state<{ source: string; done: number; total: number } | null>(null);
  let counted = $state<number | null>(null);
  // step 7, the comfort zone
  let comfort = $state(3);
  // step 8, the coverage
  let cov = $state<CoverageView | null>(null);
  let covState = $state<"idle" | "loading" | "ready" | "running" | "vectorizing" | "stopped" | "done" | "failed">("idle");
  let covDone = $state(0);
  let covFailed = $state<{ at: number; why: string }[]>([]);
  let covered = $state<Covered | null>(null);
  let covWhy = $state<string | null>(null);

  const TITLES = ["welcome", "your profile", "sound", "your catalog", "your library", "your playlists", "comfort zone", "coverage", "first listen"];
  const ORDER: Step[] = ["welcome", "sound", "catalog", "import", "playlists", "comfort", "coverage", "ready"];
  const AT: Record<Step, number> = { welcome: 1, sound: 3, catalog: 4, import: 5, playlists: 6, comfort: 7, coverage: 8, ready: 9 };
  const OF: Record<number, Step> = { 1: "welcome", 3: "sound", 4: "catalog", 5: "import", 6: "playlists", 7: "comfort", 8: "coverage", 9: "ready" };
  const at = $derived(AT[step]);

  const fmt = (n: number) => n.toLocaleString("en-US");
  /** The library is imported, now or before. */
  const harvested = $derived(imp === "done" || !!setup?.harvested);

  // --- the frame ---

  const rail = $derived(TITLES.map((title, i) => {
    const n = i + 1;
    const cur = n === at;
    const skip = n < at && !!skipped[n];
    const isDone = n === 2 || (n < at && !skip);
    return {
      n, title: t(title), cur,
      mark: isDone ? "✓" : skip ? "–" : String(n),
      note: n === 2 && setup ? t("profile {name}", { name: setup.profile }) : skip ? t("skipped") : n === 3 ? t("required") : "",
      cls: cur ? "cur" : isDone ? "done" : skip ? "skip" : "",
      // back to a step already passed; the profile is not a step here yet
      can: n < at && n !== 2 && !(n === 4 && setup?.catalog && !done),
    };
  }));

  const kicker = $derived(t("step {at} of 9 · ", { at }) + (at === 3 || at === 4 ? t("required") : at === 1 || at === 9 ? t(TITLES[at - 1]) : t("can be skipped")));

  /** What lets a step go on. */
  const complete = $derived.by((): boolean => {
    switch (step) {
      case "sound": return sound === "connected";
      case "catalog": return !!done;
      case "import": return imp === "done";
      case "playlists": return harvested && pl === "choosing";
      case "coverage": return covState === "done" || covState === "stopped" || (!!cov && cov.missing.length === 0 && covState === "ready");
      default: return true;
    }
  });
  const NEED: Partial<Record<Step, string>> = {
    sound: "connect sound to continue",
    catalog: "get the catalog to continue",
    import: "import, or skip for now",
    playlists: "nothing to pick yet: skip for now",
    coverage: "create the cards, or skip for now",
  };
  const canSkip = $derived(!only && [5, 6, 8].includes(at) && !complete);
  const busy = $derived(!!working || imp === "running" || pl === "counting" || covState === "running" || covState === "vectorizing");

  /** A step shows: a step done before shows as done; what it starts on its own. */
  function enter(next: Step) {
    step = next;
    if (next === "sound") {
      if (setup?.sound && !only && sound !== "connected") sound = "connected";
      else if (sound !== "connected" || only) listenForPhone();
    }
    if (next === "catalog" && setup?.catalog && !done) done = setup.catalog_where ?? "ready";
    if (next === "import" && setup?.harvested && !only && imp === "idle") {
      imp = "done";
      artists = setup.artists;
      before = setup.harvested;
    }
    if (next === "playlists" && harvested && pl === "idle") listPlaylists();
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
    reach = null;
    copied = false;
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

  // git signs the catalog's commits: asked only when this computer has no
  // identity of its own
  const unsigned = $derived(!!setup && (!setup.name || !setup.mail) && where !== "hub");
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
      access = { ok: true, text: found === "Empty" ? t("✓ reachable, empty — the shared catalog will be pushed into it") : t("✓ reachable — its catalog will be used") };
    } catch (why) {
      access = { ok: false, text: String(why) };
    } finally {
      checking = false;
    }
  }

  async function getCatalog() {
    failed = null;
    working = where === "hub" ? "browser" : "fetching";
    const choice: CatalogChoice =
      where === "hub" ? { Hub: { address: address.trim() } }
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

  // --- step 5 ---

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
    return { text: full ? `✓ ${fmt(b.total)}` : t("{done} of {total}", { done: fmt(b.done), total: fmt(b.total) }), pct: Math.round((100 * b.done) / b.total), full };
  }

  // --- step 6 ---

  function listPlaylists() {
    pl = "loading";
    plWhy = null;
    setupPlaylists()
      .then((found) => { lists = found; pl = "choosing"; })
      .catch((why) => { pl = "failed"; plWhy = String(why); });
  }

  const ticked = $derived(lists.filter((p) => p.ticked));
  const OWNER: Record<string, string> = { you: "you", spotify: "Spotify", "someone else": "someone else" }; // shown through t()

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

  // --- step 7 ---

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

  // --- step 8 ---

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

  // --- step 9 ---

  const summary = $derived.by((): { label: string; value: string; off: boolean }[] => {
    const sk = (n: number) => (skipped[n] ? t("skipped · redo it from setup, in the header") : null);
    return [
      { label: t("profile"), value: setup?.profile ?? "", off: false },
      { label: t("sound"), value: soundWho ? t("connected as {who}", { who: soundWho }) : t("connected"), off: false },
      { label: t("catalog"), value: done ?? t("ready"), off: false },
      { label: t("what you know"), value: sk(5) ?? (artists !== null ? fill(plural(artists, "{count} artist", "{count} artists"), { count: fmt(artists) }) + (counted !== null ? " · " + plural(counted, "{n} playlist", "{n} playlists") : "") : t("nothing imported")), off: !!skipped[5] || artists === null },
      { label: t("comfort zone"), value: `${comfort} · ${t(COMFORT[comfort])}`, off: false },
      { label: t("coverage"), value: sk(8) ?? (covered ? plural(covered.made, "{n} card created for your library", "{n} cards created for your library") : cov && cov.missing.length === 0 ? t("every artist of your library has a card") : t("nothing created")), off: !!skipped[8] || !covered },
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
      address = s.hub ?? "";
      comfort = s.comfort;
      if (only) enter(only);
    });
    const off = onSetupProgress((p) => {
      if (p === "Fetching") working = "fetching";
      else if (p === "Vectorizing") covState = "vectorizing";
      else if ("Phone" in p) reach = p.Phone;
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
    <aside class="rail" aria-label={t("setup steps")}>
      <span class="mono wordmark">forkstify</span>
      <ol class="steps">
        {#each rail as r}
          <li>
            <button class="step {r.cls}" aria-current={r.cur ? "step" : undefined} disabled={!r.can || busy}
              aria-label={t("step {n}, {title}", { n: r.n, title: r.title }) + (r.cls === "done" ? t(", done") : r.cls === "skip" ? t(", skipped") : r.cur ? t(", current") : "")}
              onclick={() => { setupCancel(); enter(OF[r.n]); }}>
              <span class="dot" aria-hidden="true">{r.mark}</span>
              <span class="step-t">{r.title}</span>
              {#if r.note}<span class="step-s">{r.note}</span>{/if}
            </button>
          </li>
        {/each}
      </ol>
      <p class="rail-foot">{t("About 5 minutes. Everything but sound can be skipped, and redone later from setup, in the header.")}</p>
    </aside>
  {/if}

  <main class="stage">
    <div class="col">
      {#if only}
        <button class="lnk back" onclick={leave}>← {t("back to setup")}</button>
      {:else}
        <span class="kick">{kicker}</span>
      {/if}

      {#if step === "welcome"}
        <div class="row">
          <div class="sg-seg" role="group" aria-label={t("language")}>
            {#each LANGUAGES as l}
              <button lang={l.code} aria-pressed={lang.code === l.code} onclick={() => speak(l.code)}>{l.name}</button>
            {/each}
          </div>
          {#if langWhy}<span class="small bad" role="alert">{langWhy}</span>{/if}
        </div>
        <h1 class="h">{t("let's get forkstify playing")}</h1>
        <p class="p">{t("forkstify plays music")} <span class="b">{t("by branches")}</span>{t(": you start from an artist, it plays a few tracks, then offers several directions. You pick one, or let it pick. Either way it tells you why, in one sentence.")}</p>
        <div class="box"><h2 class="box-t">{t("You need Spotify Premium")}</h2><p class="p">{t("forkstify plays through your own Spotify account. A free account can't be used: better to know now than after ten minutes of setup.")}</p></div>
        <div class="stack">
          <p class="p b">{t("What this setup does")}</p>
          <div class="row top"><span class="n">1</span><p class="p grow"><span class="b">{t("Connects Spotify for sound.")}</span> {t("The only step you can't skip. Nothing to type.")}</p></div>
          <div class="row top"><span class="n">2</span><p class="p grow"><span class="b">{t("Learns what you already know")}</span> {t("from your library and playlists. It stays on this computer.")}</p></div>
          <div class="row top"><span class="n">3</span><p class="p grow"><span class="b">{t("Sets how adventurous it may be")}</span> {t("when it chooses for you.")}</p></div>
        </div>
        <p class="p meta">{t("About 5 minutes. Anything you skip can be done later, on its own, from setup, in the header.")}</p>

      {:else if step === "sound"}
        <h1 class="h">{t("connect Spotify for sound")}</h1>
        <p class="p">{t("forkstify becomes one of your Spotify devices, like a speaker. You choose it from your phone: nothing to type, and no password ever goes through forkstify.")}</p>
        <div class="row top wide">
          <div class="phone" aria-label={t("what you will see on your phone")}>
            <span class="small meta phone-t">{t("on your phone · connect to a device")}</span>
            <span class="dev">{t("this phone")}</span>
            <span class="dev me" class:on={sound === "connected"}>{@render devices()}<span class="mono">{setup?.device ?? "forkstify"}</span></span>
            <span class="dev">{t("living room speaker")}</span>
          </div>
          <div class="stack how">
            <div class="row"><span class="n">1</span><span>{t("Open")} <span class="b">Spotify</span> {t("on your phone")}</span></div>
            <div class="row"><span class="n">2</span><span>{t("Tap the")} <span class="b">{t("devices")}</span> {t("icon")} {@render devices()}</span></div>
            <div class="row"><span class="n">3</span><span>{t("Choose")} <span class="mono b">{setup?.device ?? "forkstify"}</span></span></div>
            {#if sound === "waiting" && reach && "Blocked" in reach}
              {@const blocked = reach.Blocked}
              <div class="box bad" role="alert"><h2 class="box-t">{t("Your phone found forkstify but can't reach it")}</h2>
                <p class="p">{blocked.firewall === "Ufw" ? t("ufw, this computer's firewall, turns away the device at {from}.", { from: blocked.from })
                  : blocked.firewall === "Firewalld" ? t("firewalld, this computer's firewall, turns away the device at {from}.", { from: blocked.from })
                  : t("Something on this computer turns away the device at {from}: a firewall, most likely.", { from: blocked.from })}</p>
                {#if blocked.command}
                  <p class="p">{t("Run this once in a terminal: it lets your local network in, on forkstify's port only.")}</p>
                  <div class="row cmd"><code class="mono grow">{blocked.command}</code><button class="btn" onclick={() => copyCommand(blocked.command ?? "")}>{copied ? t("copied") : t("copy")}</button></div>
                {:else}
                  <p class="p">{t("Let TCP port {port} in from your local network, in your firewall's settings.", { port: 57500 })}</p>
                {/if}
                <p class="p">{t("forkstify keeps waiting: your phone connects as soon as the way is open. Or skip it, the browser way works without it.")}</p>
                <div class="row"><button class="btn pri" onclick={soundThroughBrowser}>{t("connect through the browser")}</button></div></div>
            {:else if sound === "waiting"}
              <div class="box" role="status"><h2 class="box-t">{@render pulse()}{reach && "Reached" in reach ? t("your phone sees forkstify")
                  : reach && "Seen" in reach ? t("a device is looking for forkstify…") : t("waiting for your phone…")}</h2>
                {#if reach && "Reached" in reach}<p class="p">{t("Choose {device} in the list on your phone.", { device: setup?.device ?? "forkstify" })}</p>{/if}
                <div class="row"><button class="lnk" onclick={() => (sound = "hidden")}>{t("my phone doesn't show forkstify")}</button><button class="lnk" onclick={soundThroughBrowser}>{t("use the browser instead")}</button></div></div>
            {:else if sound === "browser"}
              <div class="box" role="status"><h2 class="box-t">{@render pulse()}{t("waiting for your browser…")}</h2><p class="p">{t("A Spotify page has opened in your browser. Approve it there, then come back here.")}</p>
                <div class="row"><button class="lnk" onclick={() => setupReopen()}>{t("open the page again")}</button><button class="lnk" onclick={listenForPhone}>{t("back to the phone way")}</button></div></div>
            {:else if sound === "hidden"}
              <div class="box"><h2 class="box-t">{t("Your phone doesn't show forkstify?")}</h2>
                <p class="p">{t("Two usual reasons. Your phone and this computer are not on the same Wi-Fi. Or this computer blocks incoming connections: Windows asks “Allow access?” the first time forkstify opens, and some Linux firewalls block it without asking.")}</p>
                <p class="p">{t("You don't have to fix it: the browser way works without it.")}</p>
                <div class="row"><button class="btn pri" onclick={soundThroughBrowser}>{t("connect through the browser")}</button><button class="btn" onclick={listenForPhone}>{t("keep waiting for my phone")}</button></div></div>
            {:else if sound === "failed"}
              <div class="box bad" role="alert"><h2 class="box-t">{t("Spotify didn't answer")}</h2><p class="p">{t("Nothing was changed. Check that this computer is online, then try again.")}</p>
                {#if soundWhy}<p class="p small meta mono">{soundWhy}</p>{/if}
                <div class="row"><button class="btn" onclick={listenForPhone}>{t("try again")}</button><button class="lnk" onclick={soundThroughBrowser}>{t("use the browser instead")}</button></div></div>
            {:else}
              <div class="box ok" role="status"><h2 class="box-t">✓ {soundWho ? t("connected as {who}", { who: soundWho }) : t("connected")}</h2><p class="p">{soundWho ? t("{device} is now one of your Spotify devices. You can put your phone down.", { device: setup?.device ?? "" }) : t("{device} is already one of your Spotify devices. You can put your phone down.", { device: setup?.device ?? "" })}</p></div>
            {/if}
          </div>
        </div>

      {:else if step === "catalog"}
        <h1 class="h">{t("where should your catalog live?")}</h1>
        <p class="p">{t("Your catalog is the artist cards and the links between them: what branches are built from. It starts as a copy of the shared catalog, and it is yours to edit.")}</p>
        {#if !done}
          <div role="radiogroup" aria-label={t("where your catalog lives")} class="stack">
            <button role="radio" aria-checked={where === "local"} class="opt" class:on={where === "local"} disabled={!!working} onclick={() => (where = "local")}>
              <span class="radio" aria-hidden="true"></span><span class="stack tight"><span class="b">{t("on this computer")}</span><span>{t("Nothing to create. It works right away.")}</span></span></button>
            <button role="radio" aria-checked={where === "git"} class="opt" class:on={where === "git"} disabled={!!working} onclick={() => (where = "git")}>
              <span class="radio" aria-hidden="true"></span><span class="stack tight"><span class="b">{t("in a git repository of yours")}</span><span>{t("Any host: GitHub, Forgejo, Gitea, your own server. You keep control of the storage and can sync several computers.")}</span></span></button>
            {#if where === "git" && setup}
              <div class="stack indent">
                <label for="repo" class="small meta">{t("repository address")}</label>
                <div class="row"><input id="repo" class="field grow" type="text" placeholder={t("https://… or git@…")} bind:value={url} disabled={!!working} />
                  <button class="btn" onclick={check} disabled={!url.trim() || checking || !!working}>{checking ? t("checking…") : t("check access")}</button></div>
                {#if url.trim().startsWith("https://")}
                  <label class="small meta" for="token">{t("access token — only if the host asks for one; SSH addresses use your SSH key")}</label>
                  <input id="token" class="field" type="password" placeholder={t("kept on this computer only")} bind:value={token} disabled={!!working} />
                {/if}
                {#if access}<p class="p small" class:okc={access.ok} class:warn={!access.ok}>{access.text}</p>{/if}
                {#if !url.trim()}
                  <p class="p small meta">{setup.gh ? t("I don't have one yet: leave the address empty, and forkstify forks the shared catalog on your GitHub account (gh).") : t("No repository yet? Create an empty one on your host and paste its address: the shared catalog will be pushed into it.")}</p>
                {/if}
              </div>
            {/if}
            <button role="radio" aria-checked={where === "hub"} class="opt" class:on={where === "hub"} disabled={!!working} onclick={() => (where = "hub")}>
              <span class="radio" aria-hidden="true"></span><span class="stack tight"><span class="b">{t("on a forkstify hub")}</span><span>{t("An account, and sync with nothing to manage. You sign in in your browser: no password goes through forkstify.")}</span></span></button>
            {#if where === "hub"}
              <div class="stack indent">
                <label class="small meta" for="hub">{t("the hub's address")}</label>
                <input id="hub" class="field" type="text" placeholder="https://…" bind:value={address} disabled={!!working} />
              </div>
            {/if}
          </div>
          {#if unsigned}
            <div class="stack">
              <p class="p small meta">{t("forkstify saves your catalog's changes with git, which signs them. This computer has no git identity yet: it is written in the catalog only.")}</p>
              <div class="row">
                <input class="field grow" type="text" placeholder={t("your name")} aria-label={t("your name")} bind:value={name} disabled={!!working} />
                <input class="field grow" type="email" placeholder={t("your email")} aria-label={t("your email")} bind:value={mail} disabled={!!working} />
              </div>
            </div>
          {/if}
          <p class="p meta">{t("You can change your mind later without losing anything.")}</p>
        {/if}
        {#if working === "browser"}
          <div class="box" role="status"><h2 class="box-t">{@render pulse()}{t("waiting for your browser…")}</h2><p class="p">{t("The hub's sign-in page has opened in your browser. Sign in or create your account there, then come back here.")}</p>
            {#if browserUrl}<div class="row"><button class="lnk" onclick={() => setupReopen()}>{t("open the page again")}</button></div>{/if}</div>
        {:else if working === "fetching"}
          <div class="box" role="status"><h2 class="box-t">{@render pulse()}{t("getting the shared catalog…")}</h2></div>
        {:else if done}
          <div class="box ok" role="status"><h2 class="box-t">✓ {t("your catalog is ready")}</h2><p class="p">{done}.</p></div>
        {:else}
          <div class="row"><button class="btn pri" onclick={getCatalog} disabled={!choosable}>{t("use this and get the shared catalog")}</button></div>
        {/if}
        {#if failed}<div class="box bad" role="alert"><h2 class="box-t">{t("That didn't work")}</h2><p class="p small mono">{failed}</p></div>{/if}

      {:else if step === "import"}
        <h1 class="h">{t("import your Spotify library")}</h1>
        <p class="p">{t("What you liked and who you follow become “what you know”. It is read with the Spotify sign-in of the sound: nothing more to authorize. Usually under a minute; you can stop at any time.")}</p>
        <p class="p row top">{@render lock()}<span class="grow"><span class="b">{t("It only reads, and it stays on this computer.")}</span> {t("forkstify never posts, never follows, never changes a playlist. What comes from Spotify is never published, not even if you share your catalog later.")}</span></p>
          <div class="box">
            {#each SOURCES as source}
              {@const b = bar(source)}
              <div class="stack bar-row">
                <div class="row between"><span class="b">{t(source)}</span><span class="mono small">{b.text}</span></div>
                <div class="bar" class:full={b.full}><span style="width: {b.pct}%"></span></div>
              </div>
            {/each}
          </div>
          {#if imp === "idle"}
            <div class="row"><button class="btn pri" onclick={importLibrary}>{t("import my library")}</button></div>
          {:else if imp === "running"}
            <div class="row" role="status">{@render pulse()}<span>{t("importing…")}</span><button class="btn" onclick={stopImport}>{t("cancel")}</button></div>
          {:else if imp === "cancelled"}
            <div class="row" role="status"><span>{setup?.harvested ? t("Stopped. Nothing was changed: your previous import stays.") : t("Stopped. Nothing was changed.")}</span><button class="btn" onclick={importLibrary}>{t("start again")}</button></div>
          {:else if imp === "failed"}
            <div class="box bad" role="alert"><h2 class="box-t">{t("Spotify stopped answering on the way")}</h2><p class="p">{t("Nothing was changed. Check that this computer is online, then try again.")}</p>
              {#if impWhy}<p class="p small meta mono">{impWhy}</p>{/if}
              <div class="row"><button class="btn" onclick={importLibrary}>{t("try again")}</button></div></div>
          {:else}
            <div class="box ok" role="status"><h2 class="box-t">✓ {t("imported")}</h2>
              <p class="p">{before
                ? fill(plural(artists ?? 0, "forkstify knows {count} artist from your library, imported on {when}.", "forkstify knows {count} artists from your library, imported on {when}."), { count: fmt(artists ?? 0), when: before })
                : fill(plural(artists ?? 0, "forkstify now knows {count} artist from your library.", "forkstify now knows {count} artists from your library."), { count: fmt(artists ?? 0) })}</p>
              {#if before}<div class="row"><button class="btn" onclick={importLibrary}>{t("import again")}</button></div>{/if}</div>
          {/if}

      {:else if step === "playlists"}
        <h1 class="h">{t("which playlists count as known?")}</h1>
        <p class="p">{t("Tracks in the playlists you check count as music you know, like your liked tracks. Leave out the ones you only follow out of curiosity.")}</p>
        {#if !harvested}
          <div class="box"><p class="p">{t("Import your library first (step 5): the playlists add to it.")}</p></div>
        {:else if pl === "loading" || pl === "idle"}
          <div class="row" role="status">{@render pulse()}<span>{t("listing your playlists…")}</span></div>
        {:else if pl === "failed" && lists.length === 0}
          <div class="box bad" role="alert"><h2 class="box-t">{t("Spotify didn't answer")}</h2>
            {#if plWhy}<p class="p small meta mono">{plWhy}</p>{/if}
            <div class="row"><button class="btn" onclick={listPlaylists}>{t("try again")}</button></div></div>
        {:else}
          <div class="stack lists">
            <div class="pl head small" aria-hidden="true"><span></span><span>{t("playlist")}</span><span>{t("tracks")}</span><span>{t("by")}</span></div>
            {#each lists as p}
              <button role="checkbox" aria-checked={p.ticked} class="pl" class:on={p.ticked} disabled={pl === "counting"} onclick={() => (p.ticked = !p.ticked)}>
                <span class="chk" aria-hidden="true">✓</span><span class="pl-n mono">{p.name}</span><span class="mono small">{fmt(p.tracks)}</span><span class="small">{OWNER[p.owner] ? t(OWNER[p.owner]) : p.owner}</span>
              </button>
            {:else}
              <p class="p meta">{t("You have no playlists.")}</p>
            {/each}
          </div>
          <p class="p"><span class="b">{plural(ticked.length, "{n} playlist counts as known", "{n} playlists count as known")} · {fill(plural(ticked.reduce((n, p) => n + p.tracks, 0), "{count} track", "{count} tracks"), { count: fmt(ticked.reduce((n, p) => n + p.tracks, 0)) })}</span> <span class="meta">· {t("your choice is remembered for next time.")}</span></p>
          {#if pl === "counting"}
            <div class="row" role="status">{@render pulse()}<span class="mono">{counting ? t("counting {source} · {done} of {total}", { source: t(counting.source), done: fmt(counting.done), total: fmt(counting.total) }) : t("counting…")}</span></div>
          {/if}
          {#if plWhy}<p class="p small warn">{plWhy}</p>{/if}
        {/if}

      {:else if step === "comfort"}
        <h1 class="h">{t("how far may it go on its own?")}</h1>
        <p class="p">{t("When a fork comes and you don't choose,")} <span class="b">{t("forkstify chooses on its own")}</span>{t(". The comfort zone says how close to what you know it has to stay. You can change it at any moment while listening.")}</p>
        <div class="box" role="group" aria-label={t("comfort zone")}>
          <div class="row between base"><span class="meta">{t("comfort zone")}</span><span class="mono dial-word">{comfort} · {t(COMFORT[comfort])}</span></div>
          <div class="cbs">
            {#each COMFORT as word, n}
              <button class="cb" class:fill={n <= comfort} class:cur={n === comfort} class:first={n === 0} class:last={n === 5}
                aria-label={t("comfort {n}, {word}", { n, word: t(word) })} aria-pressed={n === comfort} onclick={() => (comfort = n)}><span class="cb-bar"></span><span>{n}</span></button>
            {/each}
          </div>
          <div class="row between small meta"><span>0 · {t(COMFORT[0])}</span><span>5 · {t(COMFORT[5])}</span></div>
          <p class="p">{t(LINES[comfort])}</p>
        </div>

      {:else if step === "coverage"}
        <h1 class="h">{t("a card for every artist of your library")}</h1>
        {#if !harvested}
          <div class="box"><p class="p">{t("Import your library first (step 5): the cards to make come from it.")}</p></div>
        {:else if covState === "loading" || covState === "idle"}
          <div class="row" role="status">{@render pulse()}<span>{t("looking at your catalog…")}</span></div>
        {:else if covState === "failed" && !cov}
          <div class="box bad" role="alert"><h2 class="box-t">{t("That didn't work")}</h2>
            {#if covWhy}<p class="p small meta mono">{covWhy}</p>{/if}
            <div class="row"><button class="btn" onclick={readCoverage}>{t("try again")}</button></div></div>
        {:else if cov}
          {@const n = cov.missing.length}
          <p class="p">{t("A branch can only start from an artist that has a card.")} <span class="b">{t("{with} of your {top} most present artists already have one.", { with: cov.top_with, top: cov.top })}</span>
            {#if n > 0}{plural(n, "forkstify can create the {n} card still missing, in a moment.", "forkstify can create the {n} cards still missing, in a moment.")}{/if}</p>
          {#if n === 0}
            <div class="box ok" role="status"><h2 class="box-t">✓ {t("every artist of your library has a card")}</h2></div>
          {:else if covState === "ready"}
            <div class="row"><button class="btn pri" onclick={makeCards}>{plural(n, "create {n} card", "create {n} cards")}</button></div>
          {:else}
            <div class="box">
              <div class="row between">
                <h2 class="box-t">{#if covState === "running" || covState === "vectorizing"}{@render pulse()}{/if}{covState === "running" ? t("creating cards…") : covState === "vectorizing" ? (cov.model_cached ? t("vectorizing…") : t("vectorizing — the first time, the model downloads (241 MB)")) : covState === "stopped" ? plural(covered?.made ?? 0, "stopped · {n} card kept", "stopped · {n} cards kept") : covState === "done" ? "✓ " + plural(covered?.made ?? 0, "{n} card created", "{n} cards created") : t("stopped|cards")}</h2>
                <span class="mono small">{t("{done} of {total}", { done: covDone, total: n })}</span>
              </div>
              <div class="bar cat" class:full={covDone >= n}><span style="width: {Math.round((100 * covDone) / n)}%"></span></div>
              <div class="cv">
                {#each cov.missing as artist, i}
                  {@const m = cardMark(i)}
                  <span class="cv-i" class:cv-done={m === "✓"} class:cv-now={m === "…"} class:cv-bad={m === "✕"}><span class="cv-m" aria-hidden="true">{m}</span><span class="mono">{artist}</span></span>
                {/each}
              </div>
              {#if covState === "running"}
                <div class="row"><button class="btn" onclick={() => setupCancel()}>{t("stop here")}</button><span class="meta">{t("cards already created are kept")}</span></div>
              {:else if covState === "stopped"}
                <div class="row"><button class="btn" onclick={makeCards}>{t("create the rest")}</button><span class="meta">{t("or continue: you can do it later from setup, in the header")}</span></div>
              {/if}
              {#each covFailed as f}<p class="p small meta">✕ {f.why}</p>{/each}
              {#if covered && covered.queued > 0}<p class="p small meta">{plural(covered.queued, "{n} more thing to look for again: forkstify does it behind, once open.", "{n} more things to look for again: forkstify does them behind, once open.")}</p>{/if}
              {#if covered?.note}<p class="p small warn">{covered.note}</p>{/if}
              {#if covWhy}<p class="p small warn">{covWhy}</p>{/if}
            </div>
          {/if}
        {/if}

      {:else}
        <h1 class="h">{t("you're ready")}</h1>
        <div class="stack sums">
          {#each summary as r}<div class="sum" class:sum-off={r.off}><span class="meta">{r.label}</span><span class="sum-v mono">{r.value}</span></div>{/each}
        </div>
        <div class="stack go-row">
          <button class="btn go" onclick={finish}>{t("open forkstify")}</button>
          <span class="meta">{t("Then pick an artist on the home page, or let forkstify draw one.")}</span>
        </div>
        {#if failed}<p class="p warn">{failed}</p>{/if}
      {/if}
    </div>

    {#if step !== "ready"}
      <div class="foot">
        {#if only}
          <button class="btn" onclick={leave}>{t("back to setup")}</button>
        {:else if at > 1}
          <button class="btn" onclick={previous} disabled={busy}>{t("back")}</button>
        {/if}
        <span class="grow"></span>
        {#if canSkip}<button class="lnk" onclick={skip} disabled={busy}>{t("skip for now")}</button>{/if}
        <button class="btn pri" class:off={!complete || busy} aria-disabled={!complete || busy} title={complete ? "" : t(NEED[step] ?? "")}
          onclick={next}>{only ? t("done") : step === "welcome" ? t("get started") : t("continue")}</button>
      </div>
    {/if}
  </main>
</div>

<style>
  /* the assistant on Signal: a glass rail of steps, the step in a column */
  .su { display: flex; min-height: 100vh; }
  .su.only { min-height: 0; }
  .rail { flex: none; width: 300px; padding: 32px 24px; border-right: 1px solid var(--line); background: rgba(15, 18, 32, .6);
    display: flex; flex-direction: column; gap: 24px; }
  .wordmark { font-family: var(--font-mono); font-weight: 700; color: var(--ink); }
  .steps { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 2px; }
  .step { display: grid; grid-template-columns: 30px minmax(0, 1fr); column-gap: 12px; align-items: center; width: 100%;
    min-height: 48px; padding: 6px 10px; border-radius: 12px; text-align: left; color: var(--ink-quiet); }
  .step:not(:disabled):hover { background: var(--veil-2); color: var(--ink); }
  .step:disabled { cursor: default; }
  .dot { grid-row: 1 / 3; width: 30px; height: 30px; border-radius: 50%; border: 1.5px solid var(--line-strong);
    display: inline-flex; align-items: center; justify-content: center; font-family: var(--font-display); font-weight: 700; font-size: 12px; }
  .step-t { grid-column: 2; }
  .step-s { grid-column: 2; font-size: var(--size-label); color: var(--ink-quiet); }
  .step.cur { color: var(--ink); font-weight: 600; background: var(--role-branch-tint); }
  .step.cur .dot { border-color: var(--role-branch); background: var(--role-branch); color: #0B0D18; box-shadow: 0 0 0 5px var(--role-branch-tint); }
  .step.done .dot { border: 0; background: var(--role-playing-tint); color: var(--role-playing); }
  .step.skip .dot { border-style: dashed; }
  .rail-foot { margin: auto 0 0; font-size: var(--size-meta); color: var(--ink-quiet); }

  .stage { flex: 1; min-width: 0; display: flex; flex-direction: column; }
  .col { flex: 1; width: 100%; max-width: 780px; margin: 0 auto; padding: 32px 48px 48px; display: flex; flex-direction: column; gap: 20px; }
  .foot { display: flex; align-items: center; gap: 12px; margin: 0 24px 24px; padding: 14px 22px; border-radius: var(--radius-l);
    background: rgba(15, 18, 32, .88); border: 1px solid var(--line-strong); box-shadow: 0 20px 50px rgba(0, 0, 0, .5); }
  .kick { font-size: var(--size-label); letter-spacing: var(--track-label); text-transform: uppercase; color: var(--ink-quiet); }
  .back { align-self: flex-start; }
  .h { margin: 0; font-family: var(--font-display); font-weight: 700; font-size: 48px; line-height: 1.05; letter-spacing: var(--track-tight); color: var(--ink); }
  .p { margin: 0; max-width: 66ch; color: var(--ink); }
  .b { color: var(--ink); font-weight: 600; }
  .grow { flex: 1 1 0; }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: 12px 14px; }
  .row.top { align-items: flex-start; }
  .row.wide { gap: 24px; }
  .row.between { justify-content: space-between; }
  .row.base { align-items: baseline; }
  .stack { display: flex; flex-direction: column; gap: 12px; }
  .stack.tight { gap: 0; }
  .indent { margin-left: 52px; }
  .ico { flex: none; display: block; }
  .ico.inline { display: inline-block; vertical-align: -3px; }
  .btn:disabled { opacity: .4; cursor: not-allowed; }
  .pri { background: var(--grad-action); border-color: transparent; color: #0B0D18; box-shadow: 0 8px 28px rgba(167, 139, 255, .35); }
  .pri:hover { background: var(--grad-action); filter: brightness(1.1); }
  .off, .off:hover { opacity: .4; cursor: not-allowed; }
  .go { height: 52px; padding: 0 28px; background: var(--role-playing); border-color: transparent; color: var(--ink-on-light);
    font-size: var(--size-name); box-shadow: 0 8px 28px rgba(61, 242, 176, .3); }
  .go:hover { background: var(--role-playing); filter: brightness(1.08); }
  .go-row { align-items: flex-start; gap: 14px; margin-top: 14px; }
  .lnk { min-height: 32px; color: var(--role-catalog); text-decoration: underline; text-underline-offset: 3px; }
  .lnk:hover { color: var(--ink); }
  /* a state box: glass, edged by how it went */
  .box { padding: 22px; border-radius: var(--radius-l); background: var(--veil-1); border: 1px solid var(--line);
    display: flex; flex-direction: column; gap: 12px; }
  .box-t { display: flex; align-items: center; gap: 12px; margin: 0; font-family: var(--font-display); font-size: var(--size-name); font-weight: 600; color: var(--ink); }
  .box.ok { border-color: rgba(61, 242, 176, .4); background: var(--role-playing-tint); }
  .box.ok .box-t { color: var(--role-playing); }
  .box.bad { border-color: rgba(255, 92, 122, .45); background: var(--role-danger-tint); }
  .box.bad .box-t { color: var(--role-danger); }
  .cmd { gap: 12px; align-items: center; }
  .cmd code { padding: 10px 12px; border-radius: var(--radius-s); background: var(--veil-2); border: 1px solid var(--line);
    font-size: var(--size-meta); user-select: all; overflow-wrap: anywhere; }
  .pulse { flex: none; width: 10px; height: 10px; border-radius: 50%; background: var(--role-playing); box-shadow: 0 0 0 5px var(--role-playing-tint); animation: pulse 1.2s ease-in-out infinite; }
  @keyframes pulse { 50% { opacity: .3; } }
  @media (prefers-reduced-motion: reduce) { .pulse { animation: none; } }
  .n { flex: none; width: 30px; height: 30px; border-radius: 50%; border: 2px solid var(--role-branch); display: inline-flex;
    align-items: center; justify-content: center; font-family: var(--font-display); font-weight: 700; font-size: 13px; color: var(--role-branch); }
  .phone { flex: none; width: 236px; padding: 16px 12px; border: 2px solid var(--line-strong); border-radius: 30px; background: var(--veil-1);
    display: flex; flex-direction: column; gap: 4px; }
  .phone-t { padding: 0 12px 8px; }
  .dev { display: flex; align-items: center; gap: 10px; min-height: 44px; padding: 0 12px; border-radius: 12px; color: var(--ink-quiet); }
  .dev.me { border: 1px solid var(--line-strong); color: var(--ink); font-weight: 600; }
  .dev.on { border-color: var(--role-playing); background: var(--role-playing-tint); color: var(--role-playing); }
  .how { flex: 1 1 300px; min-width: 0; gap: 14px; }
  .opt { display: flex; align-items: flex-start; gap: 14px; width: 100%; padding: 16px 20px; border-radius: var(--radius);
    border: 1px solid var(--line); background: var(--veil-1); text-align: left; }
  .opt:hover { background: var(--veil-2); }
  .opt.on { border-color: rgba(61, 242, 176, .5); background: var(--role-playing-tint); }
  .radio { flex: none; width: 20px; height: 20px; margin-top: 2px; border-radius: 50%; border: 1.5px solid var(--ink-quiet); }
  .opt.on .radio { border: 6px solid var(--role-playing); }
  .field { height: 44px; padding: 0 16px; background: var(--veil-1); color: var(--ink); border: 1px solid var(--line-strong); border-radius: 12px;
    font-family: var(--font-mono); font-size: var(--size-meta); min-width: 0; }
  .field:focus { outline: none; border-color: var(--role-branch); box-shadow: 0 0 0 4px var(--role-branch-tint); }
  .bar-row { gap: 8px; }
  .bar { height: 6px; border-radius: 3px; background: var(--veil-3); overflow: hidden; }
  .bar span { display: block; height: 100%; border-radius: 3px; background: var(--grad-journey); transition: width .3s; }
  .bar.cat span { background: var(--role-catalog); }
  .bar.full span { background: var(--role-playing); }
  .lists { gap: 0; max-height: 420px; overflow-y: auto; }
  .pl { display: grid; grid-template-columns: 20px minmax(0, 1fr) 80px 90px; gap: 0 16px; align-items: center; width: 100%;
    min-height: 44px; padding: 0 12px; border-radius: 12px; text-align: left; color: var(--ink-quiet); }
  .pl + .pl { border-top: 1px solid var(--line); }
  .pl:not(.head):hover { background: var(--veil-2); }
  .pl.head { min-height: 32px; cursor: default; font-size: 11px; letter-spacing: .1em; text-transform: uppercase; color: var(--ink-faint); }
  .pl-n { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .chk { width: 20px; height: 20px; border-radius: 6px; border: 1.5px solid var(--ink-quiet); display: inline-flex;
    align-items: center; justify-content: center; font-size: 12px; line-height: 1; color: transparent; }
  .pl.on .chk { background: var(--role-playing); border-color: var(--role-playing); color: var(--ink-on-light); }
  .pl.on .pl-n { color: var(--ink); font-weight: 600; }
  .dial-word { font-family: var(--font-display); font-size: 20px; font-weight: 700; color: var(--role-comfort); }
  .cbs { display: flex; gap: 4px; }
  .cb { flex: 1; display: flex; flex-direction: column; gap: 8px; min-height: 44px; text-align: center; font-family: var(--font-display); color: var(--ink-quiet); }
  .cb:hover { color: var(--ink); }
  .cb-bar { display: block; height: 12px; border-radius: 4px; background: var(--veil-3); }
  .cb.fill .cb-bar { background: var(--role-comfort-tint); }
  .cb.cur .cb-bar { background: var(--role-comfort); box-shadow: 0 0 0 4px var(--role-comfort-tint); }
  .cb.cur { color: var(--role-comfort); font-weight: 700; }
  .cv { display: grid; grid-template-columns: repeat(auto-fill, minmax(200px, 1fr)); gap: 6px 18px; }
  .cv-i { display: flex; align-items: center; gap: 10px; min-height: 28px; color: var(--ink-quiet); }
  .cv-m { flex: none; width: 16px; text-align: center; }
  .cv-done { color: var(--ink); }
  .cv-done .cv-m { color: var(--role-playing); }
  .cv-now { color: var(--ink); font-weight: 600; }
  .cv-bad .cv-m { color: var(--role-danger); }
  .sums { gap: 0; }
  .sum { display: grid; grid-template-columns: 150px minmax(0, 1fr); gap: 0 18px; padding: 12px 0; }
  .sum + .sum { border-top: 1px solid var(--line); }
  .sum-v { color: var(--ink); font-weight: 600; }
  .sum-off .sum-v { color: var(--ink-quiet); font-weight: 400; }
  .okc { color: var(--role-playing); }
  .warn { color: var(--role-danger); }

  @media (max-width: 1000px) {
    .su { flex-direction: column; }
    .rail { width: auto; flex-direction: row; align-items: center; gap: 14px; padding: 12px 18px; border-right: 0; border-bottom: 1px solid var(--line); }
    .steps { flex-direction: row; flex: 1; gap: 0; }
    .step { display: flex; width: auto; min-width: 36px; justify-content: center; padding: 4px; background: none; }
    .step-t, .step-s, .rail-foot { display: none; }
    .col { padding: 24px; }
  }
</style>

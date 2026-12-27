<script lang="ts">
  // Creating the cards of the library (0094), after the mockups "Setup ·
  // creating the cards" (2026-12-27): the progress, then the artists in a
  // window that scrolls on its own, those to identify by hand (0097)
  // beside it — nothing to scroll the page for.
  import { onMount } from "svelte";
  import { openArtist, setupCancel, onCardReady, onNotice } from "../lib/frontier";
  import { t, plural, lang } from "../lib/i18n/index.svelte";
  import type { Covering, Mark } from "../lib/covering.svelte";
  import type { ToIdentify } from "../lib/bindings/ToIdentify";
  import type { Unidentified } from "../lib/bindings/Unidentified";
  import Icon from "./Icon.svelte";
  import IdsEditor from "./IdsEditor.svelte";

  let { run }: { run: Covering } = $props();

  type Tab = "now" | "made" | "wait" | "need";
  let chosen = $state<Tab | null>(null);
  let find = $state("");
  let naming = $state<ToIdentify | null>(null);
  let wrong = $state<string | null>(null);

  const n = $derived(run.cov?.missing.length ?? 0);
  const over = $derived(run.phase === "done" || run.phase === "stopped" || run.phase === "failed");
  const first: Tab = $derived(run.phase === "running" ? "now" : run.phase === "ready" ? "wait" : "made");
  const tabs = $derived.by((): { key: Tab; label: string; n: number | null }[] => [
    ...(run.phase === "running" ? [{ key: "now" as const, label: t("now|cards"), n: null }] : []),
    ...(run.phase !== "ready" ? [{ key: "made" as const, label: t("created|cards"), n: run.made.length }] : []),
    ...(run.waiting.length ? [{ key: "wait" as const, label: t("waiting|cards"), n: run.waiting.length }] : []),
    ...(run.need.length ? [{ key: "need" as const, label: t("need you|cards"), n: run.need.length }] : []),
  ]);
  const tab: Tab = $derived(chosen && tabs.some((x) => x.key === chosen) ? chosen : first);

  const az = (names: string[]) => [...names].sort((a, b) => a.localeCompare(b, lang.code, { sensitivity: "base", numeric: true }));
  const plain = (s: string) => s.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
  const asked = $derived(plain(find.trim()));
  const everyone = $derived([...new Set([...run.made, ...run.queue])]);
  const rows = $derived.by((): string[] => {
    if (asked) return az(everyone.filter((a) => plain(a).includes(asked)));
    if (tab === "now") return run.queue.slice(Math.max(0, run.at - 3), run.at + 4);
    return tab === "wait" ? run.waiting : az(run.made);
  });

  const WORD: Record<Mark, string> = { made: "created|card", now: "creating…|card", wait: "", need: "needs you|card", later: "looked for again later|card" };
  const WHY: Record<Unidentified, string> = {
    NotFound: "no artist of that name on MusicBrainz",
    SomebodyElse: "MusicBrainz's artist of that name is another Spotify artist",
    Unproven: "an artist of that name, but none of their titles on this Spotify page",
    NotInFilesYet: "its MusicBrainz id is not in the hub's files yet — tried again at their next build",
    Other: "not identified",
  };

  const left = $derived.by(() => {
    if (run.left === null) return "";
    const minutes = Math.round(run.left / 60);
    return " · " + (run.left < 60 ? t("less than a minute left") : plural(minutes, "about {n} minute left", "about {n} minutes left"));
  });
  /** What stands between stars is lit. */
  const title = $derived(over ? plural(run.made.length, "*{n} card* created", "*{n} cards* created")
    : run.phase === "ready" ? plural(n, "*{n} card* to create", "*{n} cards* to create")
    : plural(run.total, "creating *{n} card*", "creating *{n} cards*"));
  const share = (part: number) => `width: ${run.total ? (100 * part) / run.total : 0}%`;

  onMount(() => {
    run.refresh();
    const ready = onCardReady(() => run.refresh());
    const told = onNotice((x) => {
      if (typeof x === "object" && ("CardGenerated" in x || "GenerationFailed" in x)) run.refresh();
    });
    return () => { ready.then((f) => f()); told.then((f) => f()); };
  });

  function act(done: Promise<void>) {
    wrong = null;
    done.catch((why) => (wrong = String(why)));
  }
  function identify(ids: { musicbrainz: string | null; spotify: string | null }) {
    const who = naming;
    if (!who || !ids.musicbrainz) return;
    naming = null;
    act(run.identify(who.name, ids.musicbrainz, ids.spotify));
  }
</script>

<div class="cc">
  {#if run.phase === "idle" || (run.phase === "loading" && !run.cov)}
    <h1>{t("a card for every artist of your library")}</h1>
    <p class="meta" role="status">{t("looking at your catalog…")}</p>
  {:else if !run.cov}
    <h1>{t("a card for every artist of your library")}</h1>
    <div class="box bad" role="alert"><h2 class="sg-title">{t("That didn't work")}</h2>
      {#if run.why}<p class="small meta">{run.why}</p>{/if}
      <div><button class="sg-btn sg-btn-s" onclick={() => run.read()}>{t("try again")}</button></div></div>
  {:else if n === 0 && !run.made.length}
    <h1>{t("a card for every artist of your library")}</h1>
    <div class="box ok" role="status"><h2 class="sg-title">✓ {t("every artist of your library has a card")}</h2></div>
  {:else}
    <div class="top">
      <h1>{#each title.split("*") as part, i}{#if i % 2}<em>{part}</em>{:else}{part}{/if}{/each}</h1>
      <p class="meta sub">{#if run.phase === "done"}{t("A branch can now start from almost every artist of your library.")}
        {:else}{t("A branch can only start from an artist that has a card.")} <b>{t("{with} of your {top} most present artists already have one.", { with: run.cov.top_with, top: run.cov.top })}</b>{/if}</p>
    </div>

    <section class="prog" aria-label={t("progress")}>
      <div class="line">
        <p class="num tn grow" role="status">
          {#if run.phase === "ready"}{n} <small>{n > 60 ? t("cards, in a few minutes") : t("cards, in a moment")}</small>
          {:else if run.phase === "vectorizing"}{run.made.length} <small>{run.cov.model_cached ? t("cards created · a last look at them all…") : t("cards created · a last look at them all; the first time, a model downloads (241 MB)")}</small>
          {:else if over}{run.made.length} <small>{t("of {total} cards created", { total: run.total })}{#if run.need.length}{" · "}{plural(run.need.length, "{n} still needs you", "{n} still need you")}{/if}</small>
          {:else}{run.tried} <small>{t("of {total} cards", { total: run.total })}{left}</small>{/if}
        </p>
        {#if run.phase === "ready"}
          <button class="sg-btn sg-btn-main" onclick={() => run.start()}>{plural(n, "create {n} card", "create {n} cards")}</button>
        {:else if run.phase === "running"}
          <span class="small meta">{t("cards already created are kept")}</span>
          <button class="sg-btn sg-btn-s" onclick={() => setupCancel()}>{t("stop here")}</button>
        {:else if run.phase === "vectorizing"}
          <span class="sg-spin" aria-hidden="true"></span>
        {:else if run.phase === "stopped" || run.phase === "failed"}
          <button class="sg-btn sg-btn-s" onclick={() => run.start()}>{t("create the rest")}</button>
        {/if}
      </div>
      <div class="bar" aria-hidden="true"><i class="ok" style={share(run.made.length)}></i><i class="ko" style={share(run.missed.length)}></i></div>
      <div class="tabs">
        {#each tabs as x (x.key)}
          <button class="tab" class:warn={x.key === "need"} aria-pressed={!asked && tab === x.key} onclick={() => { chosen = x.key; find = ""; }}>{x.label}{#if x.n !== null} <b class="tn">{x.n}</b>{/if}</button>
        {/each}
        <span class="grow"></span>
        <label class="find"><Icon name="search" size={16} />
          <input type="search" bind:value={find} aria-label={t("find an artist|cards")} placeholder={plural(everyone.length, "find an artist|cards", "find an artist among {n}")} /></label>
      </div>
      {#if run.covered && run.covered.queued > 0}<p class="small meta">{plural(run.covered.queued, "{n} more thing to look for again: forkstify does it behind, once open.", "{n} more things to look for again: forkstify does them behind, once open.")}</p>{/if}
      {#if run.covered?.note}<p class="small danger">{run.covered.note}</p>{/if}
      {#if run.why}<p class="small danger" role="alert">{run.why}</p>{/if}
    </section>

    <div class="two" class:alone={!run.rows.length || (tab === "need" && !asked)}>
      {#if run.rows.length}
        <section class="panel warn" aria-label={t("need you|cards")}>
          <div class="line base"><h2 class="sg-title grow">{run.need.length ? plural(run.need.length, "{n} needs you", "{n} need you") : t("nothing left for you to do")}</h2>
            <span class="small meta">{run.phase === "running" ? t("they do not stop the rest") : t("now or later")}</span></div>
          {#if wrong}<p class="small danger" role="alert">{t(wrong)}</p>{/if}
          <ul class="alerts">
            {#each run.rows as a (a.name)}
              <li class:quiet={a.ignored || a.mbid}>
                <div class="line"><span class="sg-name grow">{a.name}</span>
                  {#if a.spotify}<button class="out small" onclick={() => openArtist("spotify", a.spotify!)}>Spotify</button>{/if}
                  <button class="out small" title={t("search them on MusicBrainz")} onclick={() => openArtist("musicbrainz-search", a.name)}>MusicBrainz</button></div>
                <span class="small meta">{a.ignored ? t("set aside: no card") : a.mbid && a.why !== "NotInFilesYet" ? t("identified: its card comes once forkstify is free") : t(WHY[a.why])}</span>
                <div class="acts">
                  {#if a.ignored}
                    <button class="sg-btn sg-btn-s" onclick={() => act(run.setAside(a.name, false))}>{t("take back")}</button>
                  {:else}
                    <button class="sg-btn sg-btn-s" onclick={() => (naming = a)}>{t("find it by hand")}</button>
                    <button class="sg-btn sg-btn-s sg-btn-quiet" title={t("no card for this one: no longer counted missing")} onclick={() => act(run.setAside(a.name, true))}>{t("skip it")}</button>
                  {/if}
                </div>
              </li>
            {/each}
          </ul>
        </section>
      {/if}
      {#if asked || tab !== "need"}
        <section class="panel list" aria-label={t("the artists|cards")}>
          <div class="line base"><h2 class="sg-title grow">{asked ? t("found|cards") : tab === "now" ? t("right now") : tab === "wait" ? t("waiting|cards") : t("created|cards")}</h2>
            <span class="small meta">{asked ? plural(rows.length, "{n} artist", "{n} artists") : tab === "now" ? t("the last three, the one in progress, the next ones") : tab === "wait" ? t("the ones you play most first") : t("a to z")}</span></div>
          <ul class="win" class:now={tab === "now" && !asked}>
            {#each rows as name (name)}
              {@const m = run.mark(name)}
              <li class="r {m}">
                <i aria-hidden="true">{#if m === "made"}<Icon name="check" size={16} />{:else if m === "now"}<span class="sg-spin"></span>{:else}<span class="dot"></span>{/if}</i>
                <span class="who">{name}</span><span class="small meta">{WORD[m] ? t(WORD[m]) : ""}</span>
              </li>
            {/each}
            {#if !rows.length}<li class="r"><i></i><span class="meta">{asked ? t("no artist of that name here") : t("nothing yet|cards")}</span></li>{/if}
          </ul>
        </section>
      {/if}
    </div>
  {/if}
</div>

{#if naming}
  <IdsEditor name={naming.name} mbid={naming.mbid} spotify={naming.spotify} oncancel={() => (naming = null)} onsubmit={identify}
    consequence={t("its card is made from the MusicBrainz artist pasted — the Spotify id kept unless you paste another")} />
{/if}

<style>
  .cc { display: flex; flex-direction: column; gap: 20px; container-type: inline-size; }
  h1 { margin: 0; font-family: var(--font-display); font-weight: 700; font-size: 40px; line-height: 1.05; letter-spacing: var(--track-tight); }
  h1 em { font-style: normal; background: var(--grad-journey); -webkit-background-clip: text; background-clip: text; color: transparent; }
  p, ul { margin: 0; }
  .grow { flex: 1 1 0; }
  .top { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 46ch); gap: 16px 32px; align-items: end; }
  .sub b { color: var(--ink); font-weight: 600; }
  .line { display: flex; align-items: center; gap: 12px 16px; }
  .line.base { align-items: baseline; padding-bottom: 10px; }
  .danger { color: var(--role-danger); }
  .box, .prog, .panel { border-radius: var(--radius-l); background: var(--veil-1); border: 1px solid var(--line); }
  .box { display: flex; flex-direction: column; gap: 12px; padding: 22px; }
  .box .sg-title { margin: 0; }
  .box.ok { border-color: rgba(61, 242, 176, .4); background: var(--role-playing-tint); color: var(--role-playing); }
  .box.bad { border-color: rgba(255, 92, 122, .45); background: var(--role-danger-tint); }
  .prog { display: flex; flex-direction: column; gap: 14px; padding: 22px 28px; }
  .num { font-family: var(--font-display); font-weight: 700; font-size: 44px; line-height: 1; letter-spacing: var(--track-tight); }
  .num small { padding-left: 8px; font-family: var(--font-text); font-weight: 400; font-size: var(--size-text); letter-spacing: 0; color: var(--ink-quiet); }
  .bar { display: flex; height: 10px; border-radius: 5px; background: var(--veil-3); overflow: hidden; }
  .bar i { display: block; height: 100%; }
  .bar .ok { background: var(--grad-journey); }
  .bar .ko { background: var(--role-yours); }
  .tabs { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .tab { min-height: 34px; padding: 0 14px; border-radius: var(--radius-pill); border: 1px solid var(--line-strong); font-size: var(--size-meta); color: var(--ink-quiet); }
  .tab b { padding-left: 4px; font-family: var(--font-display); font-weight: 600; color: var(--ink); }
  .tab:hover { background: var(--veil-2); }
  .tab.warn, .tab.warn b { color: var(--role-yours); }
  .tab.warn { border-color: rgba(255, 200, 87, .5); }
  .tab[aria-pressed="true"] { background: var(--ink); border-color: var(--ink); color: var(--bg); font-weight: 600; }
  .tab[aria-pressed="true"] b { color: var(--bg); }
  .find { display: flex; align-items: center; gap: 10px; width: 250px; height: 40px; padding: 0 14px; border-radius: var(--radius-pill);
    border: 1px solid var(--line-strong); background: var(--veil-1); color: var(--ink-quiet); }
  .find:focus-within { border-color: var(--role-branch); box-shadow: 0 0 0 4px var(--role-branch-tint); }
  .find input { flex: 1; min-width: 0; border: 0; outline: none; background: none; color: var(--ink); font: inherit; font-size: var(--size-meta); }
  .two { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 400px); gap: 20px; }
  .two.alone { grid-template-columns: minmax(0, 1fr); }
  .panel { min-width: 0; padding: 20px 24px; }
  .panel .sg-title { margin: 0; }
  /* the alerts come first for a reader, and on top when narrow; beside
     the list, they stand at its right */
  .panel.warn { order: 1; border-color: rgba(255, 200, 87, .35); background: rgba(255, 200, 87, .06); }
  .panel.warn .sg-title { color: var(--role-yours); }
  .win, .alerts { list-style: none; padding: 0; height: 308px; overflow-y: auto; overscroll-behavior: contain; }
  /* more waits below: the last lines fade */
  .win:not(.now), .alerts { padding-bottom: 28px; -webkit-mask-image: linear-gradient(to bottom, #000 calc(100% - 36px), transparent); mask-image: linear-gradient(to bottom, #000 calc(100% - 36px), transparent); }
  .win.now { overflow: hidden; height: 308px; }
  .alerts li { display: flex; flex-direction: column; gap: 4px; padding: 12px 0; }
  .alerts li + li { border-top: 1px solid rgba(255, 200, 87, .2); }
  .alerts li.quiet .sg-name { color: var(--ink-quiet); }
  .acts { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 8px; padding-top: 4px; }
  .out { min-height: 24px; padding: 0 4px; color: var(--role-catalog); text-decoration: underline; text-underline-offset: 3px; }
  .out:hover { color: var(--ink); }
  .r { display: grid; grid-template-columns: 22px minmax(0, 1fr) auto; align-items: center; gap: 0 12px; height: 44px; padding: 0 10px; border-radius: 10px; color: var(--ink-quiet); }
  .r i { display: inline-flex; justify-content: center; }
  .who { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .r.made { color: var(--ink); }
  .r.made i, .r.now i { color: var(--role-playing); }
  .r.now { background: var(--role-playing-tint); color: var(--ink); font-weight: 600; }
  .r.need i { color: var(--role-yours); }
  .dot { width: 6px; height: 6px; border-radius: 50%; background: currentColor; }
  @container (max-width: 820px) {
    .top, .two { grid-template-columns: minmax(0, 1fr); }
    .panel.warn { order: 0; }
    .alerts { height: auto; max-height: 220px; }
    .line { flex-wrap: wrap; }
    .find { width: 100%; }
  }
  @media (max-height: 900px) { .win:not(.now) { height: 264px; } .alerts { max-height: 264px; } h1 { font-size: 32px; } }
</style>

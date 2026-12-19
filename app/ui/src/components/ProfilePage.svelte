<script lang="ts">
  // The settings' profile page (0058): who listens, where the catalog
  // lives and how it syncs, what is mine, the Spotify device — read; the
  // language, "sync now" and another profile — changed. Setup's steps are
  // not repeated here.
  import { onMount } from "svelte";
  import { ask, onNotice, switchProfile, syncNow } from "../lib/frontier";
  import { back, go, route } from "../lib/route.svelte";
  import { lang, setLanguage, t, plural, type Language } from "../lib/i18n/index.svelte";
  import { notice as word } from "../lib/wording";
  import SettingsNav from "./SettingsNav.svelte";
  import type { ProfileView } from "../lib/bindings/ProfileView";
  import { reference, bringIn } from "../lib/reference.svelte";

  let p = $state<ProfileView | null>(null);
  let syncing = $state(false);
  let leaving = $state<string | null>(null);
  let failed = $state<string | null>(null);
  const NAMES: Record<string, string> = { en: "English", fr: "Français" };

  function read() {
    ask("Profile").then((r) => { if (typeof r === "object" && "Profile" in r) p = r.Profile; });
  }
  onMount(() => {
    read();
    // the sync's word comes as a notice: read again then
    const off = onNotice((n) => {
      if (typeof n === "object" && ("Synced" in n || "SyncFailed" in n || "CatalogUpdated" in n || "CatalogFailed" in n)) { syncing = false; read(); }
    });
    return () => { off.then((f) => f()); };
  });

  const ago = (at: number) => {
    const m = Math.floor((Date.now() / 1000 - at) / 60);
    return m < 1 ? t("just now") : m < 60 ? t("{n} min ago", { n: m }) : t("{n} h ago", { n: Math.floor(m / 60) });
  };
  function sync() {
    syncing = true;
    syncNow().catch((why) => { syncing = false; failed = String(why); });
  }
  function leave(name: string) {
    leaving = name;
    switchProfile(name).catch((why) => { leaving = null; failed = String(why); });
  }
  function language(code: Language) {
    setLanguage(code).catch((why) => (failed = String(why)));
  }
</script>

<SettingsNav />
<main class="page">
  <h1 class="sg-h1">{t("profile")}{#if p}{" "}<span class="lit">{p.name}</span>{/if}</h1>
  {#if failed}<p class="bad small">{failed}</p>{/if}
  {#if !p}
    <p class="meta">{t("reading the profile…")}</p>
  {:else}
    <section class="panel" aria-label={t("language")}>
      <div class="head"><h2 class="sg-title">{t("language")}</h2><span class="small meta">{t("of this app, for this profile")}</span></div>
      <div class="row">
        <div class="sg-seg" role="group" aria-label={t("language")}>
          {#each p.languages as code}
            <button class:on={lang.code === code} aria-pressed={lang.code === code} onclick={() => language(code as Language)}>{NAMES[code] ?? code}</button>
          {/each}
        </div>
        <span class="meta small">{t("the catalog's names, tags and words stay as they are written")}</span>
      </div>
    </section>

    <section class="panel" aria-label={t("sync")}>
      <div class="head"><h2 class="sg-title">{t("sync")}</h2><span class="small meta">{t("your learning and your cards, between your computers")}</span></div>
      <div class="it">
        <span class="led" class:ok={p.sync?.ok} class:ko={p.sync && !p.sync.ok} aria-hidden="true"></span>
        <div class="what">
          <span class="sg-name bright">{p.sync ? (p.sync.ok ? t("synced") : t("not synced")) : t("not synced yet in this session")}</span>
          {#if p.sync}<span class="meta small">{p.sync.word} · {ago(p.sync.at)}</span>{/if}
          {#if p.sync && !p.sync.ok && p.synced_at}<span class="meta small">{t("last synced {when}", { when: ago(p.synced_at) })}</span>{/if}
          <span class="meta small">{t("forkstify syncs at start, every ten minutes and when it closes")}</span>
        </div>
        <button class="sg-btn sg-btn-s" aria-busy={syncing} disabled={syncing} onclick={sync}>{syncing ? t("syncing…") : t("sync now")}</button>
      </div>
    </section>

    <section class="panel" aria-label={t("catalog")}>
      <div class="head"><h2 class="sg-title">{t("catalog")}</h2><span class="small meta">{p.store === "git" ? t("a git repository") : t("the service")}</span></div>
      <dl>
        {#if p.store === "git"}
          <dt>{t("your fork")}</dt><dd class="code">{p.origin ?? t("none — this catalog stays on this computer")}</dd>
          <dt>{t("the shared catalog")}</dt><dd class="code">{p.upstream ?? (p.origin ? t("the same — no fork") : "—")}</dd>
        {:else}
          <dt>{t("the service")}</dt><dd class="code">{p.service ?? "—"}</dd>
        {/if}
      </dl>
      <div class="it">
        <span class="led" class:ok={p.behind === 0} class:news={!!p.behind} aria-hidden="true"></span>
        <div class="what">
          <span class="sg-name bright">{p.behind === null ? t("the shared catalog's changes") : p.behind ? plural(p.behind, "the shared catalog has {n} change to bring in", "the shared catalog has {n} changes to bring in") : t("up to date with the shared catalog")}</span>
          <span class="meta small">{p.updated ? t("last brought in on {date}", { date: p.updated }) : t("never brought in from this computer")}</span>
          <span class="meta small">{t("new cards, their links, the official patches — your own changes stay yours")}</span>
          {#if p.aside.length}<span class="small warn">{plural(p.aside.length, "{n} card changed on both sides: yours kept, the shared one aside — {names}", "{n} cards changed on both sides: yours kept, the shared ones aside — {names}").replace("{names}", p.aside.join(", "))}</span>{/if}
        </div>
        <button class="sg-btn sg-btn-s" disabled={reference.updating || p.behind === 0} onclick={bringIn}>{reference.updating ? t("bringing them in…") : t("bring them in")}</button>
      </div>
      <dl>
        <dt>{t("on this computer")}</dt><dd class="code">{p.catalog_dir}</dd>
        <dt>{t("artists")}</dt>
        <dd>{plural(p.added, "{n} added", "{n} added")} · {plural(p.to_discover, "{n} to discover", "{n} to discover")} · {plural(p.excluded, "{n} excluded", "{n} excluded")}
          <button class="link small" onclick={() => go({ name: "catalog" })}>{t("my catalog")}</button></dd>
        <dt>{t("yours, never proposed")}</dt>
        <dd>{plural(p.my_links, "{n} link", "{n} links")} · {plural(p.my_tops, "top tracks changed for {n} artist", "top tracks changed for {n} artists")}
          <button class="link small" onclick={() => go({ name: "connections" })}>{t("the map")}</button></dd>
      </dl>
    </section>

    <section class="panel" aria-label={t("Spotify")}>
      <div class="head"><h2 class="sg-title">Spotify</h2><span class="small meta">{t("the sound")}</span></div>
      <dl>
        <dt>{t("this computer, on your phone")}</dt><dd class="code">{p.device}</dd>
      </dl>
      <p class="meta small">{t("signing in again or another account: the setup's sound step")} <button class="link small" onclick={() => go({ name: "setup" }, true)}>{t("setup")}</button></p>
    </section>

    <section class="panel" aria-label={t("profiles")}>
      <div class="head"><h2 class="sg-title">{t("profiles")}</h2><span class="small meta">{t("each its own catalog, learning and Spotify device")}</span></div>
      {#each p.profiles as name}
        <div class="it">
          <span class="led" class:ok={name === p.name} aria-hidden="true"></span>
          <div class="what">
            <span class="sg-name bright">{name}</span>
            {#if name === p.name}<span class="meta small">{t("the one listening")}</span>{/if}
          </div>
          {#if name !== p.name}
            <button class="sg-btn sg-btn-s" disabled={leaving !== null} onclick={() => leave(name)}>{leaving === name ? t("closing, then opening {name}…", { name }) : t("switch to {name}", { name })}</button>
          {:else}<span></span>{/if}
        </div>
      {/each}
      <p class="meta small">{t("a new profile: from a terminal, forkstify --profile <name>")}</p>
    </section>

    <section class="panel" aria-label={t("folders")}>
      <div class="head"><h2 class="sg-title">{t("folders")}</h2><span class="small meta">{t("where this profile keeps its things")}</span></div>
      <dl>
        <dt>{t("settings")}</dt><dd class="code">{p.config_dir}</dd>
        <dt>{t("data")}</dt><dd class="code">{p.data_dir}</dd>
        <dt>{t("state")}</dt><dd class="code">{p.state_dir}</dd>
      </dl>
    </section>
  {/if}
  {#if route.behind.length}<p><button class="sg-btn sg-btn-main" onclick={back}>{t("back to forkstify")}</button></p>{/if}
</main>

<style>
  .page { width: 100%; max-width: 780px; margin: 0 auto; padding: 0 48px 48px; display: flex; flex-direction: column; gap: 14px; }
  h1 { margin: 0 0 10px; }
  .lit { background: var(--grad-journey); -webkit-background-clip: text; background-clip: text; color: transparent; }
  p { margin: 0; }
  .meta { color: var(--ink-quiet); }
  .panel { display: flex; flex-direction: column; gap: 12px; padding: 28px; border-radius: var(--radius-l); background: var(--veil-1); border: 1px solid var(--line); }
  .head { display: flex; flex-wrap: wrap; align-items: baseline; gap: 6px 14px; }
  h2 { margin: 0; }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: 12px 18px; }
  /* a state: a lit dot, what it is, what to do */
  .it { display: grid; grid-template-columns: 14px minmax(0, 1fr) auto; gap: 4px 16px; align-items: center; padding: 14px 0; }
  .it + .it, dl + .it, .it + dl { border-top: 1px solid var(--line); padding-top: 16px; }
  .led { width: 10px; height: 10px; border-radius: 50%; background: var(--ink-faint); }
  .led.ok { background: var(--role-playing); box-shadow: 0 0 0 5px var(--role-playing-tint); }
  .led.ko { background: var(--role-danger); box-shadow: 0 0 0 5px var(--role-danger-tint); }
  .led.news { background: var(--role-catalog); box-shadow: 0 0 0 5px var(--role-catalog-tint); }
  .what { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
  .bright { color: var(--ink); }
  dl { margin: 0; display: grid; grid-template-columns: 200px minmax(0, 1fr); gap: 12px 20px; align-items: baseline; }
  dt { color: var(--ink-quiet); }
  dd { margin: 0; min-width: 0; overflow-wrap: anywhere; }
  .code { font-family: var(--font-mono); font-size: var(--size-meta); color: var(--ink); }
  .link { margin-left: 8px; font-size: var(--size-meta); color: var(--role-catalog); text-decoration: underline; text-underline-offset: 3px; }
  .link:hover { color: var(--ink); }
  .sg-btn:disabled { opacity: .45; cursor: default; }
  .bad { color: var(--role-danger); }
  .warn { color: var(--role-yours); }
  @media (max-width: 800px) { .page { padding: 0 24px 24px; } dl { grid-template-columns: minmax(0, 1fr); gap: 2px 0; } dd { margin-bottom: 8px; } }
</style>

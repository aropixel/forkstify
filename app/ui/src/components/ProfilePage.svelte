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
  <h1>{t("profile")}{#if p} <span class="mono name">{p.name}</span>{/if}</h1>
  {#if failed}<p class="bad small">{failed}</p>{/if}
  {#if !p}
    <p class="meta">{t("reading the profile…")}</p>
  {:else}
    <section aria-label={t("language")}>
      <h2>{t("language")} <span>· {t("of this app, for this profile")}</span></h2>
      <div class="row">
        <div class="seg" role="group" aria-label={t("language")}>
          {#each p.languages as code}
            <button class:on={lang.code === code} aria-pressed={lang.code === code} onclick={() => language(code as Language)}>{NAMES[code] ?? code}</button>
          {/each}
        </div>
        <span class="meta small">{t("the catalog's names, tags and words stay as they are written")}</span>
      </div>
    </section>

    <section aria-label={t("sync")}>
      <h2>{t("sync")} <span>· {t("your learning and your cards, between your computers")}</span></h2>
      <div class="it">
        <span class="dot" class:ok={p.sync?.ok} class:ko={p.sync && !p.sync.ok} aria-hidden="true"></span>
        <div class="what">
          <span class="bright">{p.sync ? (p.sync.ok ? t("synced") : t("not synced")) : t("not synced yet in this session")}</span>
          {#if p.sync}<span class="meta small">{p.sync.word} · {ago(p.sync.at)}</span>{/if}
          {#if p.sync && !p.sync.ok && p.synced_at}<span class="meta small">{t("last synced {when}", { when: ago(p.synced_at) })}</span>{/if}
          <span class="meta small">{t("forkstify syncs at start, every ten minutes and when it closes")}</span>
        </div>
        <button class="btn" disabled={syncing} onclick={sync}>{syncing ? t("syncing…") : t("sync now")}</button>
      </div>
    </section>

    <section aria-label={t("catalog")}>
      <h2>{t("catalog")} <span>· {p.store === "git" ? t("a git repository") : t("the service")}</span></h2>
      <dl>
        {#if p.store === "git"}
          <dt>{t("your fork")}</dt><dd class="mono small">{p.origin ?? t("none — this catalog stays on this computer")}</dd>
          <dt>{t("the shared catalog")}</dt><dd class="mono small">{p.upstream ?? (p.origin ? t("the same — no fork") : "—")}</dd>
        {:else}
          <dt>{t("the service")}</dt><dd class="mono small">{p.service ?? "—"}</dd>
        {/if}
      </dl>
      <div class="it">
        <span class="dot" class:ok={p.behind === 0} class:news={!!p.behind} aria-hidden="true"></span>
        <div class="what">
          <span class="bright">{p.behind === null ? t("the shared catalog's changes") : p.behind ? plural(p.behind, "the shared catalog has {n} change to bring in", "the shared catalog has {n} changes to bring in") : t("up to date with the shared catalog")}</span>
          <span class="meta small">{p.updated ? t("last brought in on {date}", { date: p.updated }) : t("never brought in from this computer")}</span>
          <span class="meta small">{t("new cards, their links, the official patches — your own changes stay yours")}</span>
          {#if p.aside.length}<span class="small warn">{plural(p.aside.length, "{n} card changed on both sides: yours kept, the shared one aside — {names}", "{n} cards changed on both sides: yours kept, the shared ones aside — {names}").replace("{names}", p.aside.join(", "))}</span>{/if}
        </div>
        <button class="btn" disabled={reference.updating || p.behind === 0} onclick={bringIn}>{reference.updating ? t("bringing them in…") : t("bring them in")}</button>
      </div>
      <dl>
        <dt>{t("on this computer")}</dt><dd class="mono small">{p.catalog_dir}</dd>
        <dt>{t("artists")}</dt>
        <dd>{plural(p.added, "{n} added", "{n} added")} · {plural(p.to_discover, "{n} to discover", "{n} to discover")} · {plural(p.excluded, "{n} excluded", "{n} excluded")}
          <button class="link small" onclick={() => go({ name: "catalog" })}>{t("my catalog")}</button></dd>
        <dt>{t("yours, never proposed")}</dt>
        <dd>{plural(p.my_links, "{n} link", "{n} links")} · {plural(p.my_tops, "top tracks changed for {n} artist", "top tracks changed for {n} artists")}
          <button class="link small" onclick={() => go({ name: "connections" })}>{t("the map")}</button></dd>
      </dl>
    </section>

    <section aria-label={t("Spotify")}>
      <h2>Spotify <span>· {t("the sound")}</span></h2>
      <dl>
        <dt>{t("this computer, on your phone")}</dt><dd class="mono small">{p.device}</dd>
      </dl>
      <p class="meta small">{t("signing in again or another account: the setup's sound step")} <button class="link small" onclick={() => go({ name: "setup" }, true)}>{t("setup")}</button></p>
    </section>

    <section aria-label={t("profiles")}>
      <h2>{t("profiles")} <span>· {t("each its own catalog, learning and Spotify device")}</span></h2>
      {#each p.profiles as name}
        <div class="it">
          <span class="dot" class:ok={name === p.name} aria-hidden="true"></span>
          <div class="what">
            <span class="mono bright">{name}</span>
            {#if name === p.name}<span class="meta small">{t("the one listening")}</span>{/if}
          </div>
          {#if name !== p.name}
            <button class="btn" disabled={leaving !== null} onclick={() => leave(name)}>{leaving === name ? t("closing, then opening {name}…", { name }) : t("switch to {name}", { name })}</button>
          {:else}<span></span>{/if}
        </div>
      {/each}
      <p class="meta small">{t("a new profile: from a terminal, forkstify --profile <name>")}</p>
    </section>

    <section aria-label={t("folders")}>
      <h2>{t("folders")} <span>· {t("where this profile keeps its things")}</span></h2>
      <dl>
        <dt>{t("settings")}</dt><dd class="mono small">{p.config_dir}</dd>
        <dt>{t("data")}</dt><dd class="mono small">{p.data_dir}</dd>
        <dt>{t("state")}</dt><dd class="mono small">{p.state_dir}</dd>
      </dl>
    </section>
  {/if}
  {#if route.behind.length}<p><button class="btn" onclick={back}>{t("back to forkstify")}</button></p>{/if}
</main>

<style>
  .page { max-width: 800px; margin: 0 auto; padding: 32px var(--space-9) var(--space-9); display: flex; flex-direction: column; gap: var(--space-8); }
  h1 { margin: 0; font-family: var(--font-mono); font-size: var(--text-2xl); line-height: var(--leading-tight); color: var(--text-bright); font-weight: normal; }
  h1 .name { color: var(--role-comfort); }
  h2 { margin: var(--space-8) 0 var(--space-3); font-size: var(--text-term); font-weight: 400; color: var(--text-meta); }
  p { margin: 0; }
  section { display: flex; flex-direction: column; gap: var(--space-3); }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-6) var(--space-9); }
  .seg { display: inline-flex; border: 1px solid var(--text-dim); border-radius: 6px; overflow: hidden; }
  .seg button { min-height: 32px; padding: 0 var(--space-6); border-left: 1px solid var(--text-dim); color: var(--text-meta); font-size: var(--text-term); }
  .seg button:first-child { border-left: 0; }
  .seg button:hover { background: var(--surface-raised); }
  .seg button.on { background: var(--surface-raised); color: var(--text-bright); font-weight: 700; box-shadow: inset 0 -3px 0 var(--role-comfort); }
  .it { display: grid; grid-template-columns: 14px minmax(0, 1fr) auto; gap: var(--space-2) var(--space-6); align-items: center;
    padding: var(--space-6) 0; border-bottom: 1px solid var(--text-rule); }
  .dot { width: 10px; height: 10px; border-radius: 50%; border: 2px solid var(--text-dim); box-sizing: border-box; }
  .dot.ok { background: var(--role-playing); border-color: var(--role-playing); }
  .dot.ko { background: var(--role-danger); border-color: var(--role-danger); }
  .what { display: flex; flex-direction: column; gap: var(--space-1); min-width: 0; }
  .bright { color: var(--text-bright); font-weight: 700; }
  dl { margin: 0; display: grid; grid-template-columns: max-content minmax(0, 1fr); gap: var(--space-3) var(--space-9); }
  dt { color: var(--text-meta); }
  dd { margin: 0; overflow-wrap: anywhere; }
  .link { margin-left: var(--space-3); color: var(--role-edit); text-decoration: underline; }
  .link:hover { opacity: .5; }
  .btn:disabled { opacity: .4; cursor: default; }
  .bad { color: var(--role-danger); }
  .dot.news { background: var(--role-vector); border-color: var(--role-vector); }
  .warn { color: var(--role-edit); }
</style>

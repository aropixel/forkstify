<script lang="ts">
  // The artists of the library the hub's files did not identify (0097):
  // each with why, its Spotify page and MusicBrainz's search on its name;
  // its MusicBrainz page pasted makes its card, from the files; set aside,
  // it wants no card and is no longer counted missing.
  import { onMount } from "svelte";
  import { send, openArtist, setupToIdentify, onCardReady, onNotice } from "../lib/frontier";
  import IdsEditor from "./IdsEditor.svelte";
  import { t, plural } from "../lib/i18n/index.svelte";
  import type { ToIdentify } from "../lib/bindings/ToIdentify";
  import type { Unidentified } from "../lib/bindings/Unidentified";

  /** Told when the list changed: a card made, an artist set aside. */
  let { onchange }: { onchange?: () => void } = $props();

  let list = $state<ToIdentify[]>([]);
  let open = $state(false);
  let naming = $state<ToIdentify | null>(null);

  const refresh = () => setupToIdentify().then((l) => (list = l)).catch(() => (list = []));
  const changed = () => { refresh(); onchange?.(); };

  onMount(() => {
    refresh();
    const ready = onCardReady(changed);
    const told = onNotice((n) => {
      if (typeof n === "object" && ("CardGenerated" in n || "GenerationFailed" in n)) changed();
    });
    return () => { ready.then((f) => f()); told.then((f) => f()); };
  });

  const WHY: Record<Unidentified, string> = {
    NotFound: "no artist of that name on MusicBrainz",
    SomebodyElse: "MusicBrainz's artist of that name is another Spotify artist",
    Unproven: "an artist of that name, but none of their titles on this Spotify page",
    NotInFilesYet: "its MusicBrainz id is not in the hub's files yet — tried again at their next build",
    Other: "not identified",
  };

  const waiting = $derived(list.filter((a) => !a.ignored).length);
  const aside = $derived(list.length - waiting);

  async function identify(ids: { musicbrainz: string | null; spotify: string | null }) {
    const who = naming;
    if (!who || !ids.musicbrainz) return;
    naming = null;
    await send({ Identify: { name: who.name, musicbrainz: ids.musicbrainz, spotify: ids.spotify } });
    refresh();
  }

  async function setAside(a: ToIdentify, value: boolean) {
    await send({ SetAside: { name: a.name, aside: value } });
    changed();
  }
</script>

{#if list.length}
  <div class="box">
    <button class="sg-name head" aria-expanded={open} onclick={() => (open = !open)}>
      {plural(waiting, "{n} artist to identify by hand", "{n} artists to identify by hand")}{#if aside} · {plural(aside, "{n} set aside", "{n} set aside")}{/if}
    </button>
    {#if open}
      <p class="small meta">{t("The hub's files did not recognize them. Find the artist on MusicBrainz and paste the link to their page: the card is made from it. If MusicBrainz does not know them, anyone can add them there — forkstify finds them at the hub's next build.")}</p>
      <ul>
        {#each list as a (a.name)}
          <li class:aside={a.ignored}>
            <div class="who">
              <span class="name">{a.name}</span>
              <span class="small meta">{a.ignored ? t("set aside: no card") : t(WHY[a.why])}{#if a.mbid && !a.ignored} · <button class="link" onclick={() => openArtist("musicbrainz", a.mbid!)}>{a.mbid}</button>{/if}</span>
            </div>
            <div class="acts">
              {#if a.spotify}<button class="sg-btn sg-btn-s sg-btn-quiet" onclick={() => openArtist("spotify", a.spotify!)}>Spotify</button>{/if}
              <button class="sg-btn sg-btn-s sg-btn-quiet" title={t("search them on MusicBrainz")} onclick={() => openArtist("musicbrainz-search", a.name)}>MusicBrainz</button>
              {#if a.ignored}
                <button class="sg-btn sg-btn-s" onclick={() => setAside(a, false)}>{t("take back")}</button>
              {:else}
                <button class="sg-btn sg-btn-s sg-btn-main" onclick={() => (naming = a)}>{t("identify")}</button>
                <button class="sg-btn sg-btn-s sg-btn-quiet" title={t("no card for this one: no longer counted missing")} onclick={() => setAside(a, true)}>{t("set aside|artist")}</button>
              {/if}
            </div>
          </li>
        {/each}
      </ul>
    {/if}
  </div>
{/if}

{#if naming}
  <IdsEditor name={naming.name} mbid={naming.mbid} spotify={naming.spotify} oncancel={() => (naming = null)} onsubmit={identify}
    consequence={t("its card is made from the MusicBrainz artist pasted — the Spotify id kept unless you paste another")} />
{/if}

<style>
  .box { display: flex; flex-direction: column; gap: 8px; }
  .head { align-self: flex-start; text-align: left; color: var(--role-yours); }
  .head:hover { color: var(--role-catalog); }
  .meta { color: var(--ink-quiet); margin: 0; }
  ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; }
  li { display: grid; grid-template-columns: minmax(0, 1fr) auto; gap: 12px; align-items: center; padding: 8px 0; }
  li + li { border-top: 1px solid var(--line); }
  li.aside .name { color: var(--ink-quiet); }
  .who { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
  .acts { display: flex; gap: 6px; flex-wrap: wrap; justify-content: flex-end; }
  .link { color: var(--role-catalog); text-decoration: underline; text-underline-offset: 3px; font-family: var(--font-mono); }
</style>

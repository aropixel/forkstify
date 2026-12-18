<script lang="ts">
  // An artist's card, as the mockup "C": reading and the gestures on the
  // artist (3.3a); its links — the shared catalog's, and mine over them
  // (0055) — then guessed for you (Joel, 2026-12-02): written, edited, and
  // the last change undone (3.3b). The links shown as a small map by
  // default, the list a click away (mockup "links as a small map",
  // Joel, 2026-12-17); the view chosen is kept on this machine.
  import { ask, onCardReady, onDiscography, openArtist, queueTrack, searchWeb, send } from "../lib/frontier";
  import { go, names } from "../lib/route.svelte";
  import { label } from "../lib/wording";
  import type { ArtistCard } from "../lib/bindings/ArtistCard";
  import type { LinkRow } from "../lib/bindings/LinkRow";
  import type { Command } from "../lib/bindings/Command";
  import type { Guess } from "../lib/bindings/Guess";
  import type { Proposed } from "../lib/bindings/Proposed";
  import LinkEditor, { type Written } from "./LinkEditor.svelte";
  import Gauge from "./Gauge.svelte";
  import Icon from "./Icon.svelte";
  import Cover from "./Cover.svelte";
  import ArtistPreview from "./ArtistPreview.svelte";
  import IdsEditor from "./IdsEditor.svelte";
  import ReleaseTile from "./ReleaseTile.svelte";
  import UnmatchedReleases from "./UnmatchedReleases.svelte";
  import LinkMap from "./LinkMap.svelte";
  import { t, plural } from "../lib/i18n/index.svelte";

  let { slug, hint = null }: { slug: string; hint?: string | null } = $props();
  let card = $state<ArtistCard | null>(null);
  let missing = $state(false);
  /** Which editor is open: a new link, a guess kept, a link edited. */
  type Open = { what: "add" } | { what: "guess"; guess: Guess } | { what: "proposed"; p: Proposed } | { what: "link"; link: LinkRow };
  let open = $state<Open | null>(null);
  /** "Who is it?": the ids pasted by hand. */
  let identity = $state(false);
  async function setIds(ids: { musicbrainz: string | null; spotify: string | null }) {
    identity = false;
    await send({ SetIds: { slug, musicbrainz: ids.musicbrainz, spotify: ids.spotify } });
    load();
  }
  const VIEW = "forkstify.card.links";
  let view = $state<"map" | "list">(localStorage.getItem(VIEW) === "list" ? "list" : "map");
  function show(v: "map" | "list") { view = v; localStorage.setItem(VIEW, v); }
  /** The last change, and the command that takes it back. */
  let undo = $state<{ what: string; command: Command } | null>(null);

  function load() {
    ask({ Artist: { slug } }).then((r) => {
      if (typeof r === "object" && "Artist" in r) { card = r.Artist; names[slug] = r.Artist.name; missing = false; } else missing = true;
    });
  }
  $effect(() => {
    slug; // another card: nothing open, nothing to undo here
    open = null;
    undo = null;
    load();
    const off = onDiscography((s) => s === slug && load());
    // the card made again (another MusicBrainz artist): read it again
    const offReady = onCardReady((c) => c.slug === slug && load());
    return () => { off.then((u) => u()); offReady.then((u) => u()); };
  });

  async function gesture(g: "Like" | "Unlike" | "Skip" | "Exclude" | "Include" | "Add") {
    await send({ Artist: { aim: { Card: { slug, name: card!.name } }, gesture: g } });
    load();
  }
  // on the album of the recording shown, when known (0062)
  async function likeTop(title: string, album: string | null) {
    await send({ Track: { aim: { Named: { slug, artist: card!.name, title, ...(album ? { album } : {}) } }, gesture: "Like" } });
    load();
  }
  async function startHere() {
    await send({ Start: { seed: { Artist: slug } } });
    go({ name: "listening" });
  }
  async function startTop(title: string, uri: string | null) {
    await send({ Start: { seed: { Track: { slug, title, uri } } } });
    go({ name: "listening" });
  }
  /** Send a change; when it went through, it can be taken back once. */
  async function change(command: Command, what: string, inverse: Command | null) {
    const applied = await send(command);
    if (applied !== "Refused") undo = inverse ? { what, command: inverse } : null;
    open = null;
    load();
  }
  async function takeBack() {
    const u = undo!;
    undo = null;
    await send(u.command);
    load();
  }
  // what a row says of how they are linked: a type, or nothing for a
  // link of mine without one (and `audience`, a service's word)
  const howOf = (l: LinkRow) => (l.kind === "mine" || l.kind === "audience" ? null : l.kind);
  // a link of mine back to what it was; one of the cards' comes back by
  // forgetting mine
  const restore = (l: LinkRow): Command =>
    l.mine ? { Link: { from: slug, to: l.to, strength: l.proximity, how: howOf(l), why: l.why } } : { LinkReset: { from: slug, to: l.to } };

  function written(w: Written) {
    const was = card!.links.find((l) => l.to === w.to);
    change({ Link: { from: slug, to: w.to, strength: w.strength, how: w.how, why: w.why } }, t("link to {name}", { name: w.name }),
      was ? restore(was) : { LinkReset: { from: slug, to: w.to } });
  }
  const removeLink = (l: LinkRow) => change({ Unlink: { from: slug, to: l.to } }, t("link to {name} removed", { name: l.name }), restore(l));
  const resetLink = (l: LinkRow) =>
    change({ LinkReset: { from: slug, to: l.to } }, t("link to {name} back to the shared catalog's", { name: l.name }), restore(l));
  // a release added on MusicBrainz since (Joel, 2026-12-18)
  async function rediscover() {
    await send({ Rediscover: { slug } });
    load();
  }
  async function resetTops() {
    await send({ TopsReset: { slug } });
    load();
  }
  const dismiss = (to: string) => change({ Decline: { from: slug, to } }, "", null);
  // on demand only: each call costs the listener's tokens (Joel, 2026-12-02)
  async function askClaude() {
    await send({ Suggest: { slug } });
    load();
  }
  const why = (g: Guess) =>
    t("close in the vectors ({n}%)", { n: Math.round(g.closeness * 100) }) + (g.shared.length ? ` · ${t("shares {tags}", { tags: g.shared.join(", ") })}` : "");
  const kindOf = (l: LinkRow) => (l.mine ? "mine" : l.kind === "audience" ? "aud" : "cat");
  function counts(c: ArtistCard) {
    const mine = c.links.filter((l) => l.mine).length;
    const sug = c.guessed.length + c.proposed.length;
    return [plural(c.links.length - mine, "{n} link", "{n} links"), plural(mine, "{n} yours", "{n} yours"), plural(sug, "{n} suggested", "{n} suggested")].join(" · ");
  }
</script>

{#if missing}
  <!-- no card: the artist as it would be, before it is kept -->
  <ArtistPreview {slug} {hint} onkept={load} />
{:else if card}
  <main>
    <section class="card">
      <div class="who">
        <span class="meta">{card.excluded ? `${t("excluded")} · ` : card.added ? "" : `${t("to discover")} · `}{t("artist card")}{card.origin ? ` · ${card.origin}` : ""}{card.begin ? ` · ${t("since {year}", { year: card.begin.slice(0, 4) })}` : ""}</span>
        <h1 class="mono">{card.name}</h1>
        {#if card.tags.length}<div class="tags mono">{#each card.tags as tag}<span class="tag">{tag}</span>{/each}</div>{/if}
        {#if card.description}<p>{card.description}</p>{/if}
        <span class="small meta ids">
          {#if card.mbid}<button class="idl" title={t("its MusicBrainz page")} onclick={() => openArtist("musicbrainz", card!.mbid!)}>MusicBrainz ↗</button>{:else}{t("no MusicBrainz id")}{/if}
          ·
          {#if card.spotify}<button class="idl" title={t("its Spotify page")} onclick={() => openArtist("spotify", card!.spotify!)}>Spotify ↗</button>
          {:else if card.seeking_spotify}{t("looking for its Spotify id…")}
          {:else}<span class="warn">{t("no Spotify id: its albums cannot be matched")}</span>{/if}
          · <button class="idl" title={t("paste its MusicBrainz or Spotify link")} onclick={() => (identity = true)}>{t("who is it?")}</button>
        </span>
        <div class="acts">
          <button class="btn" onclick={startHere}><span class="accent">→</span> {t("start a journey from here")}</button>
          {#if !card.added && !card.excluded}
            <button class="btn" title={t("to discover: neither added nor excluded yet — add it to your forkstify")} onclick={() => gesture("Add")}><Icon name="plus" size={16} /> {t("add to my forkstify")}</button>
          {/if}
          <div class="group">
            <button class="ico heart" class:liked={card.liked} aria-pressed={card.liked}
              title={card.liked ? t("liked — click to remove") : t("more often")} aria-label={card.liked ? t("remove from the liked") : t("more often")}
              onclick={() => gesture(card!.liked ? "Unlike" : "Like")}><Icon name="heart" /></button>
            <button class="ico" title={t("less often")} aria-label={t("less often: play this artist less")} onclick={() => gesture("Skip")}><Icon name="less" /></button>
            <button class="ico web" title={t("search them on the web")} aria-label={t("search {name} on the web", { name: card.name })} onclick={() => searchWeb(card!.name)}>{t("web")}</button>
            <button class="ico danger" class:on={card.excluded} aria-pressed={card.excluded}
              title={card.excluded ? t("excluded — click to include again") : t("exclude: out of your forkstify — branches, map, catalog, search")}
              aria-label={card.excluded ? t("include this artist again") : t("exclude this artist from your forkstify")}
              onclick={() => gesture(card!.excluded ? "Include" : "Exclude")}><Icon name="never" /></button>
          </div>
        </div>
      </div>
      <div class="tops">
        <div class="head"><h2>{t("top tracks")}</h2><span class="small meta">{t("what plays first")}{card.tops_changed ? ` · ${t("as you changed them, never proposed")}` : ""}</span>
          {#if card.tops_changed}<div><button class="link small" title={t("forget your changes to the top tracks")} onclick={resetTops}>{t("back to the shared catalog's|tops")}</button></div>{/if}</div>
        {#each card.tops as top}
          <div class="top-row">
            <Cover url={top.cover} size={36} alt="" />
            <span class="mono what"><span class="t">{top.title}</span>
              {#if top.album}<button class="small meta album" onclick={() => go({ name: "album", slug, title: top.album!, track: top.uri ? { title: top.title, uri: top.uri } : undefined })}>{top.album}</button>{/if}</span>
            <button class="like" class:liked={top.liked} aria-pressed={top.liked}
              aria-label={top.liked ? t("liked: remove the like on {title}", { title: top.title }) : t("like {title}: more often", { title: top.title })}
              title={top.liked ? t("liked — click to remove") : t("more often")}
              onclick={() => likeTop(top.title, top.album)}><Icon name="heart" size={18} /></button>
            <button class="like q" title={t("play it next")} aria-label={t("play {title} next", { title: top.title })}
              onclick={() => queueTrack({ slug, artist: card!.name, title: top.title, uri: top.uri }, true)}><Icon name="next_up" size={18} /></button>
            <button class="like q" title={t("add it to the queue")} aria-label={t("add {title} to the queue", { title: top.title })}
              onclick={() => queueTrack({ slug, artist: card!.name, title: top.title, uri: top.uri }, false)}><Icon name="queue" size={18} /></button>
            <button class="go" title={t("start a journey from this track")} onclick={() => startTop(top.title, top.uri)}>→</button>
          </div>
        {/each}
      </div>
    </section>

    <section class="rest">
      <div class="links">
        <div class="lhead">
          <div class="titles">
            <h2 class="big">{t("where a branch can go from here")}</h2>
            <span class="small meta">{counts(card)}{view === "map" ? ` · ${t("closer to the centre means a stronger link")}` : ""}</span>
          </div>
          <div class="tools">
            <div class="views" role="group" aria-label={t("view")}>
              <button class="btn vw" class:on={view === "map"} aria-pressed={view === "map"} onclick={() => show("map")}>{t("map")}</button>
              <button class="btn vw" class:on={view === "list"} aria-pressed={view === "list"} onclick={() => show("list")}>{t("list")}</button>
            </div>
            <button class="btn" aria-haspopup="dialog" onclick={() => (open = { what: "add" })}><span class="accent">+</span> {t("add an artist")}</button>
            {#if card.asking}<span class="small meta asking">{t("Claude is looking for links — playback goes on")}</span>
            {:else if card.agent}<button class="btn guess-b" title={t("Claude Code reads your liked artists and proposes links — it uses your Claude account")} onclick={askClaude}>{card.proposed.length ? t("ask Claude again") : t("ask Claude")}</button>{/if}
          </div>
        </div>
        {#if undo}
          <div class="undo small"><span>{t("{what} — saved", { what: undo.what })}</span>
            <button class="link" onclick={takeBack}>{t("undo")}</button></div>
        {/if}

        {#if view === "map"}
          <LinkMap {card} onedit={(link) => (open = { what: "link", link })} onremove={removeLink} onreset={resetLink}
            onkeepguess={(guess) => (open = { what: "guess", guess })} onkeepproposed={(p) => (open = { what: "proposed", p })} ondismiss={dismiss} />
        {:else}
        <div class="head"><h2>{t("links")}</h2><span class="small meta">{t("the shared catalog's, and")} <span class="mark">{t("yours")}</span> {t("— what you draw or change stays yours, never proposed")}</span></div>
        {#each card.links as link}
          <article class:mine-row={link.mine}>
            <div class="mono line">
              <span class="kind {kindOf(link)}">{link.mine && link.kind === "mine" ? t("your link") : label(link.kind)}</span>
              <span class="accent">→</span>
              {#if link.carded}<button class="to" onclick={() => go({ name: "artist", slug: link.to })}>{link.name}</button>
              {:else}<button class="to dim-name" title={t("no card yet: look at it before keeping it")} onclick={() => go({ name: "artist", slug: link.to })}>{link.name}</button>{/if}
              {#if link.mine}<span class="mark small" title={t("drawn or changed by you — never proposed")}>{t("yours")}</span>{/if}
              <span class="grow"></span>
              <Gauge value={link.proximity} kind={kindOf(link)} />
              <button class="link small" onclick={() => (open = { what: "link", link })}>{link.kind === "audience" ? t("confirm") : t("edit")}</button>
              {#if link.replaced}<button class="link small" title={t("forget your change: the shared catalog's link again")} onclick={() => resetLink(link)}>{t("shared catalog's")}</button>{/if}
              <button class="x" aria-label={t("remove the link to {name}", { name: link.name })} title={t("remove, for you")} onclick={() => removeLink(link)}>×</button>
            </div>
            {#if link.why.length}<div class="whys">{#each link.why as w}<span class="why small">{w}</span>{/each}</div>
            {:else if link.note}<span class="mono small note">{link.note}</span>{/if}
          </article>
        {:else}
          <span class="small meta">{t("no link yet")}</span>
        {/each}

        <div class="head"><h2>{t("guessed for you")}</h2><span class="small meta">{card.agent ? t("near in the vectors, or proposed by Claude, linked by nothing yet: keep or dismiss") : t("near in the vectors, linked by nothing yet: keep or dismiss")}</span>
        </div>
        {#each card.proposed as p}
          <article class="proposed">
            <div class="mono line">
              <span class="kind ai">claude</span><span class="accent">→</span>
              <button class="to" onclick={() => go({ name: "artist", slug: p.slug })}>{p.name}</button>
              <span class="grow"></span>
              <Gauge value={p.proximity} kind="vec" />
              <button class="link small" onclick={() => (open = { what: "proposed", p })}>{t("keep")}</button>
              <button class="link small" title={t("it will not be proposed again")} onclick={() => dismiss(p.slug)}>{t("dismiss")}</button>
            </div>
            <span class="mono small note">{label(p.kind)} — {p.reason}</span>
          </article>
        {/each}
        {#each card.guessed as guess}
          <article class="guess">
            <div class="mono line">
              <span class="kind vec">{t("guessed")}</span><span class="accent">→</span>
              <button class="to" onclick={() => go({ name: "artist", slug: guess.slug })}>{guess.name}</button>
              <span class="grow"></span>
              <button class="link small" onclick={() => (open = { what: "guess", guess })}>{t("keep")}</button>
              <button class="link small" title={t("it will not be guessed again")} onclick={() => dismiss(guess.slug)}>{t("dismiss")}</button>
            </div>
            <span class="mono small note">{why(guess)}</span>
          </article>
        {:else}
          {#if !card.proposed.length}<span class="small meta">{t("nothing near that is not linked already")}</span>{/if}
        {/each}
        {/if}
        {#if open}
          {@const o = open}
          {#if o.what === "add"}
            <LinkEditor from={slug} fromName={card.name} kinds={card.kinds} onsubmit={written} oncancel={() => (open = null)} />
          {:else if o.what === "link"}
            <LinkEditor from={slug} fromName={card.name} kinds={card.kinds} target={{ slug: o.link.to, name: o.link.name }}
              title={o.link.kind === "audience" ? t("confirm {from} → {to}", { from: card.name, to: o.link.name }) : null}
              initial={{ strength: o.link.proximity, how: howOf(o.link), why: o.link.why }}
              onsubmit={written} oncancel={() => (open = null)} />
          {:else if o.what === "proposed"}
            <LinkEditor from={slug} fromName={card.name} kinds={card.kinds} target={{ slug: o.p.slug, name: o.p.name }}
              initial={{ strength: o.p.proximity, how: o.p.kind, why: o.p.reason ? [o.p.reason] : [] }}
              onsubmit={written} oncancel={() => (open = null)} />
          {:else if o.what === "guess"}
            <LinkEditor from={slug} fromName={card.name} kinds={card.kinds} target={{ slug: o.guess.slug, name: o.guess.name }}
              onsubmit={written} oncancel={() => (open = null)} />
          {/if}
        {/if}
      </div>
      <div class="disco">
        <div class="head"><h2>{t("discography")}</h2>
          <span class="small meta">{card.loading ? t("being fetched from MusicBrainz and Spotify…") : plural(card.releases.length, "{n} release, newest first · what the engine draws from", "{n} releases, newest first · what the engine draws from")}</span>
          {#if card.mbid && !card.loading}<div><button class="link small" title={t("a release added on MusicBrainz since shows; the Spotify albums you pasted stay")} onclick={rediscover}>{t("ask MusicBrainz again")}</button></div>{/if}</div>
        <div class="tiles">
          {#each card.releases as release}<ReleaseTile {slug} {release} />{/each}
        </div>
        <!-- MusicBrainz or Spotify did not answer: reading the card again
             asks them again (a card with no discography harvests it) -->
        {#if !card.loading && !card.releases.length}
          <button class="btn again" onclick={load}>{t("fetch it again")}</button>
        {/if}
        <UnmatchedReleases {slug} unmatched={card.unmatched} onchange={load} />
      </div>
    </section>
    {#if identity}
      <IdsEditor name={card.name} mbid={card.mbid} spotify={card.spotify} oncancel={() => (identity = false)} onsubmit={setIds}
        consequence={t("a Spotify link sets its id and matches its albums again; another MusicBrainz artist makes the whole card again (git keeps the old one)")} />
    {/if}
  </main>
{:else}
  <p class="pad meta">…</p>
{/if}

<style>
  .again { align-self: flex-start; min-height: 32px; font-size: var(--text-term); }
  .pad { padding: var(--space-9); }
  .card { display: flex; flex-wrap: wrap; gap: var(--space-9) 48px; padding: var(--space-9); }
  .who { flex: 1 1 420px; min-width: 0; display: flex; flex-direction: column; gap: var(--space-5); }
  h1 { margin: 0; font-size: var(--text-2xl); line-height: var(--leading-tight); color: var(--text-bright); }
  .tags { display: flex; flex-wrap: wrap; gap: var(--space-3); }
  .tag { padding: 0 var(--space-3); border: 1px solid var(--text-dim); border-radius: 4px; font-size: var(--text-term); color: var(--text-meta); }
  p { margin: 0; max-width: 70ch; }
  .acts { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-6) var(--space-9); }
  .accent { color: var(--role-branch); font-weight: 700; }
  .group { display: flex; gap: var(--space-3); }
  .ico { width: 44px; height: 44px; border-radius: 6px; display: inline-flex; align-items: center; justify-content: center; color: var(--text-bright); }
  .ico:hover { background: var(--surface-raised); }
  .heart { color: var(--role-playing); }
  .heart.liked :global(svg path) { fill: currentColor; }
  .danger { color: var(--role-danger); }
  .web { width: auto; padding: 0 var(--space-5); color: var(--text-meta); font-size: var(--text-term); }
  .danger.on { background: var(--role-danger); color: var(--text-on-accent); }
  .tops { flex: 1 1 360px; min-width: 0; display: flex; flex-direction: column; }
  .head { display: flex; flex-direction: column; margin: var(--space-6) 0 var(--space-5); }
  h2 { margin: 0; font-size: var(--text-cell); color: var(--text-bright); }
  .top-row { display: flex; align-items: center; gap: var(--space-6); padding: var(--space-2) 0; border-bottom: 1px solid var(--rule-color); }
  .what { flex-grow: 1; min-width: 0; display: flex; flex-direction: column; }
  .t { color: var(--text-bright); font-weight: 700; }
  .like { width: 32px; height: 32px; border-radius: 6px; display: inline-flex; align-items: center; justify-content: center;
    color: var(--role-playing); flex: none; }
  .like:hover { background: var(--surface-raised); }
  .like:not(.liked) { opacity: .45; }
  .like:not(.liked):hover { opacity: 1; }
  .like.liked :global(svg path) { fill: currentColor; }
  .like.q { color: var(--text-meta); opacity: 1; }
  .like.q:hover { color: var(--text-bright); }
  .album { text-align: left; }
  .album:hover { opacity: .5; }
  .go { width: 32px; height: 32px; border-radius: 6px; color: var(--role-branch); font-weight: 700; }
  .go:hover { background: var(--surface-raised); }
  .rest { display: flex; flex-wrap: wrap; gap: var(--space-9) 48px; padding: var(--space-9); border-top: var(--border-panel); background: var(--surface-panel); }
  .links { flex: 1 1 480px; min-width: 0; display: flex; flex-direction: column; gap: var(--space-3); }
  .lhead { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: var(--space-5) var(--space-6); margin-bottom: var(--space-5); }
  .titles { display: flex; flex-direction: column; }
  h2.big { font-size: var(--text-lg); }
  .tools { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-5); }
  .views { display: flex; gap: var(--space-2); }
  .vw { min-height: 32px; padding: 0 var(--space-5); font-size: var(--text-term); }
  .vw.on { border-color: var(--text-bright); background: var(--surface-raised); color: var(--text-bright); font-weight: 700; }
  .guess-b { border-color: var(--role-vector); }
  article { display: flex; flex-direction: column; padding: var(--space-3) 0 var(--space-3) var(--space-6); border-left: 2px solid var(--role-catalog); }
  .line { display: flex; align-items: center; gap: var(--gap-cell); }
  .grow { flex-grow: 1; }
  .kind { color: var(--role-catalog); }
  .kind.aud { color: var(--text-meta); }
  .kind.mine { color: var(--role-edit); }
  .kind.vec { color: var(--role-vector); }
  article.guess, article.proposed { border-left-color: var(--role-vector); }
  .kind.ai { color: var(--role-vector); font-style: italic; }
  .asking { font-style: italic; }
  article.mine-row { border-left-color: var(--role-edit); }
  .whys { display: flex; flex-wrap: wrap; gap: var(--space-2); padding-left: var(--space-2); }
  .why { padding: 0 var(--space-4); border-radius: 999px; background: color-mix(in oklab, var(--role-edit) 16%, transparent); color: var(--text-primary); }
  .mark { padding: 0 var(--space-2); border: 1px solid var(--role-edit); border-radius: 4px; color: var(--role-edit); }
  .link { color: var(--role-edit); text-decoration: underline; }
  .link:hover { opacity: .5; }
  .x { width: 28px; height: 28px; border-radius: 6px; color: var(--text-meta); font-size: var(--text-lg); line-height: 1; }
  .x:hover { background: var(--surface-raised); color: var(--text-bright); }
  .undo { display: flex; gap: var(--space-6); align-items: baseline; padding: var(--space-3) var(--space-6);
    border-radius: 6px; background: var(--surface-raised); }
  .to { color: var(--text-bright); font-weight: 700; }
  .to:hover { opacity: .5; }
  .dim-name { color: var(--text-meta); font-weight: 400; }
  .ids { display: flex; flex-wrap: wrap; gap: 0 var(--space-3); }
  .idl { color: var(--text-meta); text-decoration: underline; }
  .idl:hover { color: var(--text-bright); }
  .warn { color: var(--role-edit); }
  .dim-name:hover { opacity: .5; }
  .note { color: var(--text-primary); }
  .disco { flex: 1 1 520px; min-width: 0; }
  .tiles { display: flex; flex-wrap: wrap; gap: var(--space-9) var(--space-8); }
</style>

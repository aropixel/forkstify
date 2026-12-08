<script lang="ts">
  // An artist's card, as the mockup "C": reading and the gestures on the
  // artist (3.3a); its links in three groups — the card's, my
  // connections, then guessed for you (Joel, 2026-12-02) — written,
  // edited, and the last change undone (3.3b).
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

  let { slug, hint = null }: { slug: string; hint?: string | null } = $props();
  let card = $state<ArtistCard | null>(null);
  let missing = $state(false);
  /** Which editor is open: a new link, a guess kept, a link or connection edited. */
  type Open = { what: "add" } | { what: "guess"; guess: Guess } | { what: "proposed"; p: Proposed } | { what: "link" | "mine"; link: LinkRow };
  let open = $state<Open | null>(null);
  /** "Who is it?": the ids pasted by hand. */
  let identity = $state(false);
  async function setIds(ids: { musicbrainz: string | null; spotify: string | null }) {
    identity = false;
    await send({ SetIds: { slug, musicbrainz: ids.musicbrainz, spotify: ids.spotify } });
    load();
  }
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
  async function likeTop(title: string) {
    await send({ Track: { aim: { Named: { slug, artist: card!.name, title } }, gesture: "Like" } });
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
  // a link back to what it was; an `audience` line is a service's word,
  // which the app does not write — that change cannot be taken back here
  const restore = (l: LinkRow): Command | null =>
    l.kind === "audience" ? null : { Link: { from: slug, to: l.to, kind: l.kind, proximity: l.proximity, note: l.note ?? "" } };

  function written(w: Written) {
    if (w.as === "mine") {
      const was = card!.connections.find((c) => c.to === w.to);
      change({ Connect: { from: slug, to: w.to, proximity: w.proximity } }, `connection to ${w.name}`,
        was ? { Connect: { from: slug, to: w.to, proximity: was.proximity } } : { Disconnect: { from: slug, to: w.to } });
    } else {
      const was = card!.links.find((l) => l.to === w.to);
      change({ Link: { from: slug, to: w.to, kind: w.kind, proximity: w.proximity, note: w.note } }, `link to ${w.name}`,
        was ? restore(was) : { Unlink: { from: slug, to: w.to } });
    }
  }
  const removeLink = (l: LinkRow) => change({ Unlink: { from: slug, to: l.to } }, `link to ${l.name} removed`, restore(l));
  const removeMine = (l: LinkRow) =>
    change({ Disconnect: { from: slug, to: l.to } }, `connection to ${l.name} removed`, { Connect: { from: slug, to: l.to, proximity: l.proximity } });
  const dismiss = (to: string) => change({ Decline: { from: slug, to } }, "", null);
  // on demand only: each call costs the listener's tokens (Joel, 2026-12-02)
  async function askClaude() {
    await send({ Suggest: { slug } });
    load();
  }
  const why = (g: Guess) =>
    `close in the vectors (${Math.round(g.closeness * 100)}%)${g.shared.length ? ` · shares ${g.shared.join(", ")}` : ""}`;
  const kindOf = (l: LinkRow) => (l.kind === "audience" ? "aud" : l.kind === "mine" ? "mine" : "cat");
</script>

{#if missing}
  <!-- no card: the artist as it would be, before it is kept -->
  <ArtistPreview {slug} {hint} onkept={load} />
{:else if card}
  <main>
    <section class="card">
      <div class="who">
        <span class="meta">{card.excluded ? "excluded · " : card.added ? "" : "to discover · "}artist card{card.origin ? ` · ${card.origin}` : ""}{card.begin ? ` · since ${card.begin.slice(0, 4)}` : ""}</span>
        <h1 class="mono">{card.name}</h1>
        {#if card.tags.length}<div class="tags mono">{#each card.tags as tag}<span class="tag">{tag}</span>{/each}</div>{/if}
        {#if card.description}<p>{card.description}</p>{/if}
        <span class="small meta ids">
          {#if card.mbid}<button class="idl" title="its MusicBrainz page" onclick={() => openArtist("musicbrainz", card!.mbid!)}>MusicBrainz ↗</button>{:else}no MusicBrainz id{/if}
          ·
          {#if card.spotify}<button class="idl" title="its Spotify page" onclick={() => openArtist("spotify", card!.spotify!)}>Spotify ↗</button>
          {:else if card.seeking_spotify}looking for its Spotify id…
          {:else}<span class="warn">no Spotify id: its albums cannot be matched</span>{/if}
          · <button class="idl" title="paste its MusicBrainz or Spotify link" onclick={() => (identity = true)}>who is it?</button>
        </span>
        <div class="acts">
          <button class="btn" onclick={startHere}><span class="accent">→</span> start a journey from here</button>
          {#if !card.added && !card.excluded}
            <button class="btn" title="to discover: neither added nor excluded yet — add it to your forkstify" onclick={() => gesture("Add")}><Icon name="plus" size={16} /> add to my forkstify</button>
          {/if}
          <div class="group">
            <button class="ico heart" class:liked={card.liked} aria-pressed={card.liked}
              title={card.liked ? "liked — click to remove" : "more often"} aria-label={card.liked ? "remove from the liked" : "more often"}
              onclick={() => gesture(card!.liked ? "Unlike" : "Like")}><Icon name="heart" /></button>
            <button class="ico" title="less often" aria-label="less often: play this artist less" onclick={() => gesture("Skip")}><Icon name="less" /></button>
            <button class="ico web" title="search them on the web" aria-label="search {card.name} on the web" onclick={() => searchWeb(card!.name)}>web</button>
            <button class="ico danger" class:on={card.excluded} aria-pressed={card.excluded}
              title={card.excluded ? "excluded — click to include again" : "exclude: out of your forkstify — branches, map, catalog, search"}
              aria-label={card.excluded ? "include this artist again" : "exclude this artist from your forkstify"}
              onclick={() => gesture(card!.excluded ? "Include" : "Exclude")}><Icon name="never" /></button>
          </div>
        </div>
      </div>
      <div class="tops">
        <div class="head"><h2>top tracks</h2><span class="small meta">what plays first</span></div>
        {#each card.tops as top}
          <div class="top-row">
            <Cover url={top.cover} size={36} alt="" />
            <span class="mono what"><span class="t">{top.title}</span>
              {#if top.album}<button class="small meta album" onclick={() => go({ name: "album", slug, title: top.album!, track: top.uri ? { title: top.title, uri: top.uri } : undefined })}>{top.album}</button>{/if}</span>
            <button class="like" class:liked={top.liked} aria-pressed={top.liked}
              aria-label={top.liked ? `liked: remove the like on ${top.title}` : `like ${top.title}: more often`}
              title={top.liked ? "liked — click to remove" : "more often"}
              onclick={() => likeTop(top.title)}><Icon name="heart" size={18} /></button>
            <button class="like q" title="play it next" aria-label="play {top.title} next"
              onclick={() => queueTrack({ slug, artist: card!.name, title: top.title, uri: top.uri }, true)}><Icon name="next_up" size={18} /></button>
            <button class="like q" title="add it to the queue" aria-label="add {top.title} to the queue"
              onclick={() => queueTrack({ slug, artist: card!.name, title: top.title, uri: top.uri }, false)}><Icon name="queue" size={18} /></button>
            <button class="go" title="start a journey from this track" onclick={() => startTop(top.title, top.uri)}>→</button>
          </div>
        {/each}
      </div>
    </section>

    <section class="rest">
      <div class="links">
        <span class="meta">where a branch can go from here, and why</span>
        {#if undo}
          <div class="undo small"><span>{undo.what} — saved</span>
            <button class="link" onclick={takeBack}>undo</button></div>
        {/if}

        <div class="head"><h2>links</h2><span class="small meta">shared with everyone · <span class="mark">yours</span> = written here, proposable</span></div>
        {#each card.links as link}
          <article>
            <div class="mono line">
              <span class="kind {kindOf(link)}">{label(link.kind)}</span>
              <span class="accent">→</span>
              {#if link.carded}<button class="to" onclick={() => go({ name: "artist", slug: link.to })}>{link.name}</button>
              {:else}<button class="to dim-name" title="no card yet: look at it before keeping it" onclick={() => go({ name: "artist", slug: link.to })}>{link.name}</button>{/if}
              {#if link.personal}<span class="mark small" title="not in the reference: yours, proposable">yours</span>{/if}
              <span class="grow"></span>
              <Gauge value={link.proximity} kind={kindOf(link)} />
              <button class="link small" onclick={() => (open = { what: "link", link })}>{link.kind === "audience" ? "confirm" : "edit"}</button>
              <button class="x" aria-label="remove the link to {link.name}" title="remove" onclick={() => removeLink(link)}>×</button>
            </div>
            {#if link.note}<span class="mono small note">{link.note}</span>{/if}
          </article>
        {:else}
          <span class="small meta">no link yet</span>
        {/each}

        <div class="head"><h2>my connections</h2><span class="small meta">only you: they stay in your catalog, never proposed</span></div>
        {#each card.connections as link}
          <article class="mine-row">
            <div class="mono line">
              <span class="kind mine">yours</span><span class="accent">→</span>
              {#if link.carded}<button class="to" onclick={() => go({ name: "artist", slug: link.to })}>{link.name}</button>
              {:else}<button class="to dim-name" title="no card yet: look at it before keeping it" onclick={() => go({ name: "artist", slug: link.to })}>{link.name}</button>{/if}
              <span class="grow"></span>
              <Gauge value={link.proximity} kind="mine" />
              <button class="link small" onclick={() => (open = { what: "mine", link })}>edit</button>
              <button class="x" aria-label="remove the connection to {link.name}" title="remove" onclick={() => removeMine(link)}>×</button>
            </div>
          </article>
        {:else}
          <span class="small meta">none yet</span>
        {/each}

        <div class="head"><h2>guessed for you</h2><span class="small meta">near in the vectors{card.agent ? ", or proposed by Claude" : ""}, linked by nothing yet: keep or dismiss</span>
          {#if card.asking}<span class="small meta asking">asking Claude… the music goes on</span>
          {:else if card.agent}<div><button class="link small" title="Claude Code reads your liked artists and proposes links — it uses your Claude account" onclick={askClaude}>{card.proposed.length ? "ask Claude again" : "ask Claude"}</button></div>{/if}
        </div>
        {#each card.proposed as p}
          <article class="proposed">
            <div class="mono line">
              <span class="kind ai">claude</span><span class="accent">→</span>
              <button class="to" onclick={() => go({ name: "artist", slug: p.slug })}>{p.name}</button>
              <span class="grow"></span>
              <Gauge value={p.proximity} kind="vec" />
              <button class="link small" onclick={() => (open = { what: "proposed", p })}>keep</button>
              <button class="link small" title="it will not be proposed again" onclick={() => dismiss(p.slug)}>dismiss</button>
            </div>
            <span class="mono small note">{label(p.kind)} — {p.reason} · {p.lean === "card" ? "a card link, Claude thinks" : "a connection of yours, Claude thinks"}</span>
          </article>
        {/each}
        {#each card.guessed as guess}
          <article class="guess">
            <div class="mono line">
              <span class="kind vec">guessed</span><span class="accent">→</span>
              <button class="to" onclick={() => go({ name: "artist", slug: guess.slug })}>{guess.name}</button>
              <span class="grow"></span>
              <button class="link small" onclick={() => (open = { what: "guess", guess })}>keep</button>
              <button class="link small" title="it will not be guessed again" onclick={() => dismiss(guess.slug)}>dismiss</button>
            </div>
            <span class="mono small note">{why(guess)}</span>
          </article>
        {:else}
          {#if !card.proposed.length}<span class="small meta">nothing near that is not linked already</span>{/if}
        {/each}

        <div><button class="btn" aria-haspopup="dialog" onclick={() => (open = { what: "add" })}><span class="accent">+</span> add an artist</button></div>
        {#if open}
          {@const o = open}
          {#if o.what === "add"}
            <LinkEditor from={slug} fromName={card.name} kinds={card.kinds} onsubmit={written} oncancel={() => (open = null)} />
          {:else if o.what === "link"}
            <LinkEditor from={slug} fromName={card.name} kinds={card.kinds} target={{ slug: o.link.to, name: o.link.name }} ways="link"
              title={o.link.kind === "audience" ? `confirm ${card.name} → ${o.link.name}` : null}
              initial={o.link.kind === "audience" ? null : { kind: o.link.kind, proximity: o.link.proximity, note: o.link.note ?? "" }}
              onsubmit={written} oncancel={() => (open = null)} />
          {:else if o.what === "mine"}
            <LinkEditor from={slug} fromName={card.name} kinds={card.kinds} target={{ slug: o.link.to, name: o.link.name }} ways="mine"
              initial={{ kind: "similar", proximity: o.link.proximity, note: "" }} onsubmit={written} oncancel={() => (open = null)} />
          {:else if o.what === "proposed"}
            <LinkEditor from={slug} fromName={card.name} kinds={card.kinds} target={{ slug: o.p.slug, name: o.p.name }}
              lean={o.p.lean === "card" ? "link" : "mine"} initial={{ kind: o.p.kind, proximity: o.p.proximity, note: o.p.reason }}
              onsubmit={written} oncancel={() => (open = null)} />
          {:else if o.what === "guess"}
            <LinkEditor from={slug} fromName={card.name} kinds={card.kinds} target={{ slug: o.guess.slug, name: o.guess.name }}
              onsubmit={written} oncancel={() => (open = null)} />
          {/if}
        {/if}
      </div>
      <div class="disco">
        <div class="head"><h2>discography</h2>
          <span class="small meta">{card.loading ? "being fetched from MusicBrainz and Spotify…" : `${card.releases.length} releases, newest first · what the engine draws from`}</span></div>
        <div class="tiles">
          {#each card.releases as release}<ReleaseTile {slug} {release} />{/each}
        </div>
      </div>
    </section>
    {#if identity}
      <IdsEditor name={card.name} mbid={card.mbid} spotify={card.spotify} oncancel={() => (identity = false)} onsubmit={setIds}
        consequence="a Spotify link sets its id and matches its albums again; another MusicBrainz artist makes the whole card again (git keeps the old one)" />
    {/if}
  </main>
{:else}
  <p class="pad meta">…</p>
{/if}

<style>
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
  .links { flex: 1 1 420px; min-width: 0; display: flex; flex-direction: column; gap: var(--space-3); }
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

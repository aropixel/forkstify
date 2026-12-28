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
  import RecordAdder from "./RecordAdder.svelte";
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
  /** The top tracks in a window of four rows (Joel's mockup, 2026-12-23:
   * the qualified cards carry eight to ten): the first row shown, from
   * the scroll; the arrows move it a row at a time. */
  const SHOWN = 4;
  let win = $state<HTMLDivElement | null>(null);
  let first = $state(0);
  const rowHeight = () => (win?.firstElementChild as HTMLElement | null)?.offsetHeight ?? 61;
  function onTopsScroll() {
    if (win) first = Math.round(win.scrollTop / rowHeight());
  }
  function scrollTops(by: number) {
    win?.scrollTo({ top: (first + by) * rowHeight(), behavior: "smooth" });
  }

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

  async function gesture(g: "Like" | "Unlike" | "Skip" | "Exclude" | "Include" | "Add" | "Withdraw") {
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
  // a record the harvest leaves out (0101)
  let adding = $state(false);
  async function addRecord(page: string) {
    adding = false;
    await send({ AddRecord: { slug, musicbrainz: page } });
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
  /** What the dialog says of a link before its form: its type, towards
   * whom, and why it is there — what the block under the map said. */
  function aboutOf(o: Open) {
    if (o.what === "link") {
      const l = o.link;
      const mark = l.mine ? "mine" : l.kind === "audience" ? "maybe" : "link";
      const note = l.note ?? "";
      return { mark, type: l.mine && l.kind === "mine" ? t("your link") : label(l.kind), slug: l.to, name: l.name, carded: l.carded, mine: l.mine, note };
    }
    if (o.what === "proposed") return { mark: "sug", type: `claude · ${label(o.p.kind)}`, slug: o.p.slug, name: o.p.name, carded: true, mine: false, note: o.p.reason };
    if (o.what === "guess") return { mark: "sug", type: t("guessed"), slug: o.guess.slug, name: o.guess.name, carded: true, mine: false, note: why(o.guess) };
    return null;
  }
  /** An action from the dialog closes it — after reading what it acts on:
   *  the dialog's `{@const}`s follow `open`, and are null once it closes. */
  const closing = (f: () => unknown) => () => { f(); open = null; };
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
        <span class="sg-kick">{card.excluded ? `${t("excluded|card")} · ` : card.added ? "" : `${t("to discover")} · `}{t("artist card")}{card.origin ? ` · ${card.origin}` : ""}{card.begin ? ` · ${t("since {year}", { year: card.begin.slice(0, 4) })}` : ""}</span>
        <h1 class="sg-h1"><span class="lit">{card.name}</span></h1>
        {#if card.original}<span class="original" title={t("its name in its own script")}>{card.original}</span>{/if}
        {#if card.tags.length}<div class="tags">{#each card.tags as tag}<span class="sg-chip">{tag}</span>{/each}</div>{/if}
        {#if card.description}<p>{card.description}</p>{/if}
        <span class="ids">
          {#if card.mbid}<button class="idl" title={t("its MusicBrainz page")} onclick={() => openArtist("musicbrainz", card!.mbid!)}>MusicBrainz ↗</button>{:else}<span class="meta">{t("no MusicBrainz id")}</span>{/if}
          {#if card.spotify}<button class="idl" title={t("its Spotify page")} onclick={() => openArtist("spotify", card!.spotify!)}>Spotify ↗</button>
          {:else if card.seeking_spotify}<span class="meta">{t("looking for its Spotify id…")}</span>
          {:else}<span class="warn">{t("no Spotify id: its albums cannot be matched")}</span>{/if}
          <button class="idl" title={t("paste its MusicBrainz or Spotify link")} onclick={() => (identity = true)}>{t("who is it?")}</button>
        </span>
        <div class="acts">
          <button class="sg-btn sg-btn-main" onclick={startHere}><Icon name="go" size={16} /> {t("start a journey from here")}</button>
          {#if !card.added && !card.excluded}
            <button class="sg-btn add" title={t("to discover: neither added nor excluded yet — add it to your forkstify")} onclick={() => gesture("Add")}><Icon name="plus" size={16} /> {t("add to my forkstify")}</button>
          {:else if card.added}
            <button class="sg-btn added" aria-pressed="true" title={t("in your forkstify — untick to take it out: back to discover")} onclick={() => gesture("Withdraw")}><Icon name="check" size={16} /> {t("added|artist")}</button>
          {/if}
          <div class="group">
            <button class="sg-ico sg-ico-s heart" class:liked={card.liked} aria-pressed={card.liked}
              title={card.liked ? t("liked — click to remove") : t("more often")} aria-label={card.liked ? t("remove from the liked") : t("more often")}
              onclick={() => gesture(card!.liked ? "Unlike" : "Like")}><Icon name="heart" size={20} /></button>
            <button class="sg-ico sg-ico-s" title={t("less often")} aria-label={t("less often: play this artist less")} onclick={() => gesture("Skip")}><Icon name="less" size={20} /></button>
            <button class="sg-btn sg-btn-s sg-btn-quiet" title={t("search them on the web")} aria-label={t("search {name} on the web", { name: card.name })} onclick={() => searchWeb(card!.name)}>{t("web")}</button>
            <button class="sg-ico sg-ico-s danger" class:on={card.excluded} aria-pressed={card.excluded}
              title={card.excluded ? t("excluded — click to include again") : t("exclude: out of your forkstify — branches, map, catalog, search")}
              aria-label={card.excluded ? t("include this artist again") : t("exclude this artist from your forkstify")}
              onclick={() => gesture(card!.excluded ? "Include" : "Exclude")}><Icon name="never" size={20} /></button>
          </div>
        </div>
      </div>
      <div class="tops panel">
        <div class="head"><span class="grow"><h2 class="sg-title">{t("top tracks")}</h2><span class="small meta">{t("what plays first")}{card.tops_changed ? ` · ${t("as you changed them, never proposed")}` : ""}</span></span>
          {#if card.tops.length > SHOWN}
            <span class="tl-pos"><b>{first + 1}–{Math.min(first + SHOWN, card.tops.length)}</b> {t("of {n}", { n: card.tops.length })}</span>
            <span class="tl-nav">
              <button aria-label={t("earlier tracks")} disabled={first === 0} onclick={() => scrollTops(-1)}><Icon name="up" size={16} stroke={1.8} /></button>
              <button aria-label={t("later tracks")} disabled={first + SHOWN >= card.tops.length} onclick={() => scrollTops(1)}><Icon name="down" size={16} stroke={1.8} /></button>
            </span>
          {/if}
          {#if card.tops_changed}<div><button class="link" title={t("forget your changes to the top tracks")} onclick={resetTops}>{t("back to the shared catalog's|tops")}</button></div>{/if}</div>
        <div class="tl-win" class:scrolls={card.tops.length > SHOWN} class:is-top={card.tops.length > SHOWN && first === 0}
          class:is-mid={first > 0 && first + SHOWN < card.tops.length} class:is-end={first > 0 && first + SHOWN >= card.tops.length}
          bind:this={win} onscroll={onTopsScroll}>
        {#each card.tops as top}
          <div class="top-row sg-lr">
            <Cover url={top.cover} name={top.album ?? top.title} size={44} alt="" />
            <span class="what"><span class="sg-name t">{top.title}</span>
              {#if top.album}<button class="small meta album" onclick={() => go({ name: "album", slug, title: top.album!, track: top.uri ? { title: top.title, uri: top.uri } : undefined })}>{top.album}</button>{/if}</span>
            <span class="acts">
            <button class="sg-ico sg-ico-s heart" class:liked={top.liked} aria-pressed={top.liked}
              aria-label={top.liked ? t("liked: remove the like on {title}", { title: top.title }) : t("like {title}: more often", { title: top.title })}
              title={top.liked ? t("liked — click to remove") : t("more often")}
              onclick={() => likeTop(top.title, top.album)}><Icon name="heart" size={18} /></button>
            <button class="sg-ico sg-ico-s" title={t("play it next")} aria-label={t("play {title} next", { title: top.title })}
              onclick={() => queueTrack({ slug, artist: card!.name, title: top.title, uri: top.uri }, true)}><Icon name="next_up" size={18} /></button>
            <button class="sg-ico sg-ico-s" title={t("add it to the queue")} aria-label={t("add {title} to the queue", { title: top.title })}
              onclick={() => queueTrack({ slug, artist: card!.name, title: top.title, uri: top.uri }, false)}><Icon name="queue" size={18} /></button>
            <button class="sg-ico sg-ico-s go" title={t("start a journey from this track")} onclick={() => startTop(top.title, top.uri)}><Icon name="go" size={18} /></button>
            </span>
          </div>
        {/each}
        </div>
        {#if card.tops.length > SHOWN && first + SHOWN < card.tops.length}
          <div class="tl-more">{t("{n} more below · scroll, or use the arrows", { n: card.tops.length - first - SHOWN })}</div>
        {/if}
      </div>
    </section>

    <section class="rest">
      <div class="links panel">
        <div class="lhead">
          <div class="titles">
            <h2 class="sg-title">{t("where a branch can go from here")}</h2>
            <span class="small meta">{counts(card)}{view === "map" ? ` · ${t("closer to the centre means a stronger link")}` : ""}</span>
          </div>
          <div class="tools">
            <div class="sg-seg" role="group" aria-label={t("view")}>
              <button class:on={view === "map"} aria-pressed={view === "map"} onclick={() => show("map")}>{t("map")}</button>
              <button class:on={view === "list"} aria-pressed={view === "list"} onclick={() => show("list")}>{t("list")}</button>
            </div>
            <button class="sg-btn sg-btn-s" aria-haspopup="dialog" onclick={() => (open = { what: "add" })}><Icon name="plus" size={14} /> {t("add an artist")}</button>
            {#if card.asking}<span class="small meta asking">{t("Claude is looking for links — playback goes on")}</span>
            {:else if card.agent}<button class="sg-btn sg-btn-s guess-b" title={t("Claude Code reads your liked artists and proposes links — it uses your Claude account")} onclick={askClaude}>{card.proposed.length ? t("ask Claude again") : t("ask Claude")}</button>{/if}
          </div>
        </div>
        {#if undo}
          <div class="undo small"><span>{t("{what} — saved", { what: undo.what })}</span>
            <button class="link" onclick={takeBack}>{t("undo")}</button></div>
        {/if}

        {#if view === "map"}
          <LinkMap {card} current={open ? aboutOf(open)?.slug ?? null : null} onedit={(link) => (open = { what: "link", link })}
            onkeepguess={(guess) => (open = { what: "guess", guess })} onkeepproposed={(p) => (open = { what: "proposed", p })} />
        {:else}
        <div class="head"><h3>{t("links")}</h3><span class="small meta">{t("the shared catalog's, and")} <span class="sg-chip sg-chip-yours mark">{t("yours")}</span> {t("— what you draw or change stays yours, never proposed")}</span></div>
        {#each card.links as link}
          <article class:mine-row={link.mine}>
            <div class="line">
              <span class="kind {kindOf(link)}">{link.mine && link.kind === "mine" ? t("your link") : label(link.kind)}</span>
              <span class="accent">→</span>
              {#if link.carded}<button class="to" onclick={() => go({ name: "artist", slug: link.to })}>{link.name}</button>
              {:else}<button class="to dim-name" title={t("no card yet: look at it before keeping it")} onclick={() => go({ name: "artist", slug: link.to })}>{link.name}</button>{/if}
              {#if link.mine}<span class="sg-chip sg-chip-yours mark" title={t("drawn or changed by you — never proposed")}>{t("yours")}</span>{/if}
              <span class="grow"></span>
              <Gauge value={link.proximity} kind={kindOf(link)} />
              <button class="link small" onclick={() => (open = { what: "link", link })}>{link.kind === "audience" ? t("confirm") : t("edit")}</button>
              {#if link.replaced}<button class="link small" title={t("forget your change: the shared catalog's link again")} onclick={() => resetLink(link)}>{t("shared catalog's")}</button>{/if}
              <button class="sg-ico sg-ico-s x" aria-label={t("remove the link to {name}", { name: link.name })} title={t("remove, for you")} onclick={() => removeLink(link)}><Icon name="close" size={16} /></button>
            </div>
            {#if link.why.length}<div class="whys">{#each link.why as w}<span class="sg-chip sg-chip-yours">{w}</span>{/each}</div>
            {:else if link.note}<span class="small note">{link.note}</span>{/if}
          </article>
        {:else}
          <span class="small meta">{t("no link yet")}</span>
        {/each}

        <div class="head"><h3>{t("guessed for you")}</h3><span class="small meta">{card.agent ? t("near in the vectors, or proposed by Claude, linked by nothing yet: keep or dismiss") : t("near in the vectors, linked by nothing yet: keep or dismiss")}</span>
        </div>
        {#each card.proposed as p}
          <article class="proposed">
            <div class="line">
              <span class="kind ai">claude</span><span class="accent">→</span>
              <button class="to" onclick={() => go({ name: "artist", slug: p.slug })}>{p.name}</button>
              <span class="grow"></span>
              <Gauge value={p.proximity} kind="vec" />
              <button class="link small" onclick={() => (open = { what: "proposed", p })}>{t("keep")}</button>
              <button class="link small" title={t("it will not be proposed again")} onclick={() => dismiss(p.slug)}>{t("dismiss")}</button>
            </div>
            <span class="small note">{label(p.kind)} — {p.reason}</span>
          </article>
        {/each}
        {#each card.guessed as guess}
          <article class="guess">
            <div class="line">
              <span class="kind vec">{t("guessed")}</span><span class="accent">→</span>
              <button class="to" onclick={() => go({ name: "artist", slug: guess.slug })}>{guess.name}</button>
              <span class="grow"></span>
              <button class="link small" onclick={() => (open = { what: "guess", guess })}>{t("keep")}</button>
              <button class="link small" title={t("it will not be guessed again")} onclick={() => dismiss(guess.slug)}>{t("dismiss")}</button>
            </div>
            <span class="small note">{why(guess)}</span>
          </article>
        {:else}
          {#if !card.proposed.length}<span class="small meta">{t("nothing near that is not linked already")}</span>{/if}
        {/each}
        {/if}
        {#if open}
          {@const o = open}
          {@const ab = aboutOf(o)}
          {#snippet about()}
            {#if ab}
              {#if ab.note}<span class="note-in">{ab.note}</span>{/if}
              <button class="link small to-card" onclick={closing(() => go({ name: "artist", slug: ab.slug }))}>{ab.carded ? t("open its card") : t("no card yet: look at it before keeping it")}</button>
            {/if}
          {/snippet}
          {#snippet extra()}
            {#if o.what === "link"}
              {#if o.link.replaced}<button class="sg-btn" title={t("forget your change: the shared catalog's link again")} onclick={closing(() => resetLink(o.link))}>{t("shared catalog's")}</button>{/if}
              <button class="sg-btn sg-btn-danger" title={t("remove, for you")} onclick={closing(() => removeLink(o.link))}>{o.link.kind === "audience" ? t("dismiss") : t("remove for me")}</button>
            {:else if o.what === "proposed"}
              <button class="sg-btn sg-btn-danger" title={t("it will not be proposed again")} onclick={closing(() => dismiss(o.p.slug))}>{t("dismiss")}</button>
            {:else if o.what === "guess"}
              <button class="sg-btn sg-btn-danger" title={t("it will not be guessed again")} onclick={closing(() => dismiss(o.guess.slug))}>{t("dismiss")}</button>
            {/if}
          {/snippet}
          {#if o.what === "add"}
            <LinkEditor from={slug} fromName={card.name} kinds={card.kinds} onsubmit={written} oncancel={() => (open = null)} />
          {:else if o.what === "link"}
            <LinkEditor from={slug} fromName={card.name} kinds={card.kinds} target={{ slug: o.link.to, name: o.link.name, cover: o.link.cover }}
              origin={o.link.mine ? "yours" : o.link.kind === "audience" ? "to confirm" : "shared"}
              initial={{ strength: o.link.proximity, how: howOf(o.link), why: o.link.why }} {about} {extra}
              onsubmit={written} oncancel={() => (open = null)} />
          {:else if o.what === "proposed"}
            <LinkEditor from={slug} fromName={card.name} kinds={card.kinds} target={{ slug: o.p.slug, name: o.p.name, cover: o.p.cover }} origin="suggestion"
              initial={{ strength: o.p.proximity, how: o.p.kind, why: o.p.reason ? [o.p.reason] : [] }} {about} {extra}
              onsubmit={written} oncancel={() => (open = null)} />
          {:else if o.what === "guess"}
            <LinkEditor from={slug} fromName={card.name} kinds={card.kinds} target={{ slug: o.guess.slug, name: o.guess.name, cover: o.guess.cover }} origin="guessed" {about} {extra}
              onsubmit={written} oncancel={() => (open = null)} />
          {/if}
        {/if}
      </div>
      <div class="disco panel">
        <div class="head"><h2 class="sg-title">{t("discography")}</h2>
          <span class="small meta">{card.loading ? t("being fetched from MusicBrainz and Spotify…") : plural(card.releases.length, "{n} release, newest first · what the engine draws from", "{n} releases, newest first · what the engine draws from")}</span>
          {#if card.mbid && !card.loading}<div><button class="link" title={t("a release added on MusicBrainz since shows; what you added or pasted stays")} onclick={rediscover}>{t("ask MusicBrainz again")}</button>
            · <button class="link" title={t("a compilation or a live forkstify leaves out, by its MusicBrainz page")} onclick={() => (adding = true)}>{t("add a record")}</button></div>{/if}</div>
        <div class="tiles">
          {#each card.releases as release}<ReleaseTile {slug} {release} />{/each}
        </div>
        <!-- MusicBrainz or Spotify did not answer: reading the card again
             asks them again (a card with no discography harvests it) -->
        {#if !card.loading && !card.releases.length}
          <button class="sg-btn sg-btn-s again" onclick={rediscover}>{t("fetch it again")}</button>
        {/if}
        <UnmatchedReleases {slug} unmatched={card.unmatched} onchange={load} />
      </div>
    </section>
    {#if adding}
      <RecordAdder name={card.name} oncancel={() => (adding = false)} onsubmit={addRecord} />
    {/if}
    {#if identity}
      <IdsEditor name={card.name} mbid={card.mbid} spotify={card.spotify} oncancel={() => (identity = false)} onsubmit={setIds}
        consequence={t("a Spotify link sets its id and matches its albums again; another MusicBrainz artist makes the whole card again (git keeps the old one)")} />
    {/if}
  </main>
{:else}
  <p class="pad meta">…</p>
{/if}

<style>
  main { display: flex; flex-direction: column; gap: 28px; padding: 0 48px 48px; }
  .pad { padding: 24px 48px; margin: 0; }
  .meta { color: var(--ink-quiet); }
  .again { align-self: flex-start; margin-top: 14px; }
  /* who: the name lit by the journey's gradient, the top tracks on glass beside */
  .card { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 20px; align-items: start; padding-top: 8px; }
  .who { min-width: 0; display: flex; flex-direction: column; gap: 14px; }
  /* the name in its own script, under its Latin one (0090) */
  .original { margin-top: -6px; font-size: 15px; color: var(--ink-quiet); }
  .lit { background: var(--grad-journey); -webkit-background-clip: text; background-clip: text; color: transparent; }
  .tags { display: flex; flex-wrap: wrap; gap: 8px; }
  p { margin: 0; max-width: 68ch; color: var(--ink); }
  .ids { display: flex; flex-wrap: wrap; align-items: baseline; gap: 4px 16px; font-size: var(--size-meta); }
  .to-card { align-self: flex-start; }
  .idl, .link { font-size: var(--size-meta); color: var(--role-catalog); text-decoration: underline; text-underline-offset: 3px; }
  .idl:hover, .link:hover { color: var(--ink); }
  .warn { color: var(--role-yours); }
  .acts { display: flex; flex-wrap: wrap; align-items: center; gap: 10px 16px; padding-top: 8px; }
  .group { display: flex; align-items: center; gap: 4px; }
  .sg-btn.add { border-color: var(--role-comfort); color: var(--role-comfort); }
  .sg-btn.added { border-color: var(--role-comfort); background: var(--role-comfort); color: var(--ink-on-light); }
  .sg-btn.added:hover { background: transparent; color: var(--role-comfort); }
  .heart { color: var(--ink-quiet); }
  .heart:hover, .heart.liked { color: var(--role-playing); }
  .heart.liked :global(svg path) { fill: currentColor; }
  .danger:hover { color: var(--role-danger); background: var(--role-danger-tint); }
  .danger.on { background: var(--role-danger); color: var(--ink-on-light); }
  .panel { padding: 28px; border-radius: var(--radius-l); background: var(--veil-1); border: 1px solid var(--line); min-width: 0; }
  .tops { padding: 20px; display: flex; flex-direction: column; }
  .head { display: flex; flex-wrap: wrap; align-items: baseline; gap: 6px 14px; padding-bottom: 14px; }
  .head > div { flex-basis: 100%; }
  h2 { margin: 0; }
  h3 { margin: 0; font-family: var(--font-display); font-weight: 600; font-size: var(--size-name); color: var(--ink); }
  .top-row { grid-template-columns: 44px minmax(0, 1fr) auto; }
  .head .grow { flex: 1; display: flex; flex-wrap: wrap; align-items: baseline; gap: 6px 14px; min-width: 0; }
  .head { align-items: center; }
  /* four rows and half of the fifth, faded where more waits */
  .tl-win.scrolls { max-height: calc(4.5 * 61px); overflow-y: auto; scrollbar-width: none; overscroll-behavior: contain; }
  .tl-win.scrolls::-webkit-scrollbar { display: none; }
  .tl-win.is-top { mask-image: linear-gradient(to bottom, #000 calc(100% - 64px), transparent); }
  .tl-win.is-end { mask-image: linear-gradient(to top, #000 calc(100% - 64px), transparent); }
  .tl-win.is-mid { mask-image: linear-gradient(to bottom, transparent, #000 64px, #000 calc(100% - 64px), transparent); }
  .tl-pos { font-size: var(--size-meta); color: var(--ink-quiet); font-variant-numeric: tabular-nums; white-space: nowrap; }
  .tl-pos b { font-family: var(--font-display); font-weight: 600; color: var(--ink); }
  .tl-nav { display: inline-flex; border-radius: 999px; border: 1px solid var(--line-strong); overflow: hidden; }
  .tl-nav button { display: flex; align-items: center; justify-content: center; width: 32px; height: 28px; color: var(--ink); }
  .tl-nav button + button { border-left: 1px solid var(--line); }
  .tl-nav button:disabled { color: var(--ink-quiet); cursor: default; }
  .tl-more { display: flex; justify-content: center; padding-top: 6px; font-size: var(--size-meta); color: var(--ink-quiet); }
  .what { min-width: 0; display: flex; flex-direction: column; }
  .what > * { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; max-width: 100%; text-align: left; }
  .t { color: var(--ink); }
  .album { font-size: var(--size-meta); }
  .album:hover { color: var(--role-catalog); }
  .top-row .acts { gap: 2px; padding: 0; flex-wrap: nowrap; }
  .top-row .acts > :not(.heart) { color: var(--ink-quiet); }
  .top-row .acts > :not(.heart):hover { color: var(--ink); }
  .top-row .acts > .go, .top-row .acts > .go:hover { color: var(--role-branch); }
  /* where a branch can go, and the records */
  .rest { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 20px; align-items: start; }
  .links { display: flex; flex-direction: column; gap: 10px; }
  .lhead { display: flex; flex-direction: column; gap: 14px; padding-bottom: 6px; }
  .titles { display: flex; flex-wrap: wrap; align-items: baseline; gap: 6px 14px; }
  .titles .small { color: var(--ink-quiet); }
  .tools { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; }
  .guess-b { border-color: var(--role-branch); color: var(--role-branch); }
  .asking { font-style: italic; }
  .links .head { padding: 18px 0 4px; }
  .mark { height: 22px; padding: 0 8px; font-size: 11px; }
  /* the list view: one row per link, a coloured edge for who says so */
  article { display: flex; flex-direction: column; gap: 6px; padding: 10px 12px 10px 16px; border-radius: 12px;
    border-left: 3px solid var(--role-catalog); background: var(--veil-1); }
  article + article { margin-top: 2px; }
  article:hover { background: var(--veil-2); }
  article.mine-row { border-left-color: var(--role-yours); }
  article.guess, article.proposed { border-left: 3px dashed var(--role-branch); }
  .line { display: flex; align-items: center; gap: 10px; min-width: 0; }
  .grow { flex-grow: 1; }
  .kind { font-size: var(--size-label); font-weight: 600; color: var(--role-catalog); }
  .kind.aud { color: var(--ink-quiet); }
  .kind.mine { color: var(--role-yours); }
  .kind.vec, .kind.ai { color: var(--role-branch); }
  .kind.ai { font-style: italic; }
  .accent { color: var(--role-branch); }
  .to { font-family: var(--font-display); font-weight: 600; color: var(--ink); }
  .to:hover { color: var(--role-catalog); }
  .dim-name { color: var(--ink-quiet); font-weight: 400; }
  .whys { display: flex; flex-wrap: wrap; gap: 6px; }
  .note { color: var(--ink-quiet); }
  .x { color: var(--ink-quiet); }
  .undo { display: flex; gap: 14px; align-items: baseline; padding: 8px 16px; border-radius: var(--radius-pill);
    background: var(--role-yours-tint); color: var(--ink); }
  .undo .link { color: var(--role-yours); }
  .tiles { display: grid; grid-template-columns: repeat(auto-fill, minmax(120px, 1fr)); gap: 22px 18px; padding-top: 16px; }
  @media (max-width: 1100px) {
    main { padding: 0 24px 24px; }
    .card, .rest { grid-template-columns: minmax(0, 1fr); }
  }
  /* in the link's dialog: the note, under where the link comes from */
  .note-in { color: var(--ink); }
</style>

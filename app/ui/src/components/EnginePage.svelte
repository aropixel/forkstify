<script lang="ts">
  // The settings' engine page (0050), Joel's mockup "Settings · the
  // engine": every number of `[tuning]` in plain words, a bar of steps to
  // set it, − and + for a fine step, a small graph that follows. The
  // changes wait on the page; "apply" writes them to config.toml and puts
  // them in force at once, when the whole is sane (0051).
  import { onMount } from "svelte";
  import { ask, send } from "../lib/frontier";
  import type { Tuning } from "../lib/bindings/Tuning";
  import type { TuningView } from "../lib/bindings/TuningView";
  import { COMFORT } from "../lib/wording";
  import { t, plural, lang } from "../lib/i18n/index.svelte";
  import Icon from "./Icon.svelte";
  import SettingsNav from "./SettingsNav.svelte";

  let { comfort }: { comfort: number } = $props();

  type Key = keyof Tuning;
  /** min, max, min excluded, step, decimals, prefix, suffix, the range in words. */
  type Spec = [number, number, boolean, number, number, string, string, string];
  const P: Record<Key, Spec> = {
    track_cooldown_floor: [0, 1, false, 0.05, 2, "", "", "0 to 1"],
    track_cooldown_half_life: [0, 9999, true, 1, 0, "", " days", "above 0"],
    artist_cooldown_floor: [0, 1, false, 0.05, 2, "", "", "0 to 1"],
    artist_cooldown_half_life: [0, 9999, true, 1, 0, "", " days", "above 0"],
    less_often: [0, 1, true, 0.05, 2, "×", "", "above 0, up to 1"],
    more_often: [1, 99, false, 0.05, 2, "×", "", "0 for the mirror, or 1 and above"],
    weight_floor: [0, 99, true, 0.05, 2, "", "", "above 0"],
    weight_ceiling: [0, 99, true, 0.25, 2, "", "", "above 0"],
    plays_reference: [0, 9999, true, 1, 0, "", " plays", "above 0"],
    plays_half_life: [0, 9999, true, 10, 1, "", " days", "above 0"],
    top_weight: [0, 99, true, 0.25, 2, "", "", "above 0"],
    liked_weight_cocoon: [0, 99, true, 0.5, 1, "", "", "above 0"],
    liked_weight_open: [0, 99, true, 0.5, 1, "", "", "above 0"],
    tail_weight: [0, 99, true, 0.05, 2, "", "", "above 0"],
    universe_half_life: [0, 999, true, 1, 0, "", " artists|unit", "above 0"],
    regulars_pool: [2, 999, false, 1, 0, "", " artists|unit", "2 and above"],
    far_known: [0, 1, false, 0.05, 2, "", "", "0 to 1"],
    far_little: [0, 1, false, 0.05, 2, "", "", "0 to 1"],
    far_hops: [1, 99, false, 1, 0, "", " links", "1 and above"],
    new_days: [0, 9999, true, 1, 0, "", " days", "above 0"],
    album_heard_share: [0.05, 1, false, 0.05, 2, "", "", "above 0, up to 1"],
    album_cooldown_floor: [0, 1, false, 0.05, 2, "", "", "0 to 1"],
    album_cooldown_half_life: [0, 9999, true, 1, 0, "", " days", "above 0"],
    album_liked_weight: [1, 99, false, 0.25, 2, "×", "", "1 and above"],
    discover_weight_cocoon: [0, 99, false, 0.05, 2, "×", "", "0 and above"],
    discover_weight_open: [0, 99, false, 0.05, 2, "×", "", "0 and above"],
    patch_outside_cocoon: [0, 0.5, false, 0.05, 2, "", "", "0 to 0.5"],
    patch_outside_open: [0, 0.5, false, 0.05, 2, "", "", "0 to 0.5"],
    patch_outside_hops: [1, 99, false, 1, 0, "", " links", "1 and above"],
    leap_floor_cocoon: [-1, 1, false, 0.01, 2, "", "", "−1 to 1"],
    leap_floor_open: [-1, 1, false, 0.01, 2, "", "", "−1 to 1"],
    leap_trust_cocoon: [-1, 1, false, 0.01, 2, "", "", "−1 to 1"],
    leap_trust_open: [-1, 1, false, 0.01, 2, "", "", "−1 to 1"],
    spotify_match_days: [1, 9999, false, 1, 0, "", " days", "1 and above"],
    door_weight: [0, 99, true, 0.05, 2, "", "", "above 0"],
    door_bonus: [0, 99, true, 0.25, 2, "×", "", "above 0"],
    warm_pause_seconds: [20, 9999, false, 10, 0, "", " s", "20 and above"],
  };
  /** The bar: from, to, how many steps. */
  const SL: Record<Key, [number, number, number]> = {
    track_cooldown_floor: [0, 1, 20], track_cooldown_half_life: [0, 30, 30], artist_cooldown_floor: [0, 1, 20], artist_cooldown_half_life: [0, 30, 30],
    less_often: [0, 1, 20], more_often: [1, 3, 20], weight_floor: [0, 1, 20], weight_ceiling: [0, 10, 20], plays_reference: [0, 20, 20], plays_half_life: [0, 730, 20],
    top_weight: [0, 5, 20], liked_weight_cocoon: [0, 20, 20], liked_weight_open: [0, 20, 20], tail_weight: [0, 1, 20], universe_half_life: [0, 20, 20], regulars_pool: [0, 40, 20], far_known: [0, 1, 20], far_little: [0, 1, 20], far_hops: [1, 6, 5], new_days: [0, 90, 18], album_heard_share: [0, 1, 20], album_cooldown_floor: [0, 1, 20], album_cooldown_half_life: [0, 120, 24], album_liked_weight: [1, 5, 16], discover_weight_cocoon: [0, 2, 20], discover_weight_open: [0, 2, 20],
    patch_outside_cocoon: [0, 0.5, 10], patch_outside_open: [0, 0.5, 10], patch_outside_hops: [1, 4, 3],
    leap_floor_cocoon: [0, 1, 20], leap_floor_open: [0, 1, 20], leap_trust_cocoon: [0, 1, 20], leap_trust_open: [0, 1, 20], spotify_match_days: [0, 90, 18],
    door_weight: [0, 1, 20], door_bonus: [0, 5, 20], warm_pause_seconds: [0, 300, 15],
  };

  type Row = { label: string; keys: Key[]; help: string };
  type Section = { n: number; title: string; note: string; rows: Row[]; vec?: boolean; old?: boolean; fig?: "rest" | "taste" | "fam" | "leap" };
  const SECTIONS: Section[] = [
    { n: 1, title: "rest", note: "what you just heard steps back for a while", fig: "rest", rows: [
      { label: "How much a track is held back once played", keys: ["track_cooldown_floor"], help: "Right after it plays, a track keeps only this share of its chances to come up again. 0.1 means one chance in ten." },
      { label: "How fast a track comes back", keys: ["track_cooldown_half_life"], help: "After this many days, a track has won back half of what it lost." },
      { label: "How much an artist is held back once heard", keys: ["artist_cooldown_floor"], help: "Right after you hear an artist, they keep only this share of their chances to open a new branch." },
      { label: "How fast an artist comes back", keys: ["artist_cooldown_half_life"], help: "After this many days, an artist has won back half of what they lost." },
    ] },
    { n: 2, title: "taste", note: "what “more often” and “less often” do", fig: "taste", rows: [
      { label: "Strength of “less often”", keys: ["less_often"], help: "Each time you say “less often”, the artist's chances are multiplied by this. ×0.7 means 30% fewer." },
      { label: "Strength of “more often”", keys: ["more_often"], help: "" },
      { label: "How low an artist can sink", keys: ["weight_floor"], help: "However often you say “less often”, an artist never drops under this. Nobody vanishes for good." },
      { label: "How high an artist can climb", keys: ["weight_ceiling"], help: "However often you say “more often”, an artist never rises above this. Nobody takes over." },
    ] },
    { n: 3, title: "familiarity", note: "how well forkstify thinks you know an artist", fig: "fam", rows: [
      { label: "Plays it takes to half-know an artist", keys: ["plays_reference"], help: "After this many plays, forkstify considers you know an artist halfway. Later plays still count, less and less." },
      { label: "How fast old plays are forgotten", keys: ["plays_half_life"], help: "A play this many days old counts half as much as one from today. 182.5 days is six months." },
    ] },
    { n: 4, title: "the draw", note: "which of an artist's tracks get picked", rows: [
      { label: "An artist's top tracks", keys: ["top_weight"], help: "The reference: the two below are read against it." },
      { label: "Tracks you liked", keys: ["liked_weight_cocoon", "liked_weight_open"], help: "How many times more likely than a top. Two values: one for comfort 5 (cocoon), one for comfort 0 (exploration). In between, it slides from one to the other." },
      { label: "The rest of the discography", keys: ["tail_weight"], help: "The chances of any other track, the deep cuts. 0.25 means four times less likely than a top." },
    ] },
    { n: 5, title: "the journey", note: "how the branches read where you have been", rows: [
      { label: "How far back “stay in the universe” looks", keys: ["universe_half_life"], help: "That branch looks at the artists you just went through. One played this many artists ago counts half as much as the latest." },
      { label: "How many favourites “your regulars” picks from", keys: ["regulars_pool"], help: "That branch offers two artists, drawn among the ones you know best. A bigger group means more variety." },
      { label: "How often artists to discover come up", keys: ["discover_weight_cocoon", "discover_weight_open"], help: "Artists to discover are the cards you have neither added nor excluded, the shared catalog's new ones among them. Their chances are multiplied by this: ×1 like any other, ×0.5 half as often, ×0 never. Two values: comfort 5 (cocoon) and comfort 0 (exploration)." },
    ] },
    { n: 6, title: "the home|engine", note: "where the five doors look", rows: [
      { label: "From how familiar an artist counts as known well", keys: ["far_known"], help: "“Far from your habits” counts its links from the artists you know at least this well, from 0 (never heard) to 1 (your closest)." },
      { label: "Under how familiar an artist is little known", keys: ["far_little"], help: "“Far from your habits” only proposes artists you know less than this. 0.2 keeps the barely heard and the never played." },
      { label: "How many links away “far from your habits” looks", keys: ["far_hops"], help: "The door proposes an artist at most this many links from one you know well. 1 keeps only the ones tied straight to them." },
      { label: "How long an added artist stays new", keys: ["new_days"], help: "“New in my catalog” proposes the artists you added in the last this many days." },
    ] },
    { n: 7, title: "the journey by album", note: "a whole album, then three albums to choose from", rows: [
      { label: "How much of an album makes it listened", keys: ["album_heard_share"], help: "An album counts as listened to whole once this share of its tracks played to their end: 0.6 is six tracks of ten. Its listens make it more familiar, and step it back for a while." },
      { label: "What an album heard today keeps", keys: ["album_cooldown_floor"], help: "An album listened to today keeps this share of its chances at the next forks, then gets the rest back. 0 would hide it for a while; 1 would not step it back at all." },
      { label: "How fast an album heard comes back", keys: ["album_cooldown_half_life"], help: "After this many days, an album listened to whole has half of what it lost back." },
      { label: "How much more a liked album comes up", keys: ["album_liked_weight"], help: "A liked album's chances at the fork are multiplied by this. ×1 changes nothing." },
    ] },
    { n: 8, title: "listening to a patch", note: "a journey through a patch's artists, a few others mixed in", rows: [
      { label: "How often an artist from outside the patch comes in", keys: ["patch_outside_cocoon", "patch_outside_open"], help: "In every branch of a journey framed by a patch, each artist's place goes to one from outside it with this chance: 0.1 is one place in ten. Never more than half. Two values: comfort 5 (cocoon) and comfort 0 (exploration)." },
      { label: "How far from the patch it may be", keys: ["patch_outside_hops"], help: "An artist from outside is at most this many links from the patch artist just before it. 1 keeps only the ones tied straight to it." },
    ] },
    { n: 9, title: "the adventurous leap", note: "jumping to an artist no card links to", vec: true, fig: "leap", rows: [
      { label: "How alike two artists must sound for a leap", keys: ["leap_floor_cocoon", "leap_floor_open"], help: "forkstify scores how alike two artists sound, from 0 (nothing in common) to 1 (identical). Under this score it never leaps. Two values: comfort 5 and comfort 0." },
      { label: "How alike to leap with no genre in common", keys: ["leap_trust_cocoon", "leap_trust_open"], help: "Between the two scores, a leap is allowed only if the artists share a genre. Above this one, sounding alike is enough." },
    ] },
    { n: 10, title: "Spotify", note: "what is kept from Spotify, and for how long", rows: [
      { label: "How long a Spotify match is kept", keys: ["spotify_match_days"], help: "forkstify matches each artist's albums with Spotify, then does it again after this many days. Spotify's terms forbid keeping its content for good." },
    ] },
    { n: 11, title: "legacy", note: "under review · these may be withdrawn", old: true, rows: [
      { label: "Door weight", keys: ["door_weight"], help: "A door's weight on its own. Doors were withdrawn from the card format." },
      { label: "Door bonus", keys: ["door_bonus"], help: "What a door is multiplied by when the branch heads its way." },
      { label: "Warm-up pause", keys: ["warm_pause_seconds"], help: "The pause between two artists the background warm-up prepares. Sized for the old Web API." },
    ] },
  ];

  let view = $state<TuningView | null>(null);
  /** What the page shows: the file's numbers, changed here. */
  let vals = $state<Tuning | null>(null);
  let legacy = $state(false);
  let leapComfort = $state(3);
  let failed = $state<string | null>(null);

  async function load() {
    const r = await ask("Tuning");
    if (typeof r === "object" && "Tuning" in r) {
      view = r.Tuning;
      vals = { ...r.Tuning.file };
    }
  }
  onMount(() => { load(); leapComfort = comfort; });

  const round = (x: number, dec: number) => parseFloat(x.toFixed(dec));
  // French writes 0,1 where English writes 0.1
  const num = (x: number, dec: number) => { const s = String(parseFloat(x.toFixed(dec))); return lang.code === "fr" ? s.replace(".", ",") : s; };
  // the unit, " days", is a word of its own in the dictionary
  const show = (k: Key, x: number) => P[k][5] + num(x, P[k][4]) + (P[k][6] ? " " + t(P[k][6].trim()) : "");
  const lo = (k: Key) => (P[k][2] ? P[k][0] + P[k][3] : P[k][0]);
  const ok = (k: Key, x: number) =>
    Number.isFinite(x) && (k === "more_often" && x === 0 ? true : (P[k][2] ? x > P[k][0] : x >= P[k][0]) && x <= P[k][1]);

  const v = (k: Key) => vals![k];
  const one = (k: Key, x: number) => ({ [k]: x }) as Partial<Tuning>;
  const mirror = $derived(vals ? vals.more_often === 0 : true);
  const moreEff = $derived(vals ? (vals.more_often > 0 ? vals.more_often : 1 / vals.less_often) : 1);
  const crossed = $derived(vals ? vals.weight_floor > vals.weight_ceiling : false);
  const sane = $derived(vals ? !crossed && (Object.keys(P) as Key[]).every((k) => ok(k, vals![k])) : false);
  const nChanged = $derived(view && vals ? (Object.keys(P) as Key[]).filter((k) => vals![k] !== view!.defaults[k]).length : 0);
  /** Set here, not yet what the engine runs with. */
  const pending = $derived(view && vals ? (Object.keys(P) as Key[]).filter((k) => vals![k] !== view!.in_force[k]).length : 0);
  let applying = $state(false);
  let applied = $state(false);

  /** Set numbers on the page; nothing is written before "apply". */
  function put(changes: Partial<Tuning>) {
    if (!vals) return;
    vals = { ...vals, ...changes };
    failed = null;
    applied = false;
  }
  /** Write what changed to the file, and put the file in force (0051). */
  async function apply() {
    if (!vals || !view || !sane || !pending || applying) return;
    applying = true;
    const values: [string, number][] = (Object.keys(P) as Key[]).filter((k) => vals![k] !== view!.file[k]).map((k) => [k, vals![k]]);
    const done = await send({ SetTuning: { values } });
    if (done === "Refused") failed = "not applied: the file refused it";
    else applied = true;
    const r = await ask("Tuning");
    if (typeof r === "object" && "Tuning" in r) view = r.Tuning;
    applying = false;
  }
  /** Back to the numbers in force. */
  const discard = () => { if (view) { vals = { ...view.in_force }; failed = null; } };
  const resetAll = () => view && put({ ...view.defaults });

  function field(k: Key, tag: string) {
    const p = P[k], locked = k === "more_often" && mirror, x = locked ? moreEff : v(k);
    const [s0, s1, n] = SL[k], span = s1 - s0, frac = (x - s0) / span;
    const dseg = k === "more_often" ? -1 : Math.max(1, Math.round((view!.defaults[k] - s0) / span * n));
    const lit = Math.round(frac * n);
    const segs = Array.from({ length: n }, (_, i) => ({
      on: i + 1 <= lit || (i === 0 && frac > 0),
      def: dseg === i + 1,
      value: Math.max(lo(k), Math.min(p[1], round(s0 + (i + 1) / n * span, p[4]))),
    }));
    const atLo = locked || x <= lo(k) + 1e-9, atHi = locked || x >= p[1] - 1e-9;
    return { k, tag, segs, locked, text: locked ? "×" + num(moreEff, 2) : show(k, x), loText: show(k, s0), hiText: show(k, s1),
      dec: () => !atLo && put(one(k, Math.max(lo(k), round(x - p[3], 2)))), inc: () => !atHi && put(one(k, Math.min(p[1], round(x + p[3], 2)))), atLo, atHi };
  }
  function rowOf(r: Row) {
    const isMore = r.keys[0] === "more_often";
    const changed = r.keys.some((k) => v(k) !== view!.defaults[k]);
    const out = r.keys.find((k) => !ok(k, v(k)));
    const err = crossed && (r.keys[0] === "weight_floor" || r.keys[0] === "weight_ceiling")
      ? t("floor above ceiling: the lowest is higher than the highest") : out ? t("out of range: {range}", { range: t(P[out][7]) }) : "";
    const help = isMore
      ? (mirror ? t("Set as the exact opposite of “less often”: one “more often” cancels one “less often”.") : t("Each time you say “more often”, the artist's chances are multiplied by this."))
      : t(r.help);
    const defText = isMore ? t("the exact opposite") : r.keys.map((k) => show(k, view!.defaults[k])).join(` ${t("and")} `);
    const reset = () => put(Object.fromEntries(r.keys.map((k) => [k, view!.defaults[k]])) as Partial<Tuning>);
    return { ...r, help, isMore, changed, err, defText, reset, fields: r.keys.map((k, i) => field(k, r.keys.length === 2 ? (i === 0 ? t("cocoon · 5") : t("exploration · 0")) : "")) };
  }

  // --- the graphs, as in the mockup ---
  const f1 = (x: number) => x.toFixed(1);
  const curve = (fn: (x: number) => number, x0: number, x1: number, X: (x: number) => number, Y: (y: number) => number) => {
    let d = "";
    for (let i = 0; i <= 60; i++) { const x = x0 + (x1 - x0) * i / 60; d += (i ? "L" : "M") + f1(X(x)) + " " + f1(Y(fn(x))); }
    return d;
  };
  const X30 = (d: number) => 40 + d / 30 * 332, Y1 = (w: number) => 130 - w * 115;
  const cool = (fl: number, hl: number) => (t: number) => 1 - (1 - fl) * Math.pow(0.5, t / hl);
  const g1 = $derived(vals ? {
    track: curve(cool(vals.track_cooldown_floor, vals.track_cooldown_half_life), 0, 30, X30, Y1),
    artist: curve(cool(vals.artist_cooldown_floor, vals.artist_cooldown_half_life), 0, 30, X30, Y1),
  } : null);
  const g2 = $derived.by(() => {
    if (!vals) return null;
    const fl = vals.weight_floor, ce = vals.weight_ceiling, le = vals.less_often;
    const labels: { x: string; y: number; t: string }[] = [];
    let less = "", more = "", ends = "", one = "";
    if (!crossed && ce > fl) {
      const L = Math.log(ce / fl), X = (w: number) => 20 + Math.log(w / fl) / L * 340;
      const tick = (w: number, h: number) => "M" + f1(X(w)) + " " + (44 - h) + "V" + (44 + h);
      const add = (w: number, t: string, y: number, force = false) => {
        const x = X(w);
        if (force || labels.every((q) => q.y !== y || Math.abs(parseFloat(q.x) - x) > 34)) labels.push({ x: f1(x), y, t });
      };
      ends = tick(fl, 12) + tick(ce, 12); add(fl, t("floor {n}", { n: num(fl, 2) }), 74, true); add(ce, t("ceiling {n}", { n: num(ce, 2) }), 74, true);
      if (fl <= 1 && ce >= 1) { one = tick(1, 10); add(1, "×1", 24, true); }
      let w = le, n = 0;
      while (le < 1 && w > fl && n < 12) { less += tick(w, 6); add(w, "×" + num(w, 2), 24); w *= le; n++; }
      w = moreEff; n = 0;
      while (moreEff > 1 && w < ce && n < 12) { more += tick(w, 6); add(w, "×" + num(w, 2), 24); w *= moreEff; n++; }
    }
    return { less: less || "M0 0", more: more || "M0 0", ends: ends || "M0 0", one: one || "M0 0", labels: labels.slice(0, 14) };
  });
  const g3 = $derived.by(() => {
    if (!vals) return null;
    const ref = vals.plays_reference, phl = vals.plays_half_life, pmax = Math.max(20, ref * 4);
    const XP = (p: number) => 40 + p / pmax * 332, XD = (d: number) => 40 + d / 730 * 332, Y2 = (w: number) => 80 - w * 65;
    return {
      fam: curve((p) => p / (p + ref), 0, pmax, XP, Y1), mark: "M" + f1(XP(ref)) + " 130V" + f1(Y1(0.5)) + "H40", rx: f1(XP(ref)), rt: num(ref, 0), maxT: num(pmax, 0) + " " + t("plays"),
      fade: curve((d) => Math.pow(0.5, d / phl), 0, 730, XD, Y2), mark2: phl <= 730 ? "M" + f1(XD(phl)) + " 80V" + f1(Y2(0.5)) + "H40" : "M0 0",
    };
  });
  const mix = (a: number, b: number, c: number) => b + (a - b) * c / 5;
  const g4 = $derived.by(() => {
    if (!vals) return null;
    const top = vals.top_weight, liked = mix(vals.liked_weight_cocoon, vals.liked_weight_open, comfort), tail = vals.tail_weight, tot = top + liked + tail;
    return { w1: top / tot * 400, w2: liked / tot * 400, w3: tail / tot * 400, t2: num(liked / top, 2), t3: num(tail / top, 2) };
  });
  const c01 = (x: number) => Math.max(0, Math.min(1, x));
  const g6 = $derived.by(() => {
    if (!vals) return null;
    const lf = c01(mix(vals.leap_floor_cocoon, vals.leap_floor_open, leapComfort));
    const lt = Math.max(lf, c01(mix(vals.leap_trust_cocoon, vals.leap_trust_open, leapComfort)));
    const XR = (x: number) => 10 + x * 360;
    return { w0: lf * 360, x1: XR(lf), w1: (lt - lf) * 360, x2: XR(lt), w2: (1 - lt) * 360,
      ticks: "M" + f1(XR(lf)) + " 34V42M" + f1(XR(lt)) + " 34V42", t1: num(lf, 2), t2: num(lt, 2), y2: XR(lt) - XR(lf) < 36 ? 68 : 56 };
  });
</script>

<SettingsNav />
{#if !view || !vals}
  <p class="meta pad">{t("reading the numbers…")}</p>
{:else}
  <main>
    <div class="intro">
      <div class="col">
        <h1 class="sg-h1">{t("the engine, laid bare")}</h1>
        <p>{t("Every number forkstify uses to choose a track or build a branch. Each one says what it does in plain words. Click a bar to change it, or use − and + for a fine step; the small mark under a bar is the default.")} {t("They are the")} <span class="code">[tuning]</span> {t("section of")} <span class="code">config.toml</span>{t(": this page writes there, nothing else. Nothing moves until you press")} <b>{t("apply")}</b>{t(": then the file is written and the engine uses the new numbers at once, from the next draw.")}</p>
      </div>
      <div class="line">
        <div class="col right">
          <span class={nChanged ? "chg" : "meta"}>{nChanged ? plural(nChanged, "1 changed from the defaults", "{n} changed from the defaults") : t("all at their defaults")}</span>
        </div>
        <button class="sg-btn sg-btn-s" class:off={!nChanged} aria-disabled={!nChanged} onclick={() => nChanged && resetAll()}>{t("reset all to defaults")}</button>
      </div>
    </div>

    {#each SECTIONS as s}
      <section class="sec panel" class:vec={s.vec} class:old={s.old} aria-labelledby="sec-{s.n}">
        <div class="sec-h">
          <h2 id="sec-{s.n}" class="sg-title"><span class="num" aria-hidden="true">{s.n} ·</span> {t(s.title)}</h2>
          <span class="meta">{t(s.note)}</span>
          {#if s.old}
            <span class="grow"></span>
            <button class="sg-btn sg-btn-s sg-btn-quiet" aria-expanded={legacy} onclick={() => (legacy = !legacy)}>{legacy ? t("hide") : plural(s.rows.length, "show {n} setting", "show {n} settings")}</button>
          {/if}
        </div>
        {#if s.n === 4 && g4}
          <div class="mixbar">
            <div class="line between">
              <span class="b">{t("for 1 top, a draw weighs…")}</span>
              <span class="small meta">{t("liked is read at comfort {comfort}, the one set at the top of the window", { comfort })}</span>
            </div>
            <svg viewBox="0 0 400 14" preserveAspectRatio="none" class="svg" style="height: 14px"
              role="img" aria-label={t("for 1 top track, a liked track weighs {liked} and a discography track {tail}", { liked: g4.t2, tail: g4.t3 })}>
              <rect class="f-top" x="0" y="0" height="14" width={g4.w1}></rect>
              <rect class="f-liked" x={g4.w1} y="0" height="14" width={g4.w2}></rect>
              <rect class="f-tail" x={g4.w1 + g4.w2} y="0" height="14" width={g4.w3}></rect>
            </svg>
            <div class="cap">
              <span class="key"><span class="sw sq sw-top"></span>{t("top")} <span class="mono b">1</span></span>
              <span class="key"><span class="sw sq sw-liked"></span>{t("liked")} <span class="mono b">{g4.t2}</span></span>
              <span class="key"><span class="sw sq sw-tail"></span>{t("discography")} <span class="mono b">{g4.t3}</span></span>
            </div>
          </div>
        {/if}
        {#if !s.old || legacy}
          <div class="rows">
            {#each s.rows.map(rowOf) as r}
              <div class="tr" class:ch={r.changed && !r.err} class:er={!!r.err} class:auto={r.isMore && mirror}>
                <div class="col gap2">
                  <span class="sg-name b">{t(r.label)}</span>
                  <span>{r.help}</span>
                  <span class="small meta"><span class="code">{r.keys.join(" · ")}</span> · {t(P[r.keys[0]][7])}{#if r.changed} · <span class="chg">{t("changed")}</span> · <button class="lnk small" onclick={r.reset}>{t("back to {value}", { value: r.defText })}</button>{/if}</span>
                  {#if r.err}<span class="small err" role="alert">{r.err}</span>{/if}
                </div>
                <div class="col gap5">
                  {#each r.fields as f}
                    <div class="sl">
                      {#if f.tag}<span class="sl-tag">{f.tag}</span>{/if}
                      <div class="sl-bar" role="group" aria-label="{f.k} {f.text}">
                        {#each f.segs as g}
                          <button class="sl-s" class:on={g.on} class:def={g.def} tabindex="-1" aria-label="{f.k} {g.value}"
                            onclick={() => !f.locked && put(one(f.k, g.value))}></button>
                        {/each}
                      </div>
                      <div class="sl-ctl">
                        <button class="sg-ico sg-ico-s stp" class:off={f.atLo} aria-label={t("lower {key}", { key: f.k })} aria-disabled={f.atLo} onclick={f.dec}>−</button>
                        <span class="sl-v" role="status">{f.text}</span>
                        <button class="sg-ico sg-ico-s stp" class:off={f.atHi} aria-label={t("raise {key}", { key: f.k })} aria-disabled={f.atHi} onclick={f.inc}>+</button>
                      </div>
                      <div class="sl-ends" aria-hidden="true"><span>{f.loText}</span><span>{f.hiText}</span></div>
                    </div>
                  {/each}
                  {#if r.isMore}
                    <button role="checkbox" aria-checked={mirror} class="mir" class:mir-on={mirror}
                      onclick={() => put({ more_often: mirror ? round(1 / vals!.less_often, 2) : 0 })}>
                      <span class="chk" aria-hidden="true"><Icon name="check" size={14} /></span>{t("exact opposite of “less often”")}</button>
                  {/if}
                </div>
              </div>
            {/each}
          </div>
          <figure class="fig">
            {#if s.fig === "rest" && g1}
              <svg viewBox="0 0 380 160" class="svg" role="img" aria-label={t("after playing, a track restarts at {track} of its weight and an artist at {artist}, then both climb back to 1", { track: vals.track_cooldown_floor, artist: vals.artist_cooldown_floor })}>
                <path class="ax" d="M40 10V130H372"></path><path class="mk" d="M40 15H372"></path>
                <text class="gl" x="34" y="19" text-anchor="end">1</text><text class="gl" x="34" y="76" text-anchor="end">0.5</text><text class="gl" x="34" y="134" text-anchor="end">0</text>
                <text class="gl" x="40" y="146">{t("today")}</text><text class="gl" x="117" y="146" text-anchor="middle">7</text><text class="gl" x="194" y="146" text-anchor="middle">14</text>
                <text class="gl" x="271" y="146" text-anchor="middle">21</text><text class="gl" x="372" y="146" text-anchor="end">{t("30 days")}</text>
                <path class="c c-art" d={g1.artist}></path><path class="c c-trk" d={g1.track}></path>
              </svg>
              <figcaption class="cap">
                <span class="key"><span class="sw sw-trk"></span>{t("a track")}</span>
                <span class="key"><span class="sw sw-art"></span>{t("an artist")}</span>
                <span>{t("share of weight kept, day after day")}</span>
              </figcaption>
            {:else if s.fig === "taste" && g2}
              <svg viewBox="0 0 380 92" class="svg" role="img" aria-label={t("notches from the floor to the ceiling")}>
                <path class="ax" d="M20 44H360"></path>
                <path class="c c-less" d={g2.less}></path><path class="c c-more" d={g2.more}></path>
                <path class="c c-one" d={g2.one}></path><path class="c c-end" d={g2.ends}></path>
                {#each g2.labels as q}<text class="gl" x={q.x} y={q.y} text-anchor="middle">{q.t}</text>{/each}
              </svg>
              <figcaption class="cap"><span>{t("each “less often” moves an artist one notch left, each “more often” one notch right, between the floor and the ceiling")}</span></figcaption>
            {:else if s.fig === "fam" && g3}
              <svg viewBox="0 0 380 160" class="svg" role="img" aria-label={t("familiarity rises with plays and reaches one half at {n} plays", { n: g3.rt })}>
                <path class="ax" d="M40 10V130H372"></path>
                <text class="gl" x="34" y="19" text-anchor="end">1</text><text class="gl" x="34" y="76" text-anchor="end">0.5</text><text class="gl" x="34" y="134" text-anchor="end">0</text>
                <path class="mk" d={g3.mark}></path><path class="c c-art" d={g3.fam}></path>
                <text class="gl" x="40" y="146">0</text><text class="gl" x={g3.rx} y="146" text-anchor="middle">{g3.rt}</text><text class="gl" x="372" y="146" text-anchor="end">{g3.maxT}</text>
              </svg>
              <figcaption class="cap"><span>{t("familiarity, by number of plays still counted")}</span></figcaption>
              <svg viewBox="0 0 380 110" class="svg" style="margin-top: var(--space-6)" role="img" aria-label={t("a play counts for half after {n} days", { n: vals.plays_half_life })}>
                <path class="ax" d="M40 10V80H372"></path>
                <text class="gl" x="34" y="19" text-anchor="end">1</text><text class="gl" x="34" y="84" text-anchor="end">0</text>
                <path class="mk" d={g3.mark2}></path><path class="c c-trk" d={g3.fade}></path>
                <text class="gl" x="40" y="96">{t("today")}</text><text class="gl" x="206" y="96" text-anchor="middle">{t("1 year")}</text><text class="gl" x="372" y="96" text-anchor="end">{t("2 years")}</text>
              </svg>
              <figcaption class="cap"><span>{t("what one play still counts for, as it ages")}</span></figcaption>
            {:else if s.fig === "leap" && g6}
              <div class="line" role="group" aria-label={t("comfort used for the diagram")}>
                <span class="small meta">{t("at comfort")}</span>
                <div class="cells">
                  {#each COMFORT as word, n}
                    <button class="cz" class:fill={n <= leapComfort} class:cur={n === leapComfort} class:first={n === 0} class:last={n === 5}
                      aria-label={t("diagram at comfort {n}, {word}", { n, word: t(word) })} aria-pressed={n === leapComfort} onclick={() => (leapComfort = n)}>
                      <span class="bar" aria-hidden="true"></span><span class="n">{n}</span>
                    </button>
                  {/each}
                </div>
              </div>
              <svg viewBox="0 0 380 70" class="svg" style="margin-top: var(--space-5)" role="img"
                aria-label={t("at comfort {n}: no leap under {low}, leap if a genre is shared up to {high}, free leap above", { n: leapComfort, low: g6.t1, high: g6.t2 })}>
                <rect class="z0" x="10" y="14" height="18" width={g6.w0}></rect>
                <rect class="z1" x={g6.x1} y="14" height="18" width={g6.w1}></rect>
                <rect class="z2" x={g6.x2} y="14" height="18" width={g6.w2}></rect>
                <path class="ax" d="M10 38H370M10 34V42M370 34V42"></path><path class="c c-one" d={g6.ticks}></path>
                <text class="gl" x="10" y="56">0</text><text class="gl" x="370" y="56" text-anchor="end">1</text>
                <text class="gl gl-b" x={g6.x1} y="56" text-anchor="middle">{g6.t1}</text>
                <text class="gl gl-b" x={g6.x2} y={g6.y2} text-anchor="middle">{g6.t2}</text>
              </svg>
              <figcaption class="cap column">
                <span class="key"><span class="sw sq sw-z0"></span>{t("under {low} · no leap", { low: g6.t1 })}</span>
                <span class="key"><span class="sw sq sw-z1"></span>{t("{low} to {high} · leap if a genre is shared", { low: g6.t1, high: g6.t2 })}</span>
                <span class="key"><span class="sw sq sw-z2"></span>{t("above {high} · leap", { high: g6.t2 })}</span>
              </figcaption>
            {/if}
          </figure>
        {/if}
      </section>
    {/each}
    <div class="applybar">
      <span class="grow">
        {#if pending}<span class="chg">{plural(pending, "1 not applied yet", "{n} not applied yet")}</span> · <button class="lnk" onclick={discard}>{t("discard")}</button>
          {#if !sane}<span class="err"> · {t("fix the values in red to apply")}</span>{/if}
        {:else if applied}<span class="meta" role="status">{t("applied, in force now")}</span>
        {:else}<span class="meta">{t("the numbers on this page are those in force")}</span>{/if}
        {#if failed}<span class="err" role="alert"> · {t(failed)}</span>{/if}
      </span>
      <button class="sg-btn sg-btn-main apply" aria-busy={applying} class:off={!pending || !sane || applying} aria-disabled={!pending || !sane || applying} onclick={apply}>{t("apply")}</button>
    </div>
  </main>
{/if}

<style>
  .pad { padding: 24px 48px; margin: 0; }
  main { display: flex; flex-direction: column; gap: 20px; padding: 0 48px 48px; }
  .intro { display: flex; flex-wrap: wrap; align-items: flex-end; gap: 14px 24px; padding: 8px 0 8px; }
  .intro > .col { flex: 1 1 520px; gap: 12px; }
  p { margin: 0; max-width: 72ch; color: var(--ink); }
  .code { font-family: var(--font-mono); font-size: .9em; color: var(--ink); }
  .col { display: flex; flex-direction: column; min-width: 0; }
  .right { align-items: flex-end; }
  .gap2 { gap: 4px; }
  .gap5 { gap: 12px; }
  .line { display: flex; flex-wrap: wrap; align-items: center; gap: 10px 14px; }
  .between { justify-content: space-between; }
  .grow { flex-grow: 1; }
  .meta { color: var(--ink-quiet); }
  .b { color: var(--ink); }
  .chg { color: var(--role-yours); font-weight: 600; }
  .err { color: var(--role-danger); font-weight: 600; }
  /* apply: a glass bar held at the bottom */
  .applybar { position: sticky; bottom: 16px; display: flex; align-items: center; gap: 16px; padding: 14px 22px; border-radius: var(--radius-l);
    background: rgba(15, 18, 32, .88); border: 1px solid var(--line-strong); box-shadow: 0 20px 50px rgba(0, 0, 0, .5); backdrop-filter: blur(12px); }
  .applybar .grow { flex: 1; }
  .off, .off:hover { opacity: .4; cursor: not-allowed; }
  .lnk { color: var(--role-catalog); text-decoration: underline; text-underline-offset: 3px; }
  .lnk:hover { color: var(--ink); }

  /* a section: a glass panel, its settings as rows */
  .panel { padding: 28px; border-radius: var(--radius-l); background: var(--veil-1); border: 1px solid var(--line); }
  .sec { display: grid; grid-template-columns: minmax(0, 1fr); gap: 14px; align-items: start; }
  .sec-h { display: flex; flex-wrap: wrap; align-items: baseline; gap: 6px 14px; }
  .sec-h > .meta { font-size: var(--size-label); }
  h2 { margin: 0; }
  .num { color: var(--ink-quiet); }
  .vec .num, .vec h2 { color: var(--role-comfort); }
  .old { opacity: .8; }
  .mixbar { display: flex; flex-direction: column; gap: 12px; padding: 16px 20px; border-radius: var(--radius); background: var(--veil-1); border: 1px solid var(--line); }

  .tr { display: grid; grid-template-columns: minmax(0, 1fr) 440px; gap: 8px 40px; align-items: start; padding: 18px 0; }
  .tr + .tr { border-top: 1px solid var(--line); }
  .sl { display: grid; grid-template-columns: minmax(0, 1fr) auto; gap: 6px 12px; align-items: center; }
  .sl-tag { grid-column: 1 / -1; font-size: var(--size-label); color: var(--ink-quiet); }
  /* the bar: small rounded segments, the set ones violet, a dot under the default */
  .sl-bar { display: flex; gap: 3px; height: 22px; }
  .sl-s { position: relative; flex: 1 1 0; min-width: 0; height: 100%; padding: 0; border-radius: 3px;
    background: linear-gradient(var(--veil-3), var(--veil-3)) center / 100% 10px no-repeat; }
  .sl-s:hover { background-image: linear-gradient(var(--ink-quiet), var(--ink-quiet)); }
  .sl-s.on { background-image: linear-gradient(var(--role-branch), var(--role-branch)); }
  .sl-s.def::after { content: ""; position: absolute; left: calc(50% - 2px); bottom: -4px; width: 4px; height: 4px; border-radius: 50%; background: var(--ink-quiet); }
  .ch .sl-s.on { background-image: linear-gradient(var(--role-yours), var(--role-yours)); }
  .er .sl-s.on { background-image: linear-gradient(var(--role-danger), var(--role-danger)); }
  .vec .sl-s.on { background-image: linear-gradient(var(--role-comfort), var(--role-comfort)); }
  .auto { opacity: .55; }
  .auto .sl-s { cursor: default; }
  .sl-ctl { display: flex; align-items: center; gap: 2px; }
  .stp { font-size: 18px; color: var(--ink); }
  .sl-v { min-width: 84px; text-align: center; font-family: var(--font-mono); font-size: var(--size-meta); color: var(--ink); white-space: nowrap; }
  .ch .sl-v { color: var(--role-yours); }
  .er .sl-v { color: var(--role-danger); }
  .vec .sl-v { color: var(--role-comfort); }
  .sl-ends { display: flex; justify-content: space-between; padding-top: 6px; font-size: 11px; color: var(--ink-faint); }
  .mir { display: flex; align-items: center; gap: 10px; min-height: 32px; text-align: left; font-size: var(--size-meta); color: var(--ink); }
  .chk { flex: none; width: 20px; height: 20px; border-radius: 6px; border: 1.5px solid var(--ink-quiet);
    display: inline-flex; align-items: center; justify-content: center; color: transparent; }
  .mir-on .chk { background: var(--role-playing); border-color: var(--role-playing); color: var(--ink-on-light); }

  /* the drawings: thin axes, the curves in the roles' colours */
  .fig { margin: 0; display: flex; flex-direction: column; max-width: 440px; padding-top: 8px; }
  .svg { display: block; width: 100%; height: auto; overflow: visible; }
  .cap { display: flex; flex-wrap: wrap; gap: 6px 18px; margin-top: 8px; font-size: var(--size-label); color: var(--ink-quiet); }
  .mixbar .cap { margin: 0; }
  .cap.column { flex-direction: column; gap: 4px; }
  .key { display: inline-flex; align-items: center; gap: 8px; }
  .sw { flex: none; width: 22px; height: 3px; border-radius: 2px; background: var(--ink-faint); }
  .sw.sq { width: 12px; height: 12px; border-radius: 4px; }
  .sw-trk, .sw-top { background: var(--role-playing); }
  .sw-art { background: var(--role-catalog); }
  .sw-liked { background: var(--ink); }
  .sw-tail, .sw-z2 { background: var(--role-branch); }
  .sw-z0 { background: none; border: 1px dashed var(--ink-faint); }
  .sw-z1 { background: var(--role-branch-tint); }
  .ax { fill: none; stroke: var(--line-strong); stroke-width: 1; }
  .mk { fill: none; stroke: var(--line-strong); stroke-width: 1; stroke-dasharray: 3 3; }
  .gl { fill: var(--ink-quiet); font-family: var(--font-text); font-size: 11px; }
  .gl-b { fill: var(--role-branch); font-weight: 700; }
  .c { fill: none; stroke-width: 2.5; stroke-linecap: round; stroke-linejoin: round; }
  .c-trk { stroke: var(--role-playing); }
  .c-art { stroke: var(--role-catalog); }
  .c-less, .c-more { stroke: var(--ink-quiet); }
  .c-one { stroke: var(--ink); }
  .c-end { stroke: var(--role-yours); stroke-width: 3; }
  .f-top { fill: var(--role-playing); }
  .f-liked { fill: var(--ink); }
  .f-tail { fill: var(--role-branch); }
  .z0 { fill: none; stroke: var(--ink-faint); stroke-dasharray: 3 3; }
  .z1 { fill: var(--role-branch-tint); }
  .z2 { fill: var(--role-branch); }

  /* the comfort for the leap drawing: the dial's round stops */
  .cells { display: flex; gap: 4px; }
  .cz { display: inline-flex; align-items: center; justify-content: center; width: 26px; height: 26px; border-radius: 50%;
    border: 1px solid var(--line-strong); font-size: 11px; color: var(--ink-quiet); }
  .cz:hover { color: var(--ink); }
  .cz.fill { border-color: transparent; background: var(--role-comfort-tint); color: var(--role-comfort); }
  .cz.cur { background: var(--role-comfort); color: var(--ink-on-light); font-weight: 700; box-shadow: 0 0 0 4px var(--role-comfort-tint); }
  .bar { display: none; }

  @media (max-width: 1000px) { main { padding: 0 24px 24px; } .tr { grid-template-columns: minmax(0, 1fr); } }
</style>

// The cards of the library being made (0094): what the coverage's screen
// shows, kept here so that going back a step loses nothing.
import { send, setupCoverage, setupCover, setupIdentify, setupSetAside, setupToIdentify } from "./frontier";
import type { CoverageView } from "./bindings/CoverageView";
import type { Covered } from "./bindings/Covered";
import type { SetupProgress } from "./bindings/SetupProgress";
import type { ToIdentify } from "./bindings/ToIdentify";

type Phase = "idle" | "loading" | "ready" | "running" | "vectorizing" | "stopped" | "done" | "failed";
export type Mark = "made" | "now" | "wait" | "need" | "later";

export class Covering {
  cov = $state<CoverageView | null>(null);
  phase = $state<Phase>("idle");
  covered = $state<Covered | null>(null);
  why = $state<string | null>(null);
  /** The artists made, over every run since the screen opened. */
  made = $state<string[]>([]);
  /** This run's artists, in their order, and how many were tried. */
  queue = $state<string[]>([]);
  at = $state(0);
  /** This run's artists with no card. */
  missed = $state<string[]>([]);
  /** The core's list to identify by hand (0097). */
  list = $state<ToIdentify[]>([]);
  private open: boolean;
  private began = 0;
  private now = $state(0);

  /** `open`: the session runs behind (the settings' page). */
  constructor(open: boolean) {
    this.open = open;
  }

  working = $derived(this.phase === "running" || this.phase === "vectorizing");
  total = $derived(this.made.length + this.queue.length - this.madeNow());
  tried = $derived(this.made.length + this.missed.length);
  /** This run's artists to identify, those set aside last. */
  rows = $derived(this.list.filter((a) => this.missed.includes(a.name)));
  need = $derived(this.rows.filter((a) => !a.ignored && !a.mbid));
  waiting = $derived(this.queue.slice(this.at));

  private madeNow(): number {
    return this.at - this.missed.length;
  }

  /** Seconds left, once there is enough to tell. */
  left = $derived.by((): number | null => {
    const spent = (this.now - this.began) / 1000;
    if (this.phase !== "running" || this.at < 10 || spent < 2) return null;
    return (spent / this.at) * (this.queue.length - this.at);
  });

  mark(name: string): Mark {
    if (this.rows.some((a) => a.name === name)) return "need";
    if (this.missed.includes(name)) return "later";
    const i = this.queue.indexOf(name);
    if (i < 0 || i < this.at) return "made";
    return i === this.at && this.phase === "running" ? "now" : "wait";
  }

  async read(): Promise<void> {
    this.phase = "loading";
    this.why = null;
    try {
      this.take(await setupCoverage());
      this.phase = "ready";
    } catch (why) {
      this.phase = "failed";
      this.why = String(why);
    }
  }

  private take(cov: CoverageView) {
    this.cov = cov;
    this.queue = cov.missing;
    this.at = 0;
    this.missed = [];
  }

  async start(): Promise<void> {
    this.why = null;
    this.covered = null;
    this.phase = "running";
    try {
      // what is left now: a run stopped before made some of them
      this.take(await setupCoverage());
      this.began = this.now = Date.now();
      const c = await setupCover();
      this.covered = c;
      this.phase = c.stopped ? "stopped" : "done";
      // the session open behind reads the new cards
      if (this.open && c.made > 0) send("ReloadCatalog");
    } catch (why) {
      this.phase = "failed";
      this.why = String(why);
    }
    this.refresh();
  }

  hear(p: SetupProgress) {
    if (p === "Vectorizing") this.phase = "vectorizing";
    else if (typeof p === "object" && "Card" in p) {
      this.at = p.Card.done;
      this.now = Date.now();
      if (!p.Card.name) return;
      if (p.Card.failed) {
        this.missed.push(p.Card.name);
        if (p.Card.failed !== "Other") this.refresh();
      } else this.made.push(p.Card.name);
    }
  }

  refresh(): Promise<void> {
    return setupToIdentify().then((l) => {
      // one identified since, its card made by the session behind
      const named = this.list.filter((a) => a.mbid).map((a) => a.name);
      const born = this.missed.filter((n) => named.includes(n) && !l.some((a) => a.name === n));
      this.list = l;
      if (born.length) {
        this.missed = this.missed.filter((n) => !born.includes(n));
        this.made.push(...born);
      }
    }).catch(() => {});
  }

  async identify(name: string, musicbrainz: string, spotify: string | null): Promise<void> {
    if (this.open) await send({ Identify: { name, musicbrainz, spotify } });
    else await setupIdentify(name, musicbrainz, spotify);
    await this.refresh();
  }

  async setAside(name: string, aside: boolean): Promise<void> {
    if (this.open) await send({ SetAside: { name, aside } });
    else await setupSetAside(name, aside);
    await this.refresh();
  }
}

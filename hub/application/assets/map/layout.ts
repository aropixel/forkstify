// Where each artist sits on "my connections"' map: a force layout —
// what is tied pulls together, everything pushes apart, a light pull to
// the middle keeps the lone ones in sight. The places already known
// (saved, or moved by hand) stay put; only the new ones are placed.

export type Point = { x: number; y: number };

/** The distance two tied artists settle at, in the map's units. */
export const SPAN = 120;

/** Place what `known` does not hold, the rest pinned. Deterministic: the
 * same catalog gives the same map. */
export function layout(slugs: string[], ties: [string, string][], known: Map<string, Point>): Map<string, Point> {
  const n = slugs.length;
  const index = new Map(slugs.map((s, i) => [s, i]));
  const x = new Float64Array(n), y = new Float64Array(n);
  const pinned = new Uint8Array(n);
  const radius = SPAN * Math.sqrt(n) * 0.6;
  // a new artist starts beside one it is tied to and already placed, or
  // on a spiral, so nothing starts on top of another
  const near = new Map<string, string[]>();
  for (const [a, b] of ties) { (near.get(a) ?? near.set(a, []).get(a)!).push(b); (near.get(b) ?? near.set(b, []).get(b)!).push(a); }
  slugs.forEach((slug, i) => {
    const p = known.get(slug);
    if (p) { x[i] = p.x; y[i] = p.y; pinned[i] = 1; return; }
    const anchor = (near.get(slug) ?? []).map((o) => known.get(o)).find(Boolean);
    const angle = i * 2.399963, r = radius * Math.sqrt((i + 0.5) / n);
    x[i] = anchor ? anchor.x + Math.cos(angle) * SPAN : Math.cos(angle) * r;
    y[i] = anchor ? anchor.y + Math.sin(angle) * SPAN : Math.sin(angle) * r;
  });
  const free = n - pinned.reduce((s, v) => s + v, 0);
  if (free === 0) return new Map(slugs.map((s, i) => [s, { x: x[i], y: y[i] }]));
  const edges = ties.map(([a, b]) => [index.get(a), index.get(b)]).filter(([a, b]) => a !== undefined && b !== undefined && a !== b) as [number, number][];
  const dx = new Float64Array(n), dy = new Float64Array(n);
  const rounds = 300;
  for (let round = 0; round < rounds; round++) {
    const step = SPAN * 0.5 * (1 - round / rounds) + 1;
    dx.fill(0); dy.fill(0);
    for (let i = 0; i < n; i++) {
      for (let j = i + 1; j < n; j++) {
        let ex = x[i] - x[j], ey = y[i] - y[j];
        let d2 = ex * ex + ey * ey;
        if (d2 < 0.01) { ex = 0.1 * ((i % 3) - 1) + 0.05; ey = 0.1; d2 = 0.0125; }
        if (d2 > 16 * SPAN * SPAN) continue;
        const f = (SPAN * SPAN) / d2;
        dx[i] += ex * f; dy[i] += ey * f; dx[j] -= ex * f; dy[j] -= ey * f;
      }
    }
    for (const [a, b] of edges) {
      const ex = x[a] - x[b], ey = y[a] - y[b];
      const d = Math.sqrt(ex * ex + ey * ey) || 0.1;
      const f = d / SPAN;
      dx[a] -= ex * f; dy[a] -= ey * f; dx[b] += ex * f; dy[b] += ey * f;
    }
    for (let i = 0; i < n; i++) {
      if (pinned[i]) continue;
      dx[i] -= x[i] * 0.02; dy[i] -= y[i] * 0.02;
      const d = Math.sqrt(dx[i] * dx[i] + dy[i] * dy[i]);
      if (d > 0) { x[i] += (dx[i] / d) * Math.min(d, step); y[i] += (dy[i] / d) * Math.min(d, step); }
    }
  }
  return new Map(slugs.map((s, i) => [s, { x: x[i], y: y[i] }]));
}

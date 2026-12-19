// What stands in for a cover not known yet (Signal, "no cover yet"): the
// name's initials on one of six gradients, always the same for a name.
const TINTS = [
  "linear-gradient(135deg, #1E2A5A, #5B3FA8)",
  "linear-gradient(135deg, #0E3B3A, #2C7A6B)",
  "linear-gradient(135deg, #4A1F3D, #A8456B)",
  "linear-gradient(135deg, #3A2A12, #B07A2E)",
  "linear-gradient(135deg, #14324F, #3F7FC0)",
  "linear-gradient(135deg, #2A2D45, #555C86)",
];

/** Up to three initials: "Les Garçons Bouchers" → "LGB", "Air" → "A". */
export function initials(name: string): string {
  const words = name.replace(/^the\s+/i, "").split(/[\s\-–—&/]+/).filter((w) => /\p{L}|\p{N}/u.test(w));
  return words.slice(0, 3).map((w) => [...w.replace(/^[^\p{L}\p{N}]+/u, "")][0] ?? "").join("").toUpperCase() || "?";
}

export function tint(name: string): string {
  let h = 0;
  for (const c of name) h = (h * 31 + c.codePointAt(0)!) >>> 0;
  return TINTS[h % TINTS.length];
}

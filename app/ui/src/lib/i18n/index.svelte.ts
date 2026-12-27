// The app's words in the listener's language (0058). A sentence is keyed
// by its English, the original: `t("my catalog")`, `t("{n} artists", { n })`.
// One missing from a dictionary shows in English — never empty. The
// dictionaries live under `fr/`, one file per screen, put together here.
import { invoke } from "@tauri-apps/api/core";
import { fr } from "./fr";

export type Language = "en" | "fr";
/** Each language in its own words, to choose from. */
export const LANGUAGES: { code: Language; name: string }[] = [
  { code: "en", name: "English" },
  { code: "fr", name: "Français" },
];
const DICTIONARIES: Record<Language, Record<string, string>> = { en: {}, fr };

export const lang = $state<{ code: Language }>({ code: "en" });

/** The language this profile reads, from its config. */
export function loadLanguage(): Promise<void> {
  return invoke<string>("language").then((code) => {
    if (code === "fr" || code === "en") lang.code = code;
  }).catch(() => {});
}

/** Change it: written to the config, in force at once. */
export function setLanguage(code: Language): Promise<void> {
  return invoke<void>("set_language", { code }).then(() => {
    lang.code = code;
  });
}

/** One sentence, in the language in force; `{name}` holes filled from `vars`.
 * A key may carry a context after a bar — `t("close|strength")` — when one
 * English word says two things another language tells apart: the English
 * shown is what comes before the bar, and a dictionary without the
 * context falls back on the bare word. */
export function t(key: string, vars?: Record<string, string | number>): string {
  const bar = key.indexOf("|");
  const en = bar < 0 ? key : key.slice(0, bar);
  const words = DICTIONARIES[lang.code];
  const said = words[key] ?? words[en] ?? en;
  if (!vars) return said;
  return said.replace(/\{(\w+)\}/g, (hole, name) => (name in vars ? String(vars[name]) : hole));
}

/** The holes `plural` leaves, filled: `{title}`, `{count}` a number
 * written out, `{when}`… */
export function fill(said: string, vars: Record<string, string | number>): string {
  return said.replace(/\{(\w+)\}/g, (hole, name) => (name in vars ? String(vars[name]) : hole));
}

/** A count and its noun, singular or plural, in the language in force:
 * `plural(n, "{n} track", "{n} tracks")`. */
export function plural(n: number, one: string, many: string): string {
  // French puts 0 and 1 in the singular, English only 1
  const single = lang.code === "fr" ? n < 2 : n === 1;
  return t(single ? one : many, { n });
}

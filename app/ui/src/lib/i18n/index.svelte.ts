// The app's words in the listener's language (0058). A sentence is keyed
// by its English, the original: `t("my catalog")`, `t("{n} artists", { n })`.
// One missing from a dictionary shows in English — never empty. The
// dictionaries live under `fr/`, one file per screen, put together here.
import { invoke } from "@tauri-apps/api/core";
import { fr } from "./fr";

export type Language = "en" | "fr";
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

/** One sentence, in the language in force; `{name}` holes filled from `vars`. */
export function t(en: string, vars?: Record<string, string | number>): string {
  const said = DICTIONARIES[lang.code][en] ?? en;
  if (!vars) return said;
  return said.replace(/\{(\w+)\}/g, (hole, name) => (name in vars ? String(vars[name]) : hole));
}

/** A count and its noun, singular or plural, in the language in force:
 * `plural(n, "{n} track", "{n} tracks")`. */
export function plural(n: number, one: string, many: string): string {
  // French puts 0 and 1 in the singular, English only 1
  const single = lang.code === "fr" ? n < 2 : n === 1;
  return t(single ? one : many, { n });
}

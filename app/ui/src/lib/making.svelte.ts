// A patch being made from "my catalog" (0071): the artists ticked, and,
// when a patch made here is written again, which one — kept while one
// goes from the list to the review and back.
import type { Made } from "./bindings/Made";

export const making = $state<{ on: boolean; slugs: string[]; slug: string | null; made: Made | null }>({
  on: false,
  slugs: [],
  slug: null,
  made: null,
});

/** Start afresh, or from a patch made here (its artists and its words). */
export function startMaking(from?: { slug: string; slugs: string[]; made: Made }) {
  making.on = true;
  making.slugs = from ? [...from.slugs] : [];
  making.slug = from?.slug ?? null;
  making.made = from?.made ?? null;
}

export function stopMaking() {
  making.on = false;
  making.slugs = [];
  making.slug = null;
  making.made = null;
}

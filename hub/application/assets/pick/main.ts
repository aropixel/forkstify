// Picking from a catalog: the page gives the words and the data, the form posts the patch.
import { mount } from "svelte";
import Pick from "./Pick.svelte";

const target = document.getElementById("pick");
const data = document.getElementById("pick-data");
if (target && data) {
  mount(Pick, { target, props: { data: JSON.parse(data.textContent ?? "{}"), words: JSON.parse(target.dataset.words ?? "{}") } });
}

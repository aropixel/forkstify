// The profile's map: the page gives the words and the data, the component draws.
import { mount } from "svelte";
import ProfileMap from "./ProfileMap.svelte";

const target = document.getElementById("profile-map");
const data = document.getElementById("profile-map-data");
if (target && data) {
  mount(ProfileMap, { target, props: { data: JSON.parse(data.textContent ?? "{}"), words: JSON.parse(target.dataset.words ?? "{}") } });
}

import "./styles/tokens.css";
import "./styles/pieces.css";
import { mount } from "svelte";
import App from "./App.svelte";

export default mount(App, { target: document.getElementById("app")! });

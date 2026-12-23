import "@fontsource-variable/martian-mono/standard.css";
import { mount } from "svelte";
import App from "./App.svelte";
import { systemColor } from "./lib/system-color.svelte";
import { applyTheme, loadTheme } from "./lib/theme";
import "./styles/app.css";

const target = document.getElementById("app");
if (!target) throw new Error("index.html has no #app element");

applyTheme(loadTheme());
systemColor.start();
mount(App, { target });

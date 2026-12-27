import "@fontsource-variable/martian-mono/standard.css";
import { mount } from "svelte";
import App from "./App.svelte";
import { trackInputMethod } from "./lib/input-method";
import { systemColor } from "./lib/system-color.svelte";
import { applyTheme, loadTheme } from "./lib/theme";
import "./styles/app.css";

const target = document.getElementById("app");
if (!target) throw new Error("index.html has no #app element");

/** The web view's own menu (Reload, Inspect) is no part of the app. Text fields keep theirs, for paste. */
document.addEventListener("contextmenu", (event) => {
  const isTextField = event.target instanceof Element && event.target.closest("input, textarea");
  if (!isTextField) event.preventDefault();
});

trackInputMethod(document.documentElement);
applyTheme(loadTheme());
systemColor.start();
mount(App, { target });

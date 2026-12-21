import { tick } from "svelte";
import { parseRoute } from "./routes";

/** Follows the address, so the back button works, and returns to where each page was scrolled. */
export class Router {
  #hash = $state(location.hash);
  readonly route = $derived(parseRoute(this.#hash));
  readonly #scrollPositions = new Map<string, number>();

  /** Returns a function that stops listening. */
  start(): () => void {
    history.scrollRestoration = "manual";
    const follow = () => void this.#follow();
    const remember = () => this.#scrollPositions.set(this.#hash, scrollY);
    addEventListener("hashchange", follow);
    addEventListener("scroll", remember, { passive: true });
    return () => {
      removeEventListener("hashchange", follow);
      removeEventListener("scroll", remember);
    };
  }

  /** Changes the address of this page without adding a step for the back button. */
  replace(hash: string) {
    history.replaceState(null, "", hash);
    this.#hash = hash;
  }

  async #follow() {
    this.#hash = location.hash;
    const position = this.#scrollPositions.get(this.#hash) ?? 0;
    await tick();
    scrollTo(0, position);
  }
}

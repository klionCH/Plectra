import { tick } from "svelte";

let leaving: Promise<void> | undefined;

/**
 * Lets the back button close something that lies on top of the page, instead of leaving the page.
 * Call the returned function once it is closed.
 */
export function closeOnBack(close: () => void): () => void {
  let isOnTop = true;
  const follow = () => {
    isOnTop = false;
    close();
  };
  history.pushState(null, "", location.hash);
  addEventListener("popstate", follow, { once: true });
  return () => {
    removeEventListener("popstate", follow);
    if (!isOnTop) return;
    leaving = new Promise((resolve) =>
      addEventListener("popstate", () => resolve(), { once: true }),
    );
    history.back();
  };
}

/** Waits until the page itself is on top again. Changing the address before that would fail. */
export async function overlayClosed(): Promise<void> {
  await tick();
  await leaving;
}

const ACTIVITY = ["pointerdown", "keydown", "wheel", "touchstart"];

/**
 * Runs the action once nobody has used the app for a while, and again after the next such break.
 * Returns a function that stops watching.
 */
export function whenIdle(target: EventTarget, delayMs: number, action: () => void): () => void {
  let timer = setTimeout(action, delayMs);
  let place = "";

  function restart() {
    clearTimeout(timer);
    timer = setTimeout(action, delayMs);
  }

  /** Browsers also report a move when only the page moves under a resting pointer. */
  function followPointer(event: Event) {
    const { screenX, screenY } = event as PointerEvent;
    const current = `${screenX} ${screenY}`;
    if (current === place) return;
    place = current;
    restart();
  }

  const options = { capture: true, passive: true };
  for (const kind of ACTIVITY) target.addEventListener(kind, restart, options);
  target.addEventListener("pointermove", followPointer, options);
  return () => {
    clearTimeout(timer);
    for (const kind of ACTIVITY) target.removeEventListener(kind, restart, options);
    target.removeEventListener("pointermove", followPointer, options);
  };
}

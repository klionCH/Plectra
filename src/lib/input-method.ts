/**
 * Dialogs and the full player move focus when they open and close. Browsers then draw the focus
 * ring even after a click or touch. The page notes what was used last, so the ring shows only
 * for the keyboard.
 */
export function trackInputMethod(root: HTMLElement) {
  const usePointer = () => (root.dataset.input = "pointer");
  const useKeyboard = () => delete root.dataset.input;
  addEventListener("pointerdown", usePointer, { capture: true });
  addEventListener("keydown", useKeyboard, { capture: true });
}

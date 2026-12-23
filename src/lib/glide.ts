/** Fast at first, gently slowing down at the end. `progress` runs from 0 to 1. */
export function easeOut(progress: number): number {
  const clamped = Math.min(Math.max(progress, 0), 1);
  return 1 - (1 - clamped) ** 3;
}

/**
 * Scrolls `element` to `top` over `milliseconds`. Done here rather than with the browser's smooth
 * scrolling, which some web views skip or run at their own speed. Returns a function that stops it.
 */
export function glideTo(element: HTMLElement, top: number, milliseconds: number): () => void {
  const start = element.scrollTop;
  const distance = top - start;
  const startTime = performance.now();
  let frame = requestAnimationFrame(function step(now) {
    const progress = (now - startTime) / milliseconds;
    element.scrollTop = start + distance * easeOut(progress);
    if (progress < 1) frame = requestAnimationFrame(step);
  });
  return () => cancelAnimationFrame(frame);
}

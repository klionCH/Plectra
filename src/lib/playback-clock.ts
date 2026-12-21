/** Further apart than this, the audio has jumped and the display follows at once. */
const JUMP_SECONDS = 1;
/** How much of a small difference is corrected per frame. Low values keep the motion even. */
const CORRECTION = 0.05;

/**
 * The position to show in the next frame. Browsers report the audio position in uneven steps, so
 * the display runs at an even pace and only leans towards the reported position.
 */
export function nextPosition(shown: number, reported: number, secondsPassed: number): number {
  const expected = shown + secondsPassed;
  const difference = reported - expected;
  if (Math.abs(difference) > JUMP_SECONDS) return reported;
  return Math.max(shown, expected + difference * CORRECTION);
}

import { startBackgroundPlayback, stopBackgroundPlayback } from "./api";

/** Between two songs nothing plays for a moment. The app must not fall asleep then. */
const PAUSE_BEFORE_SLEEP_MS = 30_000;

let isActive = false;

/** Call this whenever playback starts or stops. Returns a function that cancels a planned stop. */
export function followPlayback(isPlaying: boolean): () => void {
  if (isPlaying && !isActive) run(startBackgroundPlayback, true);
  if (isPlaying || !isActive) return () => {};
  const timer = setTimeout(() => run(stopBackgroundPlayback, false), PAUSE_BEFORE_SLEEP_MS);
  return () => clearTimeout(timer);
}

/** Without it, music still plays while the app is open. */
function run(change: () => Promise<void>, activates: boolean) {
  isActive = activates;
  change().catch((error) => {
    isActive = false;
    console.warn("Background playback could not be changed", error);
  });
}

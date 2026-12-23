import type { Player } from "./player.svelte";
import { savePlayback } from "./resume";

/** Often enough to lose only a few seconds if the app is closed without warning. */
const SAVE_EVERY_MS = 5000;

/**
 * Saves the playback when the song, the queue or a mode changes, on pause, and every few seconds
 * while music plays. Returns a function that stops it.
 */
export function rememberPlayback(player: Player): () => void {
  const save = () => savePlayback(player.playback);
  const stopFollowing = $effect.root(() => {
    $effect(() => {
      void player.isPlaying;
      save();
    });
  });
  const timer = setInterval(() => {
    if (player.isPlaying) save();
  }, SAVE_EVERY_MS);
  window.addEventListener("pagehide", save);
  return () => {
    stopFollowing();
    clearInterval(timer);
    window.removeEventListener("pagehide", save);
  };
}

import type { Entry } from "./queue.ts";

/**
 * The next song starts loading this long before the current one ends, so it can start at once.
 * By then it is usually saved on the device already, so it is not downloaded twice.
 */
export const LOAD_AHEAD_SECONDS = 20;

/**
 * The song the second player should load now. Nothing if it is too early, if nothing follows, or if
 * the second player holds that song already.
 */
export function songToLoadAhead<Item>(
  following: Entry<Item> | undefined,
  loadedKey: number | null,
  secondsLeft: number,
): Entry<Item> | undefined {
  if (!following || following.key === loadedKey) return undefined;
  return secondsLeft <= LOAD_AHEAD_SECONDS ? following : undefined;
}

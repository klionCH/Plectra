import type { SyncReport } from "./api";

const RETRY_SECONDS = [15, 60, 300, 900];

/** Waits longer after every failure and gives up in the end. The next change starts again. */
export function retryDelayMs(failures: number): number | undefined {
  const seconds = RETRY_SECONDS[failures - 1];
  return seconds === undefined ? undefined : seconds * 1000;
}

/** Returns nothing if there is nothing the user needs to know. */
export function describeReport({ conflicts, refused }: SyncReport): string | undefined {
  const messages = [
    ...conflicts.map(
      ({ name, copy }) =>
        `“${name}” was also changed somewhere else. Your version is now called “${copy}”.`,
    ),
    ...refused.map(
      (name) => `Nextcloud didn’t accept “${name}”. It stays on this device. Try another name.`,
    ),
  ];
  return messages.length > 0 ? messages.join(" ") : undefined;
}

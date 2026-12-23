const STORAGE_KEY = "behavior";
/** The waits offered before the player opens by itself. */
export const IDLE_WAITS_SECONDS = [15, 30, 60, 120, 300, 600];
const SECONDS_PER_MINUTE = 60;

export type Behavior = {
  /** Shows the playing song in the full player after a while without input. */
  opensPlayerWhenIdle: boolean;
  idleSeconds: number;
};

export const DEFAULT_BEHAVIOR: Behavior = { opensPlayerWhenIdle: true, idleSeconds: 60 };

/** Anything unusable falls back to the default, one choice at a time. */
export function parseBehavior(saved: string | null): Behavior {
  const value = readJson(saved);
  const opens = value?.opensPlayerWhenIdle;
  const seconds = value?.idleSeconds;
  return {
    opensPlayerWhenIdle:
      typeof opens === "boolean" ? opens : DEFAULT_BEHAVIOR.opensPlayerWhenIdle,
    idleSeconds: IDLE_WAITS_SECONDS.includes(seconds as number)
      ? (seconds as number)
      : DEFAULT_BEHAVIOR.idleSeconds,
  };
}

function readJson(saved: string | null): Record<string, unknown> | undefined {
  try {
    const value: unknown = JSON.parse(saved ?? "null");
    return typeof value === "object" && value !== null ? (value as Record<string, unknown>) : undefined;
  } catch (error) {
    if (error instanceof SyntaxError) return undefined;
    throw error;
  }
}

export const loadBehavior = (): Behavior => parseBehavior(localStorage.getItem(STORAGE_KEY));

export const saveBehavior = (behavior: Behavior): void =>
  localStorage.setItem(STORAGE_KEY, JSON.stringify(behavior));

/** The next longer wait, or the same one at the end. */
export function longerWait(seconds: number): number {
  return IDLE_WAITS_SECONDS.find((wait) => wait > seconds) ?? seconds;
}

/** The next shorter wait, or the same one at the start. */
export function shorterWait(seconds: number): number {
  return IDLE_WAITS_SECONDS.findLast((wait) => wait < seconds) ?? seconds;
}

/** "15 s", "1 min" or "5 min". */
export function describeWait(seconds: number): string {
  if (seconds < SECONDS_PER_MINUTE) return `${seconds} s`;
  return `${seconds / SECONDS_PER_MINUTE} min`;
}

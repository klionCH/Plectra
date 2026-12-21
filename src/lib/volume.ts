const STORAGE_KEY = "volume";
const DEFAULT_POSITION = 0.8;

/** Ears hear loudness unevenly. Squaring makes every step of the control sound equally large. */
export const loudness = (position: number): number => position ** 2;

/** Falls back to the default if nothing usable was saved. */
export function parsePosition(saved: string | null): number {
  const position = Number.parseFloat(saved ?? "");
  return position >= 0 && position <= 1 ? position : DEFAULT_POSITION;
}

export const loadVolume = (): number => parsePosition(localStorage.getItem(STORAGE_KEY));

export const saveVolume = (position: number): void =>
  localStorage.setItem(STORAGE_KEY, String(position));

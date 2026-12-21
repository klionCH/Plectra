/** `hue` is an angle on the color wheel, `intensity` runs from 0 for grey to 1. */
export type Theme = { hue: number; intensity: number };

export const MAX_HUE = 360;
export const PRESETS = [
  { name: "Green", hue: 142, intensity: 1 },
  { name: "Violet", hue: 300, intensity: 1 },
  { name: "Blue", hue: 250, intensity: 1 },
  { name: "Red", hue: 25, intensity: 1 },
];

const STORAGE_KEY = "theme";
const DEFAULT: Theme = { hue: PRESETS[0].hue, intensity: PRESETS[0].intensity };

/**
 * Screens can show some colors brighter and stronger than others. In between, the values are
 * blended. All of them are light enough to be read on the dark background.
 */
const ACCENTS = [
  { hue: 0, lightness: 0.72, chroma: 0.18 },
  { hue: 25, lightness: 0.7, chroma: 0.185 },
  { hue: 40, lightness: 0.74, chroma: 0.155 },
  { hue: 60, lightness: 0.78, chroma: 0.15 },
  { hue: 100, lightness: 0.88, chroma: 0.17 },
  { hue: 142, lightness: 0.87, chroma: 0.2 },
  { hue: 195, lightness: 0.86, chroma: 0.13 },
  { hue: 250, lightness: 0.74, chroma: 0.13 },
  { hue: 275, lightness: 0.72, chroma: 0.14 },
  { hue: 300, lightness: 0.72, chroma: 0.17 },
  { hue: 340, lightness: 0.75, chroma: 0.18 },
  { hue: MAX_HUE, lightness: 0.72, chroma: 0.18 },
];

export function accentOf({ hue, intensity }: Theme): { lightness: number; chroma: number } {
  const after = Math.max(ACCENTS.findIndex((accent) => accent.hue >= hue), 1);
  const [from, to] = [ACCENTS[after - 1], ACCENTS[after]];
  const share = (hue - from.hue) / (to.hue - from.hue);
  const blend = (start: number, end: number) => start + (end - start) * share;
  return {
    lightness: blend(from.lightness, to.lightness),
    chroma: blend(from.chroma, to.chroma) * intensity,
  };
}

export function accentColor(theme: Theme): string {
  const { lightness, chroma } = accentOf(theme);
  return `oklch(${lightness} ${chroma} ${theme.hue})`;
}

export const isSameTheme = (a: Theme, b: Theme): boolean =>
  a.hue === b.hue && a.intensity === b.intensity;

/** Falls back to green if nothing usable was saved. */
export function parseTheme(saved: string | null): Theme {
  const [hue, intensity] = (saved ?? "").split(" ").map(Number.parseFloat);
  const isUsable = hue >= 0 && hue <= MAX_HUE && intensity >= 0 && intensity <= 1;
  return isUsable ? { hue, intensity } : DEFAULT;
}

export const loadTheme = (): Theme => parseTheme(localStorage.getItem(STORAGE_KEY));

export const saveTheme = ({ hue, intensity }: Theme): void =>
  localStorage.setItem(STORAGE_KEY, `${hue} ${intensity}`);

/** Every other color in tokens.css follows from these. */
export function applyTheme(theme: Theme) {
  const { style } = document.documentElement;
  style.setProperty("--hue", String(theme.hue));
  style.setProperty("--tint", String(theme.intensity));
  style.setProperty("--color-accent", accentColor(theme));
}

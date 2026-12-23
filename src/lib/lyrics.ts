import type { TimedLine } from "./api";

/** The line being sung at `seconds`, or -1 before the first one. */
export function currentLineIndex(lines: readonly TimedLine[], seconds: number): number {
  return lines.findLastIndex((line) => line.seconds <= seconds);
}

export type NearbyLines = { previous: string; current: string; next: string };

/** The lines around `index`. Before the first line, only the next one is known. */
export function nearbyLines(lines: readonly TimedLine[], index: number): NearbyLines {
  const textAt = (position: number) => lines[position]?.text ?? "";
  return { previous: textAt(index - 1), current: textAt(index), next: textAt(index + 1) };
}

import type { TimedLine } from "./api";

/** The line being sung at `seconds`, or -1 before the first one. */
export function currentLineIndex(lines: readonly TimedLine[], seconds: number): number {
  return lines.findLastIndex((line) => line.seconds <= seconds);
}

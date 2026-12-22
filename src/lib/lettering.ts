/**
 * Large letters drawn with small characters, like a terminal picture. A mask gives the shape:
 * `#` is inside a letter, `+` is its soft edge and a space is empty. The letters are filled with
 * characters that look like code but form no words.
 */

export type LetteringPart = "core" | "edge" | "empty";

/** Neighbouring characters of the same part, so a line needs only a few elements. */
export type LetteringRun = { part: LetteringPart; text: string };

const FILL_CHARACTERS = "abcdefghijklmnopqrstuvwxyz0123456789=/$.:-_[]'\"@~{}";
const PARTS: Record<string, LetteringPart> = { "#": "core", "+": "edge" };

/** Fills the mask, row by row. The same mask and seed always give the same picture. */
export function fillLettering(mask: string[], seed: number): LetteringRun[][] {
  const nextCharacter = randomCharacters(seed);
  return mask.map((line) =>
    joinRuns(
      [...line].map((cell) => {
        const part = PARTS[cell] ?? "empty";
        return { part, text: part === "empty" ? " " : nextCharacter() };
      }),
    ),
  );
}

function joinRuns(cells: LetteringRun[]): LetteringRun[] {
  const runs: LetteringRun[] = [];
  for (const cell of cells) {
    const last = runs.at(-1);
    if (last?.part === cell.part) last.text += cell.text;
    else runs.push({ ...cell });
  }
  return runs;
}

/** A small seeded generator (mulberry32), so the picture never changes between visits. */
function randomCharacters(seed: number): () => string {
  let state = seed >>> 0;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let value = state;
    value = Math.imul(value ^ (value >>> 15), value | 1);
    value ^= value + Math.imul(value ^ (value >>> 7), value | 61);
    const random = ((value ^ (value >>> 14)) >>> 0) / 2 ** 32;
    return FILL_CHARACTERS[Math.floor(random * FILL_CHARACTERS.length)];
  };
}

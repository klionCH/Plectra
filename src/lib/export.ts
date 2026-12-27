/** What the user sees after a playlist was saved for the HiBy R1. */
export function describeExport(name: string, missing: number): string {
  if (missing === 0) return `Saved “${name}” for the HiBy R1`;
  const songs = missing === 1 ? "1 song that isn’t" : `${missing} songs that aren’t`;
  return `Saved “${name}” for the HiBy R1, without ${songs} in your library`;
}

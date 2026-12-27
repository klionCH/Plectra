import type { Playlist, PlaylistEntry } from "./api";

/** A playlist counts as chosen when it already holds every one of the songs. */
export function holdsAll(playlist: Playlist, songs: readonly number[]): boolean {
  const held = new Set(playlist.entries.map((entry) => entry.songId));
  return songs.length > 0 && songs.every((song) => held.has(song));
}

export const chosenAtStart = (playlists: readonly Playlist[], songs: readonly number[]) =>
  new Set(playlists.filter((playlist) => holdsAll(playlist, songs)).map(({ file }) => file));

export type ChoiceChanges = { addTo: string[]; removeFrom: string[] };

/** What saving changes, in the order of the playlists. */
export function choiceChanges(
  playlists: readonly Playlist[],
  before: ReadonlySet<string>,
  after: ReadonlySet<string>,
): ChoiceChanges {
  const files = playlists.map((playlist) => playlist.file);
  return {
    addTo: files.filter((file) => after.has(file) && !before.has(file)),
    removeFrom: files.filter((file) => before.has(file) && !after.has(file)),
  };
}

export const withoutSongs = (entries: readonly PlaylistEntry[], songs: readonly number[]) =>
  entries.filter((entry) => entry.songId === null || !songs.includes(entry.songId));

/** The notice after saving. Empty when nothing changed. */
export function describeChoice({ addTo, removeFrom }: ChoiceChanges, nameOf: (file: string) => string) {
  if (addTo.length === 1 && removeFrom.length === 0) return `Added to “${nameOf(addTo[0])}”`;
  if (addTo.length === 0 && removeFrom.length === 1) return `Removed from “${nameOf(removeFrom[0])}”`;
  if (addTo.length + removeFrom.length === 0) return "";
  return "Playlists changed";
}

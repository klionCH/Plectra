import type { PlaylistEntry, Song } from "./api";
import { artistName } from "./artists.ts";

export type EntryText = { title: string; artist: string; isMissing: boolean };

/** A missing song is still described by what the playlist file says about it. */
export function describe(entry: PlaylistEntry, song: Song | undefined): EntryText {
  if (song) return { title: song.title, artist: artistName(song), isMissing: false };
  const fileName = entry.location.split(/[/\\]/).at(-1) ?? entry.location;
  return { title: entry.label ?? fileName, artist: "Missing", isMissing: true };
}

export function moved<Item>(items: readonly Item[], item: Item, place: number): Item[] {
  const from = items.indexOf(item);
  if (from < 0) return [...items];
  return items.toSpliced(from, 1).toSpliced(place, 0, item);
}

export const songCount = (count: number): string => (count === 1 ? "1 song" : `${count} songs`);

/**
 * The albums whose covers make up a playlist's picture. One album fills it alone; otherwise four
 * squares, with two albums placed crosswise and three repeating the first.
 */
export function mosaicAlbums(albums: readonly number[]): number[] {
  const distinct = [...new Set(albums)];
  if (distinct.length < 2) return distinct;
  if (distinct.length === 2) return [distinct[0], distinct[1], distinct[1], distinct[0]];
  return [...distinct, distinct[0]].slice(0, 4);
}

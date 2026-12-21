import type { Album } from "./api";

export type Artist = { name: string; albums: Album[] };

export const artistName = (item: { artist: string | null }): string =>
  item.artist ?? "Unknown artist";

/** Keeps the order of the albums. */
export function groupByArtist(albums: readonly Album[]): Artist[] {
  const artists = Map.groupBy(albums, (album) => artistName(album).toLowerCase());
  return [...artists.values()].map((own) => ({ name: artistName(own[0]), albums: own }));
}

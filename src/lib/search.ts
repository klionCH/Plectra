import type { Album, Song } from "./api";
import { artistName, groupByArtist, type Artist } from "./artists.ts";

const MAX_ARTISTS = 6;
const MAX_ALBUMS = 12;
const MAX_SONGS = 100;

export type Results = { artists: Artist[]; albums: Album[]; songs: Song[] };

/** The library with everything searchable already simplified, so typing stays fast. */
export type SearchIndex = {
  artists: Indexed<Artist>[];
  albums: Indexed<Album>[];
  songs: Indexed<Song>[];
};

type Indexed<Item> = { item: Item; title: string; text: string };

const COMBINING_MARKS = /\p{Mn}/gu;

/** Makes "Größe" and "grosse", or "Beyoncé" and "beyonce", the same. */
export const simplify = (text: string): string =>
  text.normalize("NFD").replace(COMBINING_MARKS, "").toLowerCase().replaceAll("ß", "ss");

export function buildIndex(albums: readonly Album[], songs: readonly Song[]): SearchIndex {
  const albumTitles = new Map(albums.map((album) => [album.id, album.title]));
  const index = <Item>(item: Item, title: string, ...details: string[]): Indexed<Item> => ({
    item,
    title: simplify(title),
    text: simplify([title, ...details].join(" ")),
  });
  return {
    artists: groupByArtist(albums).map((artist) => index(artist, artist.name)),
    albums: albums.map((album) => index(album, album.title, artistName(album))),
    songs: songs.map((song) =>
      index(song, song.title, artistName(song), albumTitles.get(song.albumId) ?? ""),
    ),
  };
}

/** Every word has to appear somewhere, so "käfer straße" finds the album by that artist. */
export function search(index: SearchIndex, query: string): Results {
  const words = simplify(query).split(/\s+/).filter(Boolean);
  return {
    artists: find(index.artists, words, MAX_ARTISTS),
    albums: find(index.albums, words, MAX_ALBUMS),
    songs: find(index.songs, words, MAX_SONGS),
  };
}

function find<Item>(entries: Indexed<Item>[], words: string[], limit: number): Item[] {
  if (words.length === 0) return [];
  const phrase = words.join(" ");
  // Lower comes first: titles starting with the search, titles containing it, everything else.
  const rank = ({ title }: Indexed<Item>) =>
    title.startsWith(phrase) ? 0 : title.includes(phrase) ? 1 : 2;
  return entries
    .filter(({ text }) => words.every((word) => text.includes(word)))
    .map((entry) => ({ entry, rank: rank(entry) }))
    .sort((a, b) => a.rank - b.rank)
    .slice(0, limit)
    .map(({ entry }) => entry.item);
}

import assert from "node:assert/strict";
import { test } from "node:test";
import { buildIndex, search } from "./search.ts";

const albums = [
  { id: 1, title: "Straße", artist: "Käfer" },
  { id: 2, title: "Night Bus", artist: "Beyoncé" },
];
const song = (id: number, albumId: number, title: string, artist: string) => ({
  id,
  albumId,
  title,
  artist,
  track: null,
  seconds: null,
});
const songs = [
  song(1, 1, "Am Bus", "Käfer"),
  song(3, 1, "Größer 100% 🎵", "Käfer"),
  song(2, 2, "Bus 9", "Beyoncé"),
];
const find = (query: string) => search(buildIndex(albums, songs), query);
const songTitles = (query: string) => find(query).songs.map((found) => found.title);

test("accents do not matter", () => {
  assert.deepEqual(find("beyonce").artists.map((artist) => artist.name), ["Beyoncé"]);
});

test("ß is found as ss", () => {
  assert.deepEqual(find("strasse").albums.map((album) => album.title), ["Straße"]);
});

test("words may come from title, artist and album", () => {
  assert.deepEqual(songTitles("strasse kafer bus"), ["Am Bus"]);
});

test("titles starting with the search come first", () => {
  assert.deepEqual(songTitles("bus"), ["Bus 9", "Am Bus"]);
});

test("symbols and emoji are found", () => {
  assert.deepEqual(songTitles("100% 🎵"), ["Größer 100% 🎵"]);
});

test("blank search finds nothing", () => {
  assert.deepEqual(find("   "), { artists: [], albums: [], songs: [] });
});

import assert from "node:assert/strict";
import { test } from "node:test";
import { nowPlaying, positionWithin } from "./now-playing.ts";

const song = { id: 7, albumId: 3, title: "Ärger # 100% 🎸", artist: null, track: 1, seconds: 200 };
const album = { id: 3, title: "Straße", artist: null };

test("names the song as the library does", () => {
  assert.equal(nowPlaying(song, album, 200, "cover").title, "Ärger # 100% 🎸");
});

test("an unknown artist is named like in the library", () => {
  assert.equal(nowPlaying(song, album, 200, "cover").artist, "Unknown artist");
});

test("names the album", () => {
  assert.equal(nowPlaying(song, album, 200, "cover").album, "Straße");
});

test("a song without an album gets an empty album name", () => {
  assert.equal(nowPlaying(song, undefined, 200, "cover").album, "");
});

test("a position inside the song stays", () => {
  assert.equal(positionWithin({ seconds: 42.5, isMoving: true }, 200), 42.5);
});

test("a position after the end becomes the end", () => {
  assert.equal(positionWithin({ seconds: 201, isMoving: true }, 200), 200);
});

test("a song of unknown length stays at its start", () => {
  assert.equal(positionWithin({ seconds: 12, isMoving: true }, 0), 0);
});

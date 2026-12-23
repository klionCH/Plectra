import assert from "node:assert/strict";
import { test } from "node:test";
import { describe, mosaicAlbums, moved } from "./playlist-entries.ts";

const entry = (label: string | null) => ({
  location: "..\\Music\\Käfer\\01 - Bus.flac",
  label,
  seconds: null,
  comments: [],
  songId: null,
});

test("a missing song is named by its label", () => {
  assert.equal(describe(entry("Käfer - Bus"), undefined).title, "Käfer - Bus");
});

test("a missing song without a label is named by its file", () => {
  assert.equal(describe(entry(null), undefined).title, "01 - Bus.flac");
});

test("an entry can move up", () => {
  assert.deepEqual(moved(["a", "b", "c"], "c", 0), ["c", "a", "b"]);
});

test("an entry can move down", () => {
  assert.deepEqual(moved(["a", "b", "c"], "a", 1), ["b", "a", "c"]);
});

test("a playlist from one album shows its cover alone", () => {
  assert.deepEqual(mosaicAlbums([7, 7, 7]), [7]);
});

test("two albums are placed crosswise", () => {
  assert.deepEqual(mosaicAlbums([7, 8, 7]), [7, 8, 8, 7]);
});

test("three albums repeat the first", () => {
  assert.deepEqual(mosaicAlbums([7, 8, 9]), [7, 8, 9, 7]);
});

test("more than four albums show the first four", () => {
  assert.deepEqual(mosaicAlbums([7, 8, 9, 10, 11]), [7, 8, 9, 10]);
});

test("an empty playlist has no covers", () => {
  assert.deepEqual(mosaicAlbums([]), []);
});

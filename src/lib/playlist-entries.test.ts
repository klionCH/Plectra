import assert from "node:assert/strict";
import { test } from "node:test";
import { describe, moved } from "./playlist-entries.ts";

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

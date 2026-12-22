import assert from "node:assert/strict";
import { test } from "node:test";
import {
  albumLink,
  artistLink,
  parseRoute,
  playlistLink,
  searchLink,
  settingsLink,
} from "./routes.ts";

test("an empty address shows the albums", () => {
  assert.deepEqual(parseRoute(""), { page: "albums" });
});

test("an album link leads to the album", () => {
  assert.deepEqual(parseRoute(albumLink(12)), { page: "album", id: 12 });
});

test("unusual artist names survive the address", () => {
  const name = "AC/DC & Söhne #1 100% 🎵";
  assert.deepEqual(parseRoute(artistLink(name)), { page: "artist", name });
});

test("a search survives the address", () => {
  const query = "100% / größe #1";
  assert.deepEqual(parseRoute(searchLink(query)), { page: "search", query });
});

test("an empty search is a search", () => {
  assert.deepEqual(parseRoute(searchLink("")), { page: "search", query: "" });
});

test("a playlist with an unusual name survives the address", () => {
  const file = "50% / größe #1 🎵.m3u8";
  assert.deepEqual(parseRoute(playlistLink(file)), { page: "playlist", file });
});

test("a settings link leads to its section", () => {
  assert.deepEqual(parseRoute(settingsLink("shortcuts")), { page: "settings", section: "shortcuts" });
});

test("an unknown settings section shows the list of sections", () => {
  assert.deepEqual(parseRoute("#/settings/nonsense"), { page: "settings" });
});

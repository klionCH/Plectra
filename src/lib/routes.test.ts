import assert from "node:assert/strict";
import { test } from "node:test";
import { albumLink, artistLink, parseRoute } from "./routes.ts";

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

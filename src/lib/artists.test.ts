import assert from "node:assert/strict";
import { test } from "node:test";
import { groupByArtist } from "./artists.ts";

const album = (id: number, artist: string | null) => ({ id, title: `Album ${id}`, artist });

test("albums of one artist are grouped despite different spelling", () => {
  const artists = groupByArtist([album(1, "Käfer"), album(2, "käfer")]);
  assert.deepEqual(artists.map((artist) => artist.albums.length), [2]);
});

test("albums without an artist are grouped as unknown", () => {
  assert.equal(groupByArtist([album(1, null)])[0].name, "Unknown artist");
});

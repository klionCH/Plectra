import assert from "node:assert/strict";
import { test } from "node:test";
import { LOAD_AHEAD_SECONDS, songToLoadAhead } from "./load-ahead.ts";

const following = { key: 4, item: "Sørens Ünterwegs #1 100%" };

test("the next song loads shortly before the current one ends", () => {
  assert.equal(songToLoadAhead(following, null, LOAD_AHEAD_SECONDS), following);
});

test("the next song does not load while the current one has long to go", () => {
  assert.equal(songToLoadAhead(following, null, LOAD_AHEAD_SECONDS + 1), undefined);
});

test("a song that is loaded already is not loaded again", () => {
  assert.equal(songToLoadAhead(following, 4, 0), undefined);
});

test("another song next replaces the loaded one", () => {
  assert.equal(songToLoadAhead(following, 3, 0), following);
});

test("nothing loads after the last song", () => {
  assert.equal(songToLoadAhead(undefined, null, 0), undefined);
});

test("a song of unknown length loads its follower at once", () => {
  assert.equal(songToLoadAhead(following, null, Number.NEGATIVE_INFINITY), following);
});

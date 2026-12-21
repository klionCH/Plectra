import assert from "node:assert/strict";
import { test } from "node:test";
import { nextPosition } from "./playback-clock.ts";

test("moves on although the reported position stands still", () => {
  assert.ok(nextPosition(10, 10, 0.016) > 10);
});

test("never moves backwards for a small difference", () => {
  assert.equal(nextPosition(10, 9.5, 0.001), 10);
});

test("follows a jump at once", () => {
  assert.equal(nextPosition(10, 60, 0.016), 60);
});

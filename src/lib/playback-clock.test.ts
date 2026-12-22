import assert from "node:assert/strict";
import { test } from "node:test";
import { jumpTarget, nextPosition } from "./playback-clock.ts";

test("moves on although the reported position stands still", () => {
  assert.ok(nextPosition(10, 10, 0.016) > 10);
});

test("never moves backwards for a small difference", () => {
  assert.equal(nextPosition(10, 9.5, 0.001), 10);
});

test("follows a jump at once", () => {
  assert.equal(nextPosition(10, 60, 0.016), 60);
});

test("a jump moves the position by its step", () => {
  assert.equal(jumpTarget(30, 10, 200), 40);
});

test("a jump back stops at the start", () => {
  assert.equal(jumpTarget(4, -10, 200), 0);
});

test("a jump forward stops at the end of the song", () => {
  assert.equal(jumpTarget(195, 10, 200), 200);
});

test("a jump in a song of unknown length has no end", () => {
  assert.equal(jumpTarget(195, 10, 0), 205);
});

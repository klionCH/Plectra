import assert from "node:assert/strict";
import { test } from "node:test";
import { loudness, parsePosition } from "./volume.ts";

test("half way sounds a quarter as loud", () => {
  assert.equal(loudness(0.5), 0.25);
});

test("a saved volume is used", () => {
  assert.equal(parsePosition("0.3"), 0.3);
});

test("silence is a valid saved volume", () => {
  assert.equal(parsePosition("0"), 0);
});

test("an impossible saved volume is ignored", () => {
  assert.equal(parsePosition("7"), 0.8);
});

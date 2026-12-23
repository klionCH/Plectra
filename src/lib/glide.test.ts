import assert from "node:assert/strict";
import { test } from "node:test";
import { easeOut } from "./glide.ts";

test("easing starts at the start", () => {
  assert.equal(easeOut(0), 0);
});

test("easing ends at the end", () => {
  assert.equal(easeOut(1), 1);
});

test("easing covers most of the way in the first half", () => {
  assert.equal(easeOut(0.5), 0.875);
});

test("easing stays at the end after the time is up", () => {
  assert.equal(easeOut(1.5), 1);
});

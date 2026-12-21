import assert from "node:assert/strict";
import { test } from "node:test";
import { current, next, previous } from "./queue.ts";

const queueAt = (position: number) => ({ items: ["a", "b", "c"], position });

test("next moves to the following song", () => {
  assert.equal(current(next(queueAt(0))), "b");
});

test("next stays on the last song", () => {
  assert.equal(current(next(queueAt(2))), "c");
});

test("previous moves back one song", () => {
  assert.equal(current(previous(queueAt(2))), "b");
});

test("previous stays on the first song", () => {
  assert.equal(current(previous(queueAt(0))), "a");
});

test("an empty queue has no current song", () => {
  assert.equal(current({ items: [], position: 0 }), undefined);
});

import assert from "node:assert/strict";
import { test } from "node:test";
import {
  DEFAULT_BEHAVIOR,
  describeWait,
  longerWait,
  parseBehavior,
  shorterWait,
} from "./behavior.ts";

test("nothing saved gives the default", () => {
  assert.deepEqual(parseBehavior(null), DEFAULT_BEHAVIOR);
});

test("broken text gives the default", () => {
  assert.deepEqual(parseBehavior("{oops"), DEFAULT_BEHAVIOR);
});

test("saved choices come back", () => {
  const saved = JSON.stringify({ opensPlayerWhenIdle: false, idleSeconds: 300 });
  assert.deepEqual(parseBehavior(saved), { opensPlayerWhenIdle: false, idleSeconds: 300 });
});

test("a wait that is not offered falls back to the default wait", () => {
  const saved = JSON.stringify({ opensPlayerWhenIdle: false, idleSeconds: 7 });
  assert.deepEqual(parseBehavior(saved), { opensPlayerWhenIdle: false, idleSeconds: 60 });
});

test("a longer wait is the next one offered", () => {
  assert.equal(longerWait(60), 120);
});

test("the longest wait stays", () => {
  assert.equal(longerWait(600), 600);
});

test("a shorter wait is the previous one offered", () => {
  assert.equal(shorterWait(60), 30);
});

test("the shortest wait stays", () => {
  assert.equal(shorterWait(15), 15);
});

test("waits under a minute are told in seconds", () => {
  assert.equal(describeWait(30), "30 s");
});

test("waits from a minute on are told in minutes", () => {
  assert.equal(describeWait(120), "2 min");
});

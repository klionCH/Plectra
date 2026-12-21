import assert from "node:assert/strict";
import { test } from "node:test";
import { formatTime } from "./time.ts";

test("seconds are padded", () => {
  assert.equal(formatTime(65.9), "1:05");
});

test("long recordings show hours", () => {
  assert.equal(formatTime(3725), "1:02:05");
});

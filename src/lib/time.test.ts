import assert from "node:assert/strict";
import { test } from "node:test";
import { describeDay, describeLength, formatTime } from "./time.ts";

test("seconds are padded", () => {
  assert.equal(formatTime(65.9), "1:05");
});

test("long recordings show hours", () => {
  assert.equal(formatTime(3725), "1:02:05");
});

const NOW = new Date(2026, 11, 23, 15, 30);

test("time from today shows the clock", () => {
  assert.equal(describeDay(new Date(2026, 11, 23, 14, 2), NOW), "today at 14:02");
});

test("time from yesterday says so", () => {
  assert.equal(describeDay(new Date(2026, 11, 22, 9, 5), NOW), "yesterday at 9:05");
});

test("yesterday reaches across the new year", () => {
  const newYear = new Date(2027, 0, 1, 8, 0);
  assert.equal(describeDay(new Date(2026, 11, 31, 23, 59), newYear), "yesterday at 23:59");
});

test("older time shows the date", () => {
  assert.equal(describeDay(new Date(2026, 10, 3, 9, 5), NOW), "on 3 November 2026");
});

test("a length under an hour is told in minutes", () => {
  assert.equal(describeLength(1500), "25 min");
});

test("a length is rounded to whole minutes", () => {
  assert.equal(describeLength(89), "1 min");
});

test("a length from an hour on adds the hours", () => {
  assert.equal(describeLength(3900), "1 h 5 min");
});

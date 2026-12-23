import assert from "node:assert/strict";
import { test } from "node:test";
import { currentLineIndex } from "./lyrics.ts";

const LINES = [
  { seconds: 5, text: "Erste Zeile" },
  { seconds: 10, text: "" },
  { seconds: 12, text: "Grüße 🎵" },
];

test("no line is current before the first one starts", () => {
  assert.equal(currentLineIndex(LINES, 4.9), -1);
});

test("a line is current from its start", () => {
  assert.equal(currentLineIndex(LINES, 5), 0);
});

test("a line stays current until the next one starts", () => {
  assert.equal(currentLineIndex(LINES, 9.9), 0);
});

test("a pause is current like any line", () => {
  assert.equal(currentLineIndex(LINES, 11), 1);
});

test("the last line stays current until the end", () => {
  assert.equal(currentLineIndex(LINES, 300), 2);
});

test("lyrics without lines have no current line", () => {
  assert.equal(currentLineIndex([], 3), -1);
});

import assert from "node:assert/strict";
import { test } from "node:test";
import { accentOf, parseTheme, systemAccentOf } from "./theme.ts";

const GREEN = { hue: 142, intensity: 1 };

test("a saved theme is used", () => {
  assert.deepEqual(parseTheme("300 0.5"), { hue: 300, intensity: 0.5 });
});

test("grey is a valid saved theme", () => {
  assert.deepEqual(parseTheme("0 0"), { hue: 0, intensity: 0 });
});

test("without a saved theme the app is green", () => {
  assert.deepEqual(parseTheme(null), GREEN);
});

test("an impossible saved theme is ignored", () => {
  assert.deepEqual(parseTheme("900 1"), GREEN);
});

test("green keeps its original accent", () => {
  assert.deepEqual(accentOf(GREEN), { lightness: 0.87, chroma: 0.2 });
});

test("both ends of the color wheel look the same", () => {
  assert.deepEqual(accentOf({ hue: 0, intensity: 1 }), accentOf({ hue: 360, intensity: 1 }));
});

test("no intensity is grey", () => {
  assert.equal(accentOf({ hue: 300, intensity: 0 }).chroma, 0);
});

test("pure red has the hue of red in OKLCH", () => {
  assert.deepEqual(systemAccentOf({ red: 255, green: 0, blue: 0 }), { kind: "color", hue: 29 });
});

test("a hue below zero turns into one below 360", () => {
  assert.deepEqual(systemAccentOf({ red: 0, green: 0, blue: 255 }), { kind: "color", hue: 264 });
});

test("pure green matches the green preset", () => {
  assert.deepEqual(systemAccentOf({ red: 0, green: 255, blue: 0 }), { kind: "color", hue: 142 });
});

test("grey has no hue", () => {
  assert.deepEqual(systemAccentOf({ red: 198, green: 198, blue: 198 }), { kind: "grey" });
});

test("a grey with a faint tint still counts as grey", () => {
  assert.deepEqual(systemAccentOf({ red: 198, green: 198, blue: 204 }), { kind: "grey" });
});

test("a pale color keeps its hue", () => {
  assert.deepEqual(systemAccentOf({ red: 225, green: 251, blue: 243 }), { kind: "color", hue: 175 });
});

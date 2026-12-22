import assert from "node:assert/strict";
import { test } from "node:test";
import { fillLettering } from "./lettering.ts";

const MASK = ["  ##+", "+## #"];
const SEED = 7;
const lineText = (line: { text: string }[]) => line.map((run) => run.text).join("");

test("empty cells stay spaces", () => {
  assert.equal(lineText(fillLettering(MASK, SEED)[0]).slice(0, 2), "  ");
});

test("every line keeps the width of its mask", () => {
  assert.deepEqual(
    fillLettering(MASK, SEED).map((line) => lineText(line).length),
    MASK.map((line) => line.length),
  );
});

test("the same seed always draws the same picture", () => {
  assert.deepEqual(fillLettering(MASK, SEED), fillLettering(MASK, SEED));
});

test("another seed draws other characters", () => {
  assert.notDeepEqual(fillLettering(MASK, SEED), fillLettering(MASK, SEED + 1));
});

test("neighbouring cells of the same part form one run", () => {
  assert.deepEqual(
    fillLettering(MASK, SEED)[0].map((run) => run.part),
    ["empty", "core", "edge"],
  );
});

test("the soft edge of a letter is marked as edge", () => {
  assert.equal(fillLettering(MASK, SEED)[1][0].part, "edge");
});

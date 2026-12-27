import assert from "node:assert/strict";
import { test } from "node:test";
import { describeExport } from "./export.ts";

test("a complete export names the playlist", () => {
  assert.equal(describeExport("Mix", 0), "Saved “Mix” for the HiBy R1");
});

test("one missing song is mentioned", () => {
  const text = "Saved “Mix” for the HiBy R1, without 1 song that isn’t in your library";
  assert.equal(describeExport("Mix", 1), text);
});

test("several missing songs are counted", () => {
  const text = "Saved “Mix” for the HiBy R1, without 3 songs that aren’t in your library";
  assert.equal(describeExport("Mix", 3), text);
});

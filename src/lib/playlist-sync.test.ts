import assert from "node:assert/strict";
import { test } from "node:test";
import { describeReport, retryDelayMs } from "./playlist-sync.ts";

test("the first retry comes soon", () => {
  assert.equal(retryDelayMs(1), 15_000);
});

test("retries end after several failures", () => {
  assert.equal(retryDelayMs(5), undefined);
});

test("nothing is said if everything went well", () => {
  assert.equal(describeReport({ conflicts: [], refused: [] }), undefined);
});

test("a conflict says where the own version is", () => {
  const report = { conflicts: [{ name: "Mix", copy: "Mix 2" }], refused: [] };
  assert.match(describeReport(report) ?? "", /now called “Mix 2”/);
});

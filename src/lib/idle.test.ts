import assert from "node:assert/strict";
import { beforeEach, mock, test } from "node:test";
import { whenIdle } from "./idle.ts";

const MINUTE = 60_000;
let page: EventTarget;
let opened: number;
let stop: () => void;

const pointerMove = (screenX: number) =>
  Object.assign(new Event("pointermove"), { screenX, screenY: 0 });

beforeEach(() => {
  mock.timers.reset();
  mock.timers.enable({ apis: ["setTimeout"] });
  page = new EventTarget();
  opened = 0;
  stop = whenIdle(page, MINUTE, () => opened++);
});

test("runs after a minute without activity", () => {
  mock.timers.tick(MINUTE);
  assert.equal(opened, 1);
});

test("a key press starts the minute again", () => {
  mock.timers.tick(MINUTE - 1);
  page.dispatchEvent(new Event("keydown"));
  mock.timers.tick(MINUTE - 1);
  assert.equal(opened, 0);
});

test("moving the pointer starts the minute again", () => {
  mock.timers.tick(MINUTE - 1);
  page.dispatchEvent(pointerMove(5));
  mock.timers.tick(MINUTE - 1);
  assert.equal(opened, 0);
});

test("a resting pointer is not activity", () => {
  page.dispatchEvent(pointerMove(5));
  mock.timers.tick(MINUTE - 1);
  page.dispatchEvent(pointerMove(5));
  mock.timers.tick(1);
  assert.equal(opened, 1);
});

test("does not run after it was stopped", () => {
  stop();
  mock.timers.tick(MINUTE);
  assert.equal(opened, 0);
});

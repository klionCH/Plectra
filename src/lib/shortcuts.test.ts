import assert from "node:assert/strict";
import { test } from "node:test";
import type { Player } from "./player.svelte";
import { ALL_SHORTCUTS, followShortcuts, keysFor, shortcutFor, type KeyPress } from "./shortcuts.ts";

// Node has no DOM. Nothing in these tests is an element, so an empty class is enough.
globalThis.HTMLElement ??= class {} as typeof HTMLElement;

const press = (key: string, details: Partial<KeyPress> = {}): KeyPress => ({
  key,
  withCommand: false,
  withShift: false,
  withAlt: false,
  isHeld: false,
  isTyping: false,
  ...details,
});

test("space plays or pauses", () => {
  assert.equal(shortcutFor(press(" ")), "toggle");
});

test("command and right arrow plays the next song", () => {
  assert.equal(shortcutFor(press("ArrowRight", { withCommand: true })), "next");
});

test("command and left arrow plays the previous song", () => {
  assert.equal(shortcutFor(press("ArrowLeft", { withCommand: true })), "previous");
});

test("shift and right arrow jumps forward", () => {
  assert.equal(shortcutFor(press("ArrowRight", { withShift: true })), "forward");
});

test("shift and left arrow jumps back", () => {
  assert.equal(shortcutFor(press("ArrowLeft", { withShift: true })), "back");
});

test("command and up arrow makes it louder", () => {
  assert.equal(shortcutFor(press("ArrowUp", { withCommand: true })), "louder");
});

test("command and down arrow makes it quieter", () => {
  assert.equal(shortcutFor(press("ArrowDown", { withCommand: true })), "quieter");
});

test("space typed into a text field stays there", () => {
  assert.equal(shortcutFor(press(" ", { isTyping: true })), undefined);
});

test("holding space does not flip between play and pause", () => {
  assert.equal(shortcutFor(press(" ", { isHeld: true })), undefined);
});

test("holding shift and right arrow keeps jumping forward", () => {
  assert.equal(shortcutFor(press("ArrowRight", { withShift: true, isHeld: true })), "forward");
});

test("a plain arrow key is left to the page", () => {
  assert.equal(shortcutFor(press("ArrowRight")), undefined);
});

test("an extra modifier makes it a different shortcut", () => {
  assert.equal(shortcutFor(press("ArrowRight", { withCommand: true, withShift: true })), undefined);
});

test("alt and space is left to the system", () => {
  assert.equal(shortcutFor(press(" ", { withAlt: true })), undefined);
});

const spaceDown = () => Object.assign(new Event("keydown", { cancelable: true }), { key: " " });

function listeningPage() {
  const page = new EventTarget();
  const player = { toggles: 0, toggle: () => player.toggles++ };
  followShortcuts(page, player as unknown as Player);
  return { page, player };
}

test("a pressed shortcut controls the player", () => {
  const { page, player } = listeningPage();
  page.dispatchEvent(spaceDown());
  assert.equal(player.toggles, 1);
});

test("a key that a control already used is left to it", () => {
  const { page, player } = listeningPage();
  const event = spaceDown();
  event.preventDefault();
  page.dispatchEvent(event);
  assert.equal(player.toggles, 0);
});

test("the keys of a shortcut read as words", () => {
  assert.equal(keysFor("back"), "Shift+Left");
});

test("the list names every shortcut", () => {
  assert.equal(ALL_SHORTCUTS.length, 7);
});

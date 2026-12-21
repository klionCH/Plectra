import assert from "node:assert/strict";
import { test } from "node:test";
import {
  createQueue,
  current,
  EMPTY,
  jumpTo,
  move,
  next,
  playNext,
  previous,
  remove,
  shuffle,
  unshuffle,
  upcoming,
  type Queue,
} from "./queue.ts";

const SONGS = ["a", "b", "c", "d", "e"];
const queueAt = (position: number) => createQueue(SONGS, position);
const songs = (queue: Queue<string>) => queue.entries.map((entry) => entry.item).join("");
const coming = (queue: Queue<string>) => upcoming(queue).map((entry) => entry.item).join("");
const playing = (queue: Queue<string>) => current(queue)?.item;

/** Always picks the first of the remaining songs, so the result is predictable. */
const alwaysFirst = () => 0;

test("next moves to the following song", () => {
  assert.equal(playing(next(queueAt(0))), "b");
});

test("next stays on the last song", () => {
  assert.equal(playing(next(queueAt(4))), "e");
});

test("previous moves back one song", () => {
  assert.equal(playing(previous(queueAt(2))), "b");
});

test("previous stays on the first song", () => {
  assert.equal(playing(previous(queueAt(0))), "a");
});

test("an empty queue has no current song", () => {
  assert.equal(current(EMPTY), undefined);
});

test("shuffle keeps the current song playing", () => {
  assert.equal(playing(shuffle(queueAt(2), alwaysFirst)), "c");
});

test("shuffle changes the order", () => {
  assert.notEqual(songs(shuffle(queueAt(0), alwaysFirst)), "abcde");
});

test("shuffle still plays every song exactly once", () => {
  const shuffled = shuffle(queueAt(2), Math.random);
  assert.deepEqual([playing(shuffled), ...coming(shuffled)].sort(), SONGS);
});

test("turning shuffle off returns to the original order", () => {
  assert.equal(songs(unshuffle(next(shuffle(queueAt(2), alwaysFirst)))), "abcde");
});

test("turning shuffle off keeps the current song playing", () => {
  const shuffled = next(shuffle(queueAt(2), alwaysFirst));
  assert.equal(playing(unshuffle(shuffled)), playing(shuffled));
});

test("play next puts the song after the current one", () => {
  assert.equal(songs(playNext(queueAt(1), "x")), "abxcde");
});

test("play next starts an empty queue", () => {
  assert.equal(playing(playNext(EMPTY as Queue<string>, "x")), "x");
});

test("a song added during shuffle stays after turning it off", () => {
  assert.equal(songs(unshuffle(playNext(shuffle(queueAt(1), alwaysFirst), "x"))), "abxcde");
});

test("a song removed during shuffle stays removed after turning it off", () => {
  assert.equal(songs(unshuffle(remove(shuffle(queueAt(0), alwaysFirst), 3))), "abce");
});

test("the same song twice can be removed once", () => {
  const queue = playNext(queueAt(0), "c");
  assert.equal(songs(remove(queue, upcoming(queue)[0].key)), "abcde");
});

test("the current song cannot be removed", () => {
  assert.equal(songs(remove(queueAt(1), 1)), "abcde");
});

test("an upcoming song can be moved to play next", () => {
  assert.equal(songs(move(queueAt(1), 4, 0)), "abecd");
});

test("moving past the end puts the song last", () => {
  assert.equal(songs(move(queueAt(0), 1, 99)), "acdeb");
});

test("an upcoming song can be played at once", () => {
  assert.equal(playing(jumpTo(queueAt(0), 3)), "d");
});

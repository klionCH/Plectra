import assert from "node:assert/strict";
import { test } from "node:test";
import type { Song } from "./api.ts";
import * as queues from "./queue.ts";
import { NO_PLAYBACK, parseSaved, restore, toSaved, type Playback } from "./resume.ts";

const song = (id: number, title: string): Song => ({
  id,
  albumId: 1,
  title,
  artist: "Käfer",
  track: id,
  seconds: 200,
});

const SONGS = [song(1, "Größe #1"), song(2, "100% 🎵"), song(3, "Drei"), song(4, "Vier")];
const inLibrary = (songs: Song[]) => (id: number) => songs.find((found) => found.id === id);
const PLAYING_SECOND: Playback = {
  queue: queues.createQueue(SONGS, 1),
  seconds: 42.5,
  repeat: "all",
  isShuffled: false,
};

/** Saves as text and reads it back, as after a restart. */
const reopened = (playback: Playback, songs = SONGS) =>
  restore(parseSaved(JSON.stringify(toSaved(playback)))!, inLibrary(songs));

test("the queue comes back as it was", () => {
  assert.deepEqual(reopened(PLAYING_SECOND).queue, PLAYING_SECOND.queue);
});

test("the position in the song comes back", () => {
  assert.equal(reopened(PLAYING_SECOND).seconds, 42.5);
});

test("repeat comes back", () => {
  assert.equal(reopened(PLAYING_SECOND).repeat, "all");
});

test("the shuffled order and the order to return to come back", () => {
  const shuffled = queues.shuffle(PLAYING_SECOND.queue, () => 0.3);
  const playback = { ...PLAYING_SECOND, queue: shuffled, isShuffled: true };
  assert.deepEqual(reopened(playback), playback);
});

test("songs no longer in the library are left out", () => {
  const titles = reopened(PLAYING_SECOND, [SONGS[0], SONGS[1], SONGS[3]]).queue.entries.map(
    (entry) => entry.item.title,
  );
  assert.deepEqual(titles, ["Größe #1", "100% 🎵", "Vier"]);
});

test("a missing song before the current one keeps the current one playing", () => {
  const queue = reopened(PLAYING_SECOND, [SONGS[1], SONGS[2]]).queue;
  assert.equal(queues.current(queue)?.item.title, "100% 🎵");
});

test("a missing current song is replaced by the next one", () => {
  const queue = reopened(PLAYING_SECOND, [SONGS[0], SONGS[2]]).queue;
  assert.equal(queues.current(queue)?.item.title, "Drei");
});

test("the replacing song starts from its beginning", () => {
  assert.equal(reopened(PLAYING_SECOND, [SONGS[0], SONGS[2]]).seconds, 0);
});

test("nothing left after the current song starts an empty player", () => {
  assert.deepEqual(reopened(PLAYING_SECOND, [SONGS[0]]).queue, queues.EMPTY);
});

test("nothing saved is no saved state", () => {
  assert.equal(parseSaved(null), undefined);
});

test("broken text is no saved state", () => {
  assert.equal(parseSaved("{not json"), undefined);
});

test("saved state of the wrong shape is no saved state", () => {
  assert.equal(parseSaved(JSON.stringify({ entries: [[1, "x"]], position: 0 })), undefined);
});

test("an empty player is saved and restored as empty", () => {
  assert.deepEqual(reopened(NO_PLAYBACK), NO_PLAYBACK);
});

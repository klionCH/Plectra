import assert from "node:assert/strict";
import { test } from "node:test";
import type { Playlist } from "./api.ts";
import {
  choiceChanges,
  chosenAtStart,
  describeChoice,
  holdsAll,
  withoutSongs,
} from "./playlist-choice.ts";

const entry = (songId: number | null) => ({
  location: "../Music/Käfer & Söhne/01 #1 100% 🎸.flac",
  label: null,
  seconds: null,
  comments: [],
  songId,
});

const playlist = (file: string, songs: (number | null)[]): Playlist => ({
  file,
  name: file,
  version: "1",
  entries: songs.map(entry),
  isUploaded: true,
});

const nameOf = (file: string) => file;

test("a playlist holding every song counts as chosen", () => {
  assert.equal(holdsAll(playlist("Gym", [1, 2, 3]), [1, 3]), true);
});

test("a playlist holding only some of the songs does not count as chosen", () => {
  assert.equal(holdsAll(playlist("Gym", [1]), [1, 2]), false);
});

test("no songs never count as held", () => {
  assert.equal(holdsAll(playlist("Gym", [1]), []), false);
});

test("the playlists holding the songs are chosen at the start", () => {
  const playlists = [playlist("Gym", [7]), playlist("Fokus", [8]), playlist("Süd", [7, 8])];
  assert.deepEqual(chosenAtStart(playlists, [7]), new Set(["Gym", "Süd"]));
});

test("a newly chosen playlist gets the songs", () => {
  const playlists = [playlist("Gym", []), playlist("Fokus", [])];
  const changes = choiceChanges(playlists, new Set(["Gym"]), new Set(["Gym", "Fokus"]));
  assert.deepEqual(changes, { addTo: ["Fokus"], removeFrom: [] });
});

test("a playlist no longer chosen loses the songs", () => {
  const playlists = [playlist("Gym", [1])];
  const changes = choiceChanges(playlists, new Set(["Gym"]), new Set());
  assert.deepEqual(changes, { addTo: [], removeFrom: ["Gym"] });
});

test("removing songs keeps every other entry, also missing ones", () => {
  const kept = withoutSongs(playlist("Gym", [1, null, 2, 1]).entries, [1]);
  assert.deepEqual(kept.map((kept) => kept.songId), [null, 2]);
});

test("adding to one playlist names it", () => {
  assert.equal(describeChoice({ addTo: ["Süd 🎸"], removeFrom: [] }, nameOf), "Added to “Süd 🎸”");
});

test("removing from one playlist names it", () => {
  assert.equal(describeChoice({ addTo: [], removeFrom: ["Gym"] }, nameOf), "Removed from “Gym”");
});

test("several changes are summed up", () => {
  assert.equal(describeChoice({ addTo: ["A"], removeFrom: ["B"] }, nameOf), "Playlists changed");
});

test("no change says nothing", () => {
  assert.equal(describeChoice({ addTo: [], removeFrom: [] }, nameOf), "");
});

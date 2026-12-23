import type { Song } from "./api";
import * as queues from "./queue.ts";
import { REPEATS, type Entry, type Queue, type Repeat } from "./queue.ts";

const STORAGE_KEY = "playback";

/** Everything needed to continue where the user left off. */
export type Playback = {
  queue: Queue<Song>;
  seconds: number;
  repeat: Repeat;
  isShuffled: boolean;
};

/** Songs are saved by id, so a later scan can tell which of them are still there. */
type Saved = {
  entries: [key: number, song: number][];
  position: number;
  unshuffled: number[] | null;
  nextKey: number;
  seconds: number;
  repeat: Repeat;
  isShuffled: boolean;
};

export const NO_PLAYBACK: Playback = {
  queue: queues.EMPTY,
  seconds: 0,
  repeat: "off",
  isShuffled: false,
};

export function savePlayback(playback: Playback): void {
  localStorage.setItem(STORAGE_KEY, JSON.stringify(toSaved(playback)));
}

export function loadPlayback(findSong: (id: number) => Song | undefined): Playback {
  const saved = parseSaved(localStorage.getItem(STORAGE_KEY));
  return saved ? restore(saved, findSong) : NO_PLAYBACK;
}

export const forgetPlayback = (): void => localStorage.removeItem(STORAGE_KEY);

export function toSaved({ queue, seconds, repeat, isShuffled }: Playback): Saved {
  return {
    entries: queue.entries.map(({ key, item }) => [key, item.id]),
    position: queue.position,
    unshuffled: queue.unshuffled && queue.unshuffled.map(({ key }) => key),
    nextKey: queue.nextKey,
    seconds,
    repeat,
    isShuffled,
  };
}

/**
 * Songs that left the library are left out. If the song that was playing is gone, the next one
 * that is still there starts from its beginning.
 */
export function restore(saved: Saved, findSong: (id: number) => Song | undefined): Playback {
  const entries = saved.entries.flatMap(([key, id]): Entry<Song>[] => {
    const song = findSong(id);
    return song ? [{ key, item: song }] : [];
  });
  const byKey = new Map(entries.map((entry) => [entry.key, entry]));
  const savedKeys = saved.entries.map(([key]) => key);
  const resumedKey = savedKeys.slice(saved.position).find((key) => byKey.has(key));
  if (resumedKey === undefined) return { ...NO_PLAYBACK, repeat: saved.repeat };
  const isSameSong = resumedKey === savedKeys[saved.position];
  const kept = (keys: number[]) => keys.flatMap((key) => byKey.get(key) ?? []);
  const queue: Queue<Song> = {
    entries,
    position: entries.findIndex((entry) => entry.key === resumedKey),
    unshuffled: saved.unshuffled && kept(saved.unshuffled),
    nextKey: saved.nextKey,
  };
  const seconds = isSameSong ? saved.seconds : 0;
  return { queue, seconds, repeat: saved.repeat, isShuffled: saved.isShuffled };
}

/** Anything that is not exactly what `toSaved` writes counts as nothing saved. */
export function parseSaved(text: string | null): Saved | undefined {
  try {
    const value: unknown = JSON.parse(text ?? "null");
    return isSaved(value) ? value : undefined;
  } catch (error) {
    if (error instanceof SyntaxError) return undefined;
    throw error;
  }
}

function isSaved(value: unknown): value is Saved {
  if (typeof value !== "object" || value === null) return false;
  const saved = value as Record<string, unknown>;
  return (
    Array.isArray(saved.entries) &&
    saved.entries.every(isEntry) &&
    isCount(saved.position) &&
    (saved.unshuffled === null || isCountList(saved.unshuffled)) &&
    isCount(saved.nextKey) &&
    typeof saved.seconds === "number" &&
    saved.seconds >= 0 &&
    REPEATS.includes(saved.repeat as Repeat) &&
    typeof saved.isShuffled === "boolean"
  );
}

const isCount = (value: unknown): value is number => Number.isInteger(value) && Number(value) >= 0;

const isCountList = (value: unknown): value is number[] =>
  Array.isArray(value) && value.every(isCount);

const isEntry = (value: unknown): value is [number, number] =>
  isCountList(value) && value.length === 2;

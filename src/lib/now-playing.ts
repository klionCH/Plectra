import type { Album, Song } from "./api";
import { artistName } from "./artists.ts";

/** What the lock screen, the notification and the car show of the playing song. */
export type NowPlaying = {
  title: string;
  artist: string;
  album: string;
  /** Zero while the length is unknown. */
  seconds: number;
  cover: string;
};

/** Where the song was when it last started, stopped or jumped. While it moves, it moves evenly. */
export type Timeline = { seconds: number; isMoving: boolean };

export const STOPPED_AT_START: Timeline = { seconds: 0, isMoving: false };

export function nowPlaying(
  song: Song,
  album: Album | undefined,
  seconds: number,
  cover: string,
): NowPlaying {
  return { title: song.title, artist: artistName(song), album: album?.title ?? "", seconds, cover };
}

/** The library is read again during a scan, which describes the same song anew. */
export function isSameDescription(a: NowPlaying | undefined, b: NowPlaying | undefined): boolean {
  if (a === undefined || b === undefined) return a === b;
  return (
    a.title === b.title &&
    a.artist === b.artist &&
    a.album === b.album &&
    a.seconds === b.seconds &&
    a.cover === b.cover
  );
}

/** Systems refuse a position after the end. The audio knows the exact length, the tags guess. */
export function positionWithin(timeline: Timeline, seconds: number): number {
  return Math.min(Math.max(timeline.seconds, 0), seconds);
}

import type { Album, Song } from "./api";
import { artistName } from "./artists.ts";

/** What the system shows about the playing song: on the lock screen, in the notification, in the car. */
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

export function nowPlaying(song: Song, album: Album | undefined, seconds: number, cover: string): NowPlaying {
  return { title: song.title, artist: artistName(song), album: album?.title ?? "", seconds, cover };
}

/** Systems refuse a position after the end. Only the audio knows the exact length, the tags guess it. */
export function positionWithin(timeline: Timeline, seconds: number): number {
  return Math.min(Math.max(timeline.seconds, 0), seconds);
}

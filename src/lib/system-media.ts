import * as api from "./api";
import { coverUrl, type Album, type MediaButton, type Song } from "./api";
import {
  isSameDescription,
  nowPlaying,
  positionWithin,
  type NowPlaying,
  type Timeline,
} from "./now-playing";
import type { Player } from "./player.svelte";

/** Android drops updates of the notification that come too often. */
let described: NowPlaying | undefined;

/**
 * Tells the media displays of the system what plays: the lock screen, the notification, the car
 * and the media keys. Without this they only know the window title.
 */
export function describeSong(
  song: Song | undefined,
  album: Album | undefined,
  seconds: number,
  streamUrl: string,
) {
  const playing = song && nowPlaying(song, album, seconds, coverUrl(streamUrl, song.albumId));
  if (isSameDescription(playing, described)) return;
  described = playing;
  describeInWebView(playing);
  const told = playing ? api.showNowPlaying(playing) : api.clearNowPlaying();
  told.catch((error) => console.warn("The system could not be told what plays", error));
}

/** Call this whenever the timeline of the player changes, so the system's timeline follows. */
export function describeTimeline(timeline: Timeline, seconds: number) {
  const position = positionWithin(timeline, seconds);
  describeTimelineInWebView(timeline, position, seconds);
  api
    .showTimeline({ seconds: position, isMoving: timeline.isMoving })
    .catch((error) => console.warn("The system could not be told the position", error));
}

/** Lets the buttons of the media displays, and media keys, control the player. */
export function followSystemButtons(player: Player) {
  followWebViewButtons(player);
  api
    .followMediaButtons((press) => pressButton(player, press))
    .catch((error) => console.warn("The buttons of the system do not reach the player", error));
}

function pressButton(player: Player, press: MediaButton) {
  if (press.button === "seek") player.seek(press.seconds);
  else if (press.button === "play") player.play();
  else if (press.button === "pause") player.pause();
  else if (press.button === "next") player.next();
  else player.previous();
}

function describeInWebView(playing: NowPlaying | undefined) {
  if (!("mediaSession" in navigator)) return;
  navigator.mediaSession.metadata = playing
    ? new MediaMetadata({
        title: playing.title,
        artist: playing.artist,
        album: playing.album,
        artwork: [{ src: playing.cover }],
      })
    : null;
}

function describeTimelineInWebView(timeline: Timeline, position: number, seconds: number) {
  if (!("mediaSession" in navigator)) return;
  navigator.mediaSession.playbackState = timeline.isMoving ? "playing" : "paused";
  // Older web views do not know positions.
  if (seconds > 0) navigator.mediaSession.setPositionState?.({ duration: seconds, position });
}

function followWebViewButtons(player: Player) {
  if (!("mediaSession" in navigator)) return;
  const { mediaSession } = navigator;
  mediaSession.setActionHandler("play", () => player.play());
  mediaSession.setActionHandler("pause", () => player.pause());
  mediaSession.setActionHandler("previoustrack", () => player.previous());
  mediaSession.setActionHandler("nexttrack", () => player.next());
  mediaSession.setActionHandler("seekto", ({ seekTime }) => {
    if (seekTime !== undefined) player.seek(seekTime);
  });
}

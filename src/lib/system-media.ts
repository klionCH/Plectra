import { coverUrl, type Album, type Song } from "./api";
import { artistName } from "./artists";
import type { Player } from "./player.svelte";

/** Tells the media display of the system what plays. Without this it only knows the window title. */
export function describeSong(song: Song | undefined, album: Album | undefined, streamUrl: string) {
  if (!("mediaSession" in navigator)) return;
  navigator.mediaSession.metadata = song
    ? new MediaMetadata({
        title: song.title,
        artist: artistName(song),
        album: album?.title ?? "",
        artwork: [{ src: coverUrl(streamUrl, song.albumId) }],
      })
    : null;
}

/** Lets the buttons of that display, and media keys, control the player. */
export function followSystemButtons(player: Player) {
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

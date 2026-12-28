// The only file that talks to the backend. A web version replaces this file.
import { Channel, invoke } from "@tauri-apps/api/core";
import { save } from "@tauri-apps/plugin-dialog";
import { openUrl } from "@tauri-apps/plugin-opener";
import type { NowPlaying, Timeline } from "./now-playing";

export type Song = {
  id: number;
  albumId: number;
  title: string;
  artist: string | null;
  track: number | null;
  seconds: number | null;
};

export type Album = { id: number; title: string; artist: string | null };

/** Songs are in playing order: by artist, album, disc and track. */
export type LibraryContent = { albums: Album[]; songs: Song[] };

/** `songId` is null if the song is not in the library. */
export type PlaylistEntry = {
  location: string;
  label: string | null;
  seconds: number | null;
  comments: string[];
  songId: number | null;
};

/** `version` changes with the entries, so old ones never replace newer ones. */
export type Playlist = {
  file: string;
  name: string;
  version: string;
  entries: PlaylistEntry[];
  /** False while changes are waiting to be uploaded to Nextcloud. */
  isUploaded: boolean;
};

/** `copy` is the version from this device, `refused` lists playlists Nextcloud did not accept. */
export type SyncReport = { conflicts: { name: string; copy: string }[]; refused: string[] };

export type LibraryState =
  | { step: "signedOut" }
  | { step: "needsFolder" }
  | { step: "ready"; streamUrl: string };

/** `lastScan` is in milliseconds since 1970, like `Date.now()`. */
export type NextcloudSettings = {
  server: string;
  loginName: string;
  musicFolder: string | null;
  scanOnOpen: boolean;
  lastScan: number | null;
};

/** Timed lines are sorted. A line without text marks a part without singing. */
export type Lyrics =
  | { kind: "none" }
  | { kind: "plain"; text: string }
  | { kind: "timed"; lines: TimedLine[] };
export type TimedLine = { seconds: number; text: string };

export type ScanProgress = { done: number; total: number };
export type ScanSummary = { updated: number; removed: number; skipped: number };

type ErrorKind = "untrustedCertificate" | "unreachable" | "unauthorized" | "cancelled" | "other";

export class ApiError extends Error {
  constructor(
    readonly kind: ErrorKind,
    message: string,
    readonly fingerprint: string | null,
    cause: unknown,
  ) {
    super(message, { cause });
  }
}

export const libraryState = () => call<LibraryState>("library_state");

/** Returns the web page where the user approves the sign-in. */
export const startSignIn = (address: string, approvedCertificate: string | null) =>
  call<{ url: string }>("start_sign_in", { address, approvedCertificate });

/** Resolves once the user has approved the sign-in in the browser. */
export const finishSignIn = () => call<void>("finish_sign_in");
export const cancelSignIn = () => call<void>("cancel_sign_in");
export const signOut = () => call<void>("sign_out");

/** Paths are relative to the user's Nextcloud. The empty path is everything. */
export const listFolders = (path: string) => call<string[]>("list_folders", { path });
export const chooseFolder = (path: string) => call<void>("choose_folder", { path });

export const nextcloudSettings = () => call<NextcloudSettings>("nextcloud_settings");
export const setScanOnOpen = (scanOnOpen: boolean) => call<void>("set_scan_on_open", { scanOnOpen });

export const libraryContent = () => call<LibraryContent>("library");

export const lyrics = (song: number) => call<Lyrics>("lyrics", { song });

/** Downloads a song ahead of time, so it starts without waiting. */
export const prepareSong = (song: number) => call<void>("prepare_song", { song });

/** Saves the beginning of every album, so albums start at once. Resolves when all are saved. */
export const prepareAlbumStarts = () => call<void>("prepare_album_starts");

/** Phones and tablets put apps to sleep that are not visible, unless they play music. */
export const startBackgroundPlayback = () => call<void>("start_background_playback");
export const stopBackgroundPlayback = () => call<void>("stop_background_playback");

/**
 * Tells the lock screen, the notification and the car what plays. Only Android needs this:
 * other web views pass on what the page tells `navigator.mediaSession`.
 */
export const showNowPlaying = (song: NowPlaying) => call<void>("show_now_playing", { song });
export const clearNowPlaying = () => call<void>("clear_now_playing");
export const showTimeline = (timeline: Timeline) => call<void>("show_timeline", { timeline });

export type MediaButton =
  | { button: "play" | "pause" | "next" | "previous" }
  | { button: "seek"; seconds: number };

/** The buttons of the lock screen, the notification and the car. Only Android sends any. */
export const followMediaButtons = (onPress: (press: MediaButton) => void) =>
  call<void>("follow_media_buttons", { buttons: new Channel<MediaButton>(onPress) });

export const songUrl = (streamUrl: string, song: number) => `${streamUrl}/songs/${song}`;
export const coverUrl = (streamUrl: string, album: number) => `${streamUrl}/covers/${album}`;

export function scan(onProgress: (progress: ScanProgress) => void): Promise<ScanSummary> {
  return call("scan", { onProgress: new Channel<ScanProgress>(onProgress) });
}

/** Changes to the entries are saved on this device. `syncPlaylists` brings them to Nextcloud. */
export const playlists = () => call<Playlist[]>("playlists");
export const createPlaylist = (name: string, songs: number[]) =>
  call<Playlist>("create_playlist", { name, songs });
export const addToPlaylist = (file: string, songs: number[]) =>
  call<Playlist>("add_to_playlist", { file, songs });
export const savePlaylist = (file: string, version: string, entries: PlaylistEntry[]) =>
  call<Playlist>("save_playlist", { file, version, entries });
/** Exchanges changes with Nextcloud in both directions. */
export const syncPlaylists = () => call<SyncReport>("sync_playlists");
/** Renaming and deleting change the file on Nextcloud right away. */
export const renamePlaylist = (file: string, name: string) =>
  call<Playlist>("rename_playlist", { file, name });
export const deletePlaylist = (file: string, version: string) =>
  call<void>("delete_playlist", { file, version });

/** `missing` counts the entries whose song is not in the library. They are left out. */
export type ExportSummary = { missing: number };

/** False where the app cannot save files where the user chooses, as on phones. */
export const canExport = () => call<boolean>("can_export");

/**
 * Saves the playlist for the HiBy R1, which reads `.m3u` files from `playlist_data` on its card.
 * Undefined if the user closed the file picker without saving.
 */
export async function exportPlaylist({ file, name }: Playlist): Promise<ExportSummary | undefined> {
  let target: string | null;
  try {
    target = await save({
      title: "Save in playlist_data on the memory card",
      defaultPath: `${name}.m3u`,
      filters: [{ name: "Playlist", extensions: ["m3u"] }],
    });
  } catch (cause) {
    throw new ApiError("other", "The file picker couldn’t be opened. Try again.", null, cause);
  }
  return target ? call<ExportSummary>("export_playlist", { file, target }) : undefined;
}

export async function openInBrowser(url: string): Promise<void> {
  try {
    await openUrl(url);
  } catch (cause) {
    throw new ApiError("other", "Your browser couldn’t be opened. Try again.", null, cause);
  }
}

/** An sRGB color, each part from 0 to 255. */
export type Rgb = { red: number; green: number; blue: number };

/** Missing if the system has no accent color or does not tell it, as on iOS. */
export const systemAccent = async (): Promise<Rgb | undefined> =>
  (await call<Rgb | null>("system_accent")) ?? undefined;

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (cause) {
    throw toApiError(cause);
  }
}

function toApiError(cause: unknown): ApiError {
  if (typeof cause === "object" && cause !== null && "kind" in cause && "message" in cause) {
    const { kind, message, fingerprint } = cause as ApiError;
    return new ApiError(kind, message, fingerprint, cause);
  }
  const message = "Something went wrong inside the app. Restart it and try again.";
  return new ApiError("other", message, null, cause);
}

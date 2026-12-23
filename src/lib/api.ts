// The only file that talks to the backend. A web version replaces this file.
import { Channel, invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";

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

/** Phones and tablets put apps to sleep that are not visible, unless they play music. */
export const startBackgroundPlayback = () => call<void>("start_background_playback");
export const stopBackgroundPlayback = () => call<void>("stop_background_playback");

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

/** Far more than any playlist needs, but it keeps a wrongly chosen film out of the memory. */
const MAX_PLAYLIST_BYTES = 5_000_000;

export async function importPlaylist(file: File): Promise<Playlist> {
  if (file.size > MAX_PLAYLIST_BYTES) {
    const message = "That file is too large for a playlist. Choose one that ends in .m3u or .m3u8.";
    throw new ApiError("other", message, null, undefined);
  }
  const content = Array.from(new Uint8Array(await file.arrayBuffer()));
  return call("import_playlist", { fileName: file.name, content });
}

export async function openInBrowser(url: string): Promise<void> {
  try {
    await openUrl(url);
  } catch (cause) {
    throw new ApiError("other", "Your browser couldn’t be opened. Try again.", null, cause);
  }
}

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

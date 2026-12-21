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

export type LibraryState =
  | { step: "signedOut" }
  | { step: "needsFolder" }
  | { step: "ready"; streamUrl: string };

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

export const libraryContent = () => call<LibraryContent>("library");

/** Downloads a song ahead of time, so it starts without waiting. */
export const prepareSong = (song: number) => call<void>("prepare_song", { song });

export const songUrl = (streamUrl: string, song: number) => `${streamUrl}/songs/${song}`;
export const coverUrl = (streamUrl: string, album: number) => `${streamUrl}/covers/${album}`;

export function scan(onProgress: (progress: ScanProgress) => void): Promise<ScanSummary> {
  return call("scan", { onProgress: new Channel<ScanProgress>(onProgress) });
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

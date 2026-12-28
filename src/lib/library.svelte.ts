import * as api from "./api";
import { ApiError, type Album, type ScanProgress, type Song } from "./api";
import { messageFor, wasCancelled } from "./errors";

/** Often enough to see the library grow during the first scan, without sorting it constantly. */
const REFRESH_INTERVAL_MS = 3000;

export class Library {
  albums = $state.raw<Album[]>([]);
  songs = $state.raw<Song[]>([]);
  readonly #albumsById = $derived(new Map(this.albums.map((album) => [album.id, album])));
  readonly #songsById = $derived(new Map(this.songs.map((song) => [song.id, song])));
  isLoaded = $state(false);
  isScanning = $state(false);
  progress = $state.raw<ScanProgress | null>(null);
  problem = $state("");
  #lastRefresh = 0;

  album(id: number): Album | undefined {
    return this.#albumsById.get(id);
  }

  song(id: number): Song | undefined {
    return this.#songsById.get(id);
  }

  songsOf(album: number): Song[] {
    return this.songs.filter((song) => song.albumId === album);
  }

  /**
   * Shows the saved songs first, then looks for changes on Nextcloud unless that is turned off.
   * An empty library is always scanned: it is new, or was cleared by an update of the app.
   */
  async open() {
    try {
      await this.#refresh();
    } catch (error) {
      this.problem = messageFor(error);
    }
    this.isLoaded = true;
    if (this.songs.length === 0 || (await scansOnOpen())) await this.scan();
    else prepareAlbumStarts();
  }

  async scan() {
    if (this.isScanning) return;
    this.isScanning = true;
    this.problem = "";
    try {
      const summary = await api.scan((progress) => this.#showProgress(progress));
      await this.#refresh();
      prepareAlbumStarts();
      if (summary.skipped > 0) this.problem = skippedMessage(summary.skipped);
    } catch (error) {
      if (!wasCancelled(error)) this.problem = this.#scanProblem(error);
    } finally {
      this.isScanning = false;
      this.progress = null;
    }
  }

  #showProgress(progress: ScanProgress) {
    this.progress = progress;
    if (Date.now() - this.#lastRefresh < REFRESH_INTERVAL_MS) return;
    this.#refresh().catch((error) => (this.problem = messageFor(error)));
  }

  #scanProblem(error: unknown): string {
    const isOffline = error instanceof ApiError && error.kind === "unreachable";
    if (isOffline && this.songs.length > 0) return "Your Nextcloud can’t be reached. Showing saved songs.";
    return messageFor(error);
  }

  async #refresh() {
    this.#lastRefresh = Date.now();
    const { albums, songs } = await api.libraryContent();
    this.albums = albums;
    this.songs = songs;
  }
}

const skippedMessage = (count: number) =>
  count === 1
    ? "1 song couldn’t be read. Scan again to retry."
    : `${count} songs couldn’t be read. Scan again to retry.`;

/** Without them, albums just take a moment longer to start. */
function prepareAlbumStarts() {
  api.prepareAlbumStarts().catch((error) => console.warn("Album starts were not saved", error));
}

/** Scanning is the safe choice when the setting cannot be read: it only looks for changes. */
async function scansOnOpen(): Promise<boolean> {
  try {
    return (await api.nextcloudSettings()).scanOnOpen;
  } catch (error) {
    console.warn("The setting for scanning on open could not be read", error);
    return true;
  }
}

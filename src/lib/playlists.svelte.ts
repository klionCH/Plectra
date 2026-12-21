import * as api from "./api";
import type { Playlist, PlaylistEntry } from "./api";
import { isUnreachable, messageFor, wasCancelled } from "./errors";
import { describeReport, retryDelayMs } from "./playlist-sync";

const SETTLE_MS = 2000;

/** Changes are saved on this device at once and uploaded to Nextcloud in the background. */
export class Playlists {
  all = $state.raw<Playlist[]>([]);
  /** False until Nextcloud was asked, because before that nobody knows if there are none. */
  isChecked = $state(false);
  isOffline = $state(false);
  readonly hasWaitingChanges = $derived(this.all.some((playlist) => !playlist.isUploaded));
  readonly #saves = new Map<string, Promise<void>>();
  readonly #onProblem: (text: string) => void;
  #running: Promise<void> | undefined;
  #timer: ReturnType<typeof setTimeout> | undefined;
  #failures = 0;

  constructor(onProblem: (text: string) => void) {
    this.#onProblem = onProblem;
  }

  find(file: string): Playlist | undefined {
    return this.all.find((playlist) => playlist.file === file);
  }

  /** Shows what is saved on this device. */
  async load() {
    this.#show(await api.playlists());
  }

  /** Returns a function that stops the uploads in the background. */
  start(): () => void {
    const sync = () => void this.sync();
    addEventListener("online", sync);
    return () => {
      removeEventListener("online", sync);
      clearTimeout(this.#timer);
    };
  }

  /** Exchanges changes with Nextcloud. Failures are not lost: the changes stay and it tries again. */
  sync(): Promise<void> {
    this.#running ??= this.#exchange().finally(() => (this.#running = undefined));
    return this.#running;
  }

  async #exchange() {
    clearTimeout(this.#timer);
    try {
      const report = await api.syncPlaylists();
      await this.load();
      const text = describeReport(report);
      if (text) this.#onProblem(text);
      const isWaiting = (playlist: Playlist) =>
        !playlist.isUploaded && !report.refused.includes(playlist.name);
      this.#failures = 0;
      this.isOffline = false;
      if (this.all.some(isWaiting)) this.#syncIn(SETTLE_MS);
    } catch (error) {
      if (wasCancelled(error)) return;
      this.isOffline = isUnreachable(error);
      if (!this.isOffline) this.#onProblem(messageFor(error));
      this.#failures++;
      const delay = retryDelayMs(this.#failures);
      if (delay !== undefined && this.hasWaitingChanges) this.#syncIn(delay);
    } finally {
      this.isChecked = true;
    }
  }

  /** Several changes in a row are uploaded together. */
  #syncSoon() {
    this.#failures = 0;
    this.#syncIn(SETTLE_MS);
  }

  #syncIn(delay: number) {
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => void this.sync(), delay);
  }

  async create(name: string, songs: number[]): Promise<Playlist> {
    const playlist = await api.createPlaylist(name, songs);
    await this.load();
    this.#syncSoon();
    return playlist;
  }

  async import(file: File): Promise<Playlist> {
    const playlist = await api.importPlaylist(file);
    await this.load();
    this.#syncSoon();
    return playlist;
  }

  async add(file: string, songs: number[]): Promise<Playlist> {
    await this.#saves.get(file);
    const playlist = await api.addToPlaylist(file, songs);
    await this.load();
    this.#syncSoon();
    return playlist;
  }

  async rename(file: string, name: string): Promise<Playlist> {
    await this.#saves.get(file);
    const playlist = await api.renamePlaylist(file, name);
    await this.load();
    return playlist;
  }

  async delete(file: string) {
    await this.#saves.get(file);
    const playlist = this.find(file);
    if (!playlist) return;
    try {
      await api.deletePlaylist(file, playlist.version);
    } finally {
      await this.load();
    }
  }

  /** Changes made while a save is running are saved together right after it. */
  edit(file: string, entries: PlaylistEntry[]): Promise<void> {
    this.#change(file, { entries });
    const running = this.#saves.get(file);
    if (running) return running;
    const save = this.#save(file).finally(() => this.#saves.delete(file));
    this.#saves.set(file, save);
    return save;
  }

  async #save(file: string) {
    let saved: PlaylistEntry[] | undefined;
    try {
      for (let next = this.find(file); next && next.entries !== saved; next = this.find(file)) {
        const { version } = await api.savePlaylist(file, next.version, next.entries);
        saved = next.entries;
        this.#change(file, { version, isUploaded: false });
      }
      this.#syncSoon();
    } catch (error) {
      this.all = await api.playlists();
      throw error;
    }
  }

  #change(file: string, change: Partial<Playlist>) {
    this.all = this.all.map((playlist) =>
      playlist.file === file ? { ...playlist, ...change } : playlist,
    );
  }

  #show(playlists: Playlist[]) {
    this.all = playlists.map((playlist) => {
      const shown = this.find(playlist.file);
      if (!shown) return playlist;
      // Changes that are still being saved are newer than what was just read.
      if (this.#saves.has(playlist.file)) return shown;
      // Keeping the same entries keeps a row in place while it is dragged.
      return hasSameEntries(shown, playlist) ? { ...playlist, entries: shown.entries } : playlist;
    });
  }
}

const hasSameEntries = (a: Playlist, b: Playlist): boolean =>
  a.version === b.version &&
  a.entries.length === b.entries.length &&
  a.entries.every((entry, place) => entry.songId === b.entries[place].songId);

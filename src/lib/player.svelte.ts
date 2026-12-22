import { prepareSong, songUrl, type Song } from "./api";
import { jumpTarget, nextPosition } from "./playback-clock";
import * as queues from "./queue";
import type { Queue } from "./queue";
import { loadVolume, loudness, nudged, saveVolume } from "./volume";

/** Later than this, "previous" starts the song again instead of leaving it. */
const RESTART_AFTER_SECONDS = 3;
/** By then the current song has loaded, and quickly skipped songs are not worth a download. */
const PREPARE_NEXT_AFTER_SECONDS = 5;
const PLAYBACK_FAILED = "This song can’t be played. Check your connection or choose another song.";
const NOTHING: Queue<Song> = queues.EMPTY;

export type Repeat = "off" | "all" | "one";
const AFTER_REPEAT: Record<Repeat, Repeat> = { off: "all", all: "one", one: "off" };

/** Plays a queue of songs. It knows nothing about scans, so they cannot interrupt it. */
export class Player {
  isPlaying = $state(false);
  /** Moves evenly with every frame, unlike the position the browser reports. */
  elapsed = $state(0);
  error = $state("");
  #volume = $state(loadVolume());
  #duration = $state(0);
  #queue = $state.raw(NOTHING);
  #streamUrl = "";
  #preparedKey: number | null = null;
  #isWaitingForData = false;
  #frame = 0;
  readonly #audio: HTMLAudioElement;

  repeat = $state<Repeat>("off");
  isShuffled = $state(false);

  readonly song = $derived(queues.current(this.#queue)?.item);
  readonly upcoming = $derived(queues.upcoming(this.#queue));
  readonly hasNext = $derived(
    queues.hasNext(this.#queue) || (this.repeat === "all" && this.song !== undefined),
  );
  readonly duration = $derived(this.#duration || this.song?.seconds || 0);

  constructor(audio: HTMLAudioElement) {
    this.#audio = audio;
    audio.preload = "auto";
    audio.volume = loudness(this.#volume);
    audio.addEventListener("play", () => {
      this.isPlaying = true;
      this.#followAudio();
    });
    audio.addEventListener("pause", () => (this.isPlaying = false));
    audio.addEventListener("waiting", () => (this.#isWaitingForData = true));
    audio.addEventListener("playing", () => (this.#isWaitingForData = false));
    audio.addEventListener("timeupdate", () => this.#prepareNext());
    audio.addEventListener("durationchange", () => (this.#duration = knownLength(audio.duration)));
    audio.addEventListener("ended", () => this.#continue());
    audio.addEventListener("error", () => this.#fail());
  }

  /** The position of the volume control, from 0 to 1. */
  get volume() {
    return this.#volume;
  }

  set volume(position: number) {
    this.#volume = position;
    this.#audio.volume = loudness(position);
    saveVolume(position);
  }

  changeVolume(step: number) {
    this.volume = nudged(this.volume, step);
  }

  playFrom(songs: readonly Song[], position: number, streamUrl: string) {
    this.#streamUrl = streamUrl;
    const queue = queues.createQueue(songs, position);
    this.#start(this.isShuffled ? queues.shuffle(queue, Math.random) : queue);
  }

  toggle() {
    if (this.isPlaying) this.pause();
    else this.play();
  }

  play() {
    if (this.error) this.#start(this.#queue);
    else if (this.song) this.#play();
  }

  pause() {
    this.#audio.pause();
  }

  next() {
    if (this.hasNext) this.#start(this.#following());
  }

  previous() {
    if (this.elapsed > RESTART_AFTER_SECONDS) this.seek(0);
    else this.#start(queues.previous(this.#queue));
  }

  /** Plays an upcoming song at once. The songs in between count as played. */
  jumpTo(key: number) {
    this.#start(queues.jumpTo(this.#queue, key));
  }

  playNext(song: Song, streamUrl: string) {
    const isIdle = !this.song;
    this.#streamUrl = streamUrl;
    this.#queue = queues.playNext(this.#queue, song);
    if (isIdle) this.#start(this.#queue);
  }

  /** `place` counts from the song that plays next, which is 0. */
  move(key: number, place: number) {
    this.#queue = queues.move(this.#queue, key, place);
  }

  remove(key: number) {
    this.#queue = queues.remove(this.#queue, key);
  }

  toggleShuffle() {
    this.isShuffled = !this.isShuffled;
    this.#queue = this.isShuffled
      ? queues.shuffle(this.#queue, Math.random)
      : queues.unshuffle(this.#queue);
  }

  cycleRepeat() {
    this.repeat = AFTER_REPEAT[this.repeat];
  }

  seek(seconds: number) {
    this.#audio.currentTime = seconds;
    this.elapsed = seconds;
  }

  seekBy(seconds: number) {
    if (this.song) this.seek(jumpTarget(this.elapsed, seconds, this.duration));
  }

  stop() {
    this.#queue = NOTHING;
    this.#reset();
    this.#audio.pause();
    this.#audio.removeAttribute("src");
    this.#audio.load();
  }

  #following(): Queue<Song> {
    return queues.hasNext(this.#queue) ? queues.next(this.#queue) : queues.first(this.#queue);
  }

  #continue() {
    if (this.repeat === "one") this.#start(this.#queue);
    else this.next();
  }

  #start(queue: Queue<Song>) {
    this.#queue = queue;
    this.#preparedKey = null;
    this.#reset();
    if (!this.song) return;
    this.#audio.src = songUrl(this.#streamUrl, this.song.id);
    this.#play();
  }

  #followAudio() {
    cancelAnimationFrame(this.#frame);
    let previous = performance.now();
    const showFrame = (now: number) => {
      if (!this.isPlaying) return;
      const secondsPassed = Math.max(now - previous, 0) / 1000;
      previous = now;
      if (!this.#isWaitingForData) {
        const position = nextPosition(this.elapsed, this.#audio.currentTime, secondsPassed);
        this.elapsed = this.duration > 0 ? Math.min(position, this.duration) : position;
      }
      this.#frame = requestAnimationFrame(showFrame);
    };
    this.#frame = requestAnimationFrame(showFrame);
  }

  #prepareNext() {
    if (!this.hasNext || this.#audio.currentTime < PREPARE_NEXT_AFTER_SECONDS) return;
    const following = queues.current(this.#following());
    if (!following || following.key === this.#preparedKey) return;
    this.#preparedKey = following.key;
    // Without the prepared song, the next one just takes a moment longer to start.
    prepareSong(following.item.id).catch((error) => console.warn("Next song not prepared", error));
  }

  #reset() {
    this.elapsed = 0;
    this.#duration = 0;
    this.error = "";
  }

  #play() {
    this.#audio.play().catch((error: DOMException) => {
      // Choosing another song while one is loading aborts the first one. That is not a failure.
      if (error.name !== "AbortError") this.#fail();
    });
  }

  #fail() {
    if (!this.song) return;
    this.isPlaying = false;
    this.error = PLAYBACK_FAILED;
  }
}

/** Streams of unknown length report NaN or Infinity. */
const knownLength = (seconds: number) => (Number.isFinite(seconds) ? seconds : 0);

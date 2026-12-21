import { prepareSong, songUrl, type Song } from "./api";
import { nextPosition } from "./playback-clock";
import * as queues from "./queue";
import type { Queue } from "./queue";
import { loadVolume, loudness, saveVolume } from "./volume";

/** Later than this, "previous" starts the song again instead of leaving it. */
const RESTART_AFTER_SECONDS = 3;
/** By then the current song has loaded, and quickly skipped songs are not worth a download. */
const PREPARE_NEXT_AFTER_SECONDS = 5;
const PLAYBACK_FAILED = "This song can’t be played. Check your connection or choose another song.";
const NOTHING: Queue<Song> = { items: [], position: 0 };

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
  #isNextPrepared = false;
  #isWaitingForData = false;
  #frame = 0;
  readonly #audio: HTMLAudioElement;

  readonly song = $derived(queues.current(this.#queue));
  readonly hasNext = $derived(queues.hasNext(this.#queue));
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
    audio.addEventListener("ended", () => this.next());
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

  playFrom(songs: readonly Song[], position: number, streamUrl: string) {
    this.#streamUrl = streamUrl;
    this.#start({ items: songs, position });
  }

  toggle() {
    if (this.isPlaying) this.#audio.pause();
    else if (this.error) this.#start(this.#queue);
    else this.#play();
  }

  next() {
    if (this.hasNext) this.#start(queues.next(this.#queue));
  }

  previous() {
    if (this.elapsed > RESTART_AFTER_SECONDS) this.seek(0);
    else this.#start(queues.previous(this.#queue));
  }

  seek(seconds: number) {
    this.#audio.currentTime = seconds;
    this.elapsed = seconds;
  }

  stop() {
    this.#queue = NOTHING;
    this.#reset();
    this.#audio.pause();
    this.#audio.removeAttribute("src");
    this.#audio.load();
  }

  #start(queue: Queue<Song>) {
    this.#queue = queue;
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
    const position = this.#audio.currentTime;
    if (this.#isNextPrepared || position < PREPARE_NEXT_AFTER_SECONDS) return;
    this.#isNextPrepared = true;
    const upcoming = queues.current(queues.next(this.#queue));
    if (!this.hasNext || !upcoming) return;
    // Without the prepared song, the next one just takes a moment longer to start.
    prepareSong(upcoming.id).catch((error) => console.warn("Next song not prepared", error));
  }

  #reset() {
    this.#isNextPrepared = false;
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

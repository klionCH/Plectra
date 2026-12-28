import { untrack } from "svelte";
import { prepareSong, songUrl, type Song } from "./api";
import { songToLoadAhead } from "./load-ahead";
import { STOPPED_AT_START, type Timeline } from "./now-playing";
import { jumpTarget, nextPosition } from "./playback-clock";
import type { Playback } from "./resume";
import * as queues from "./queue";
import type { Queue, Repeat } from "./queue";
import { loadVolume, loudness, nudged, saveVolume } from "./volume";

/** Later than this, "previous" starts the song again instead of leaving it. */
const RESTART_AFTER_SECONDS = 3;
/** By then the current song has loaded, and quickly skipped songs are not worth a download. */
const PREPARE_NEXT_AFTER_SECONDS = 5;
const PLAYBACK_FAILED = "This song can’t be played. Check your connection or choose another song.";
const NOTHING: Queue<Song> = queues.EMPTY;

const AFTER_REPEAT: Record<Repeat, Repeat> = { off: "all", all: "one", one: "off" };

/**
 * Plays a queue of songs. It knows nothing about scans, so they cannot interrupt it.
 *
 * Two audio elements take turns: while one plays, the other loads the next song, so the next song
 * starts the moment the current one ends.
 */
export class Player {
  isPlaying = $state(false);
  /** Moves evenly with every frame, unlike the position the browser reports. */
  elapsed = $state(0);
  error = $state("");
  /** For the system, which moves the position on by itself. `elapsed` changes too often for it. */
  timeline = $state.raw<Timeline>(STOPPED_AT_START);
  #volume = $state(loadVolume());
  #duration = $state(0);
  #queue = $state.raw(NOTHING);
  #streamUrl = "";
  #preparedKey: number | null = null;
  #standbyKey: number | null = null;
  #isWaitingForData = false;
  /** False after a restart, until play is pressed: nothing is downloaded before that. */
  #isLoaded = false;
  #frame = 0;
  /** The element that plays. */
  #audio: HTMLAudioElement;
  /** The element that holds the next song. */
  #standby: HTMLAudioElement;

  repeat = $state<Repeat>("off");
  isShuffled = $state(false);

  readonly song = $derived(queues.current(this.#queue)?.item);
  readonly upcoming = $derived(queues.upcoming(this.#queue));
  readonly hasNext = $derived(
    queues.hasNext(this.#queue) || (this.repeat === "all" && this.song !== undefined),
  );
  readonly duration = $derived(this.#duration || this.song?.seconds || 0);

  /** What it takes to continue later. Reading it does not follow the position. */
  get playback(): Playback {
    const seconds = untrack(() => this.elapsed);
    return { queue: this.#queue, seconds, repeat: this.repeat, isShuffled: this.isShuffled };
  }

  constructor(audio: HTMLAudioElement, standby: HTMLAudioElement) {
    this.#audio = audio;
    this.#standby = standby;
    this.#listenTo(audio);
    this.#listenTo(standby);
  }

  /** The position of the volume control, from 0 to 1. */
  get volume() {
    return this.#volume;
  }

  set volume(position: number) {
    this.#volume = position;
    this.#audio.volume = loudness(position);
    this.#standby.volume = loudness(position);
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

  /** Turns shuffle on and starts with a random song. */
  playShuffled(songs: readonly Song[], streamUrl: string) {
    this.isShuffled = true;
    this.playFrom(songs, Math.floor(Math.random() * songs.length), streamUrl);
  }

  toggle() {
    if (this.isPlaying) this.pause();
    else this.play();
  }

  play() {
    if (this.error) this.#start(this.#queue);
    else if (!this.#isLoaded) this.#start(this.#queue, this.elapsed);
    else if (this.song) this.#play();
  }

  /** Shows a saved playback, paused. Play continues where it stopped. */
  resume(playback: Playback, streamUrl: string) {
    this.stop();
    this.#streamUrl = streamUrl;
    this.#queue = playback.queue;
    this.repeat = playback.repeat;
    this.isShuffled = playback.isShuffled;
    this.elapsed = playback.seconds;
    this.timeline = { seconds: playback.seconds, isMoving: false };
  }

  pause() {
    this.#audio.pause();
  }

  next() {
    if (!this.hasNext) return;
    if (this.#isNextLoaded()) this.#handOver();
    else this.#start(this.#following());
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
    this.timeline = { seconds, isMoving: this.isPlaying && !this.#isWaitingForData };
  }

  seekBy(seconds: number) {
    if (this.song) this.seek(jumpTarget(this.elapsed, seconds, this.duration));
  }

  stop() {
    this.#queue = NOTHING;
    this.#isLoaded = false;
    this.#reset();
    this.#forgetStandby();
    this.#audio.pause();
    this.#audio.removeAttribute("src");
    this.#audio.load();
  }

  /** Events of the element that waits are not about the song that plays. */
  #listenTo(audio: HTMLAudioElement) {
    audio.preload = "auto";
    audio.volume = loudness(this.#volume);
    const whilePlaying = (event: string, action: () => void) =>
      audio.addEventListener(event, () => {
        if (audio === this.#audio) action();
      });
    whilePlaying("play", () => {
      this.isPlaying = true;
      this.#followAudio();
    });
    whilePlaying("pause", () => {
      this.isPlaying = false;
      this.#markTimeline(audio, false);
    });
    whilePlaying("waiting", () => {
      this.#isWaitingForData = true;
      this.#markTimeline(audio, false);
    });
    whilePlaying("playing", () => {
      this.#isWaitingForData = false;
      this.#markTimeline(audio, true);
    });
    whilePlaying("timeupdate", () => this.#prepareNext());
    whilePlaying("durationchange", () => (this.#duration = knownLength(audio.duration)));
    whilePlaying("ended", () => this.#continue());
    whilePlaying("error", () => this.#fail());
  }

  #markTimeline(audio: HTMLAudioElement, isMoving: boolean) {
    this.timeline = { seconds: audio.currentTime, isMoving };
  }

  #following(): Queue<Song> {
    return queues.hasNext(this.#queue) ? queues.next(this.#queue) : queues.first(this.#queue);
  }

  #continue() {
    if (this.repeat === "one") this.#start(this.#queue);
    else this.next();
  }

  /** A media fragment like `#t=42.5` lets the song start at that second. */
  #start(queue: Queue<Song>, fromSeconds = 0) {
    this.#queue = queue;
    this.#preparedKey = null;
    // A new queue numbers its songs anew, so the loaded song could be mistaken for another.
    this.#forgetStandby();
    this.#reset();
    if (!this.song) return;
    const url = songUrl(this.#streamUrl, this.song.id);
    this.#audio.src = fromSeconds > 0 ? `${url}#t=${fromSeconds}` : url;
    this.elapsed = fromSeconds;
    this.timeline = { seconds: fromSeconds, isMoving: false };
    this.#isLoaded = true;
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

  #isNextLoaded(): boolean {
    const following = queues.current(this.#following());
    return following?.key === this.#standbyKey && this.#standby.error === null;
  }

  /** The waiting element already holds the next song, so it starts without loading. */
  #handOver() {
    const finished = this.#audio;
    this.#audio = this.#standby;
    this.#standby = finished;
    this.#queue = this.#following();
    this.#preparedKey = null;
    this.#forgetStandby();
    this.#reset();
    // It learned its length while it waited, when nobody listened.
    this.#duration = knownLength(this.#audio.duration);
    this.#isWaitingForData = false;
    this.#play();
  }

  #forgetStandby() {
    this.#standbyKey = null;
    this.#standby.pause();
    this.#standby.removeAttribute("src");
    this.#standby.load();
  }

  #loadAhead() {
    const secondsLeft = this.duration - this.#audio.currentTime;
    const following = this.hasNext ? queues.current(this.#following()) : undefined;
    const song = songToLoadAhead(following, this.#standbyKey, secondsLeft);
    if (!song) return;
    this.#standbyKey = song.key;
    this.#standby.src = songUrl(this.#streamUrl, song.item.id);
  }

  #prepareNext() {
    this.#loadAhead();
    if (!this.hasNext || this.#audio.currentTime < PREPARE_NEXT_AFTER_SECONDS) return;
    const following = queues.current(this.#following());
    if (!following || following.key === this.#preparedKey) return;
    this.#preparedKey = following.key;
    // Without the prepared song, the next one just takes a moment longer to start.
    prepareSong(following.item.id).catch((error) => console.warn("Next song not prepared", error));
  }

  #reset() {
    this.elapsed = 0;
    this.timeline = STOPPED_AT_START;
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

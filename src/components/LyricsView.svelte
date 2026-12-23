<script lang="ts">
  import { onMount } from "svelte";
  import { MediaQuery } from "svelte/reactivity";
  import type { Lyrics } from "../lib/api";
  import { glideTo } from "../lib/glide";
  import { currentLineIndex } from "../lib/lyrics";

  /** Matches --dur-long in tokens.css, so scrolling and fading end together. */
  const GLIDE_MS = 420;

  let {
    lyrics,
    seconds,
    onSeek,
  }: { lyrics: Lyrics; seconds: number; onSeek: (seconds: number) => void } = $props();

  const reducedMotion = new MediaQuery("prefers-reduced-motion: reduce");
  let box: HTMLElement;
  let stopGlide = () => {};

  const current = $derived(lyrics.kind === "timed" ? currentLineIndex(lyrics.lines, seconds) : -1);

  $effect(() => {
    void current;
    follow(!reducedMotion.current);
  });

  // The box grows and shrinks with the player. The line being sung moves along with it.
  onMount(() => {
    const observer = new ResizeObserver(() => follow(false));
    observer.observe(box);
    return () => {
      observer.disconnect();
      stopGlide();
    };
  });

  /** Before the first line, the lyrics wait at the top. */
  function follow(isGliding: boolean) {
    const line = box.querySelector<HTMLElement>("[aria-current]");
    stopGlide();
    const top = line ? Math.max(targetTop(line), 0) : 0;
    if (isGliding) stopGlide = glideTo(box, top, GLIDE_MS);
    else box.scrollTop = top;
  }

  /**
   * Small lyrics show the line being sung at the top. Large ones start at the top and keep the line
   * in the middle once it gets there. The player's --expanded runs from 0 to 1 between the two.
   */
  function targetTop(line: HTMLElement): number {
    const expanded = Number(getComputedStyle(box).getPropertyValue("--expanded")) || 0;
    return line.offsetTop - (expanded * (box.clientHeight - line.offsetHeight)) / 2;
  }
</script>

<!-- Focusable, so the keyboard can scroll long lyrics too. -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<div class="lyrics" role="region" aria-label="Lyrics" tabindex="0" bind:this={box}>
  {#if lyrics.kind === "timed"}
    <ol class="lyrics__lines">
      {#each lyrics.lines as line, index (index)}
        <li>
          <button
            type="button"
            class="lyrics__line"
            aria-current={index === current ? "true" : undefined}
            style:--distance={Math.abs(index - current)}
            onclick={() => onSeek(line.seconds)}
          >
            {line.text}
          </button>
        </li>
      {/each}
    </ol>
  {:else if lyrics.kind === "plain"}
    <p class="lyrics__text">{lyrics.text}</p>
  {/if}
</div>

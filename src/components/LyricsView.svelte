<script lang="ts">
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

  const current = $derived(lyrics.kind === "timed" ? currentLineIndex(lyrics.lines, seconds) : -1);

  // Keeps the line being sung in the middle of the box.
  $effect(() => {
    const line = box.querySelector<HTMLElement>("[aria-current]");
    if (current < 0 || !line) return;
    const top = line.offsetTop - (box.clientHeight - line.offsetHeight) / 2;
    if (reducedMotion.current) box.scrollTop = top;
    else return glideTo(box, top, GLIDE_MS);
  });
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

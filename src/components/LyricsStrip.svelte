<script lang="ts">
  import type { Lyrics } from "../lib/api";
  import { currentLineIndex } from "../lib/lyrics";

  /** `isHidden` keeps the room, so the controls below do not move. */
  let { lyrics, seconds, isHidden }: { lyrics: Lyrics; seconds: number; isHidden: boolean } =
    $props();

  const lines = $derived(lyrics.kind === "timed" ? lyrics.lines : []);
  const current = $derived(currentLineIndex(lines, seconds));
</script>

<!-- Hidden from screen readers: the full lyrics view offers the same without a change every line. -->
<div class={["lyrics-strip", { "is-hidden": isHidden }]} aria-hidden="true">
  <ol class="lyrics-strip__lines" style:--current={current}>
    {#each lines as line, index (index)}
      <li
        class={["lyrics-strip__line", { "is-current": index === current }]}
        style:--distance={Math.abs(index - current)}
      >
        {line.text}
      </li>
    {/each}
  </ol>
</div>

<script lang="ts">
  import type { Lyrics } from "../lib/api";
  import { currentLineIndex, nearbyLines } from "../lib/lyrics";

  /** `isHidden` keeps the room, so the controls below do not move. */
  let { lyrics, seconds, isHidden }: { lyrics: Lyrics; seconds: number; isHidden: boolean } =
    $props();

  const lines = $derived(lyrics.kind === "timed" ? lyrics.lines : []);
  const current = $derived(currentLineIndex(lines, seconds));
  const nearby = $derived(nearbyLines(lines, current));
</script>

<!-- Hidden from screen readers: the full lyrics view offers the same without a change every line. -->
<div class={["lyrics-strip", { "is-hidden": isHidden }]} aria-hidden="true">
  {#key current}
    <p class="lyrics-strip__line">{nearby.previous}</p>
    <p class="lyrics-strip__line lyrics-strip__current">{nearby.current}</p>
    <p class="lyrics-strip__line">{nearby.next}</p>
  {/key}
</div>

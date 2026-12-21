<script lang="ts">
  import type { Player } from "../lib/player.svelte";
  import { formatTime } from "../lib/time";
  import Slider from "./Slider.svelte";

  let { player }: { player: Player } = $props();

  const KEY_STEP_SECONDS = 5;
</script>

<div class="seek">
  <span class="seek__time">{formatTime(player.elapsed)}</span>
  <Slider
    label="Position"
    value={player.elapsed}
    max={player.duration}
    keyStep={KEY_STEP_SECONDS}
    format={formatTime}
    onChange={(seconds) => player.seek(seconds)}
  />
  <span class="seek__time">{formatTime(player.duration)}</span>
</div>

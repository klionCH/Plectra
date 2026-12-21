<script lang="ts">
  import type { Player } from "../lib/player.svelte";
  import Icon from "./Icon.svelte";
  import Slider from "./Slider.svelte";

  let { player }: { player: Player } = $props();

  const KEY_STEP = 0.05;
  const setVolume = (position: number) => (player.volume = position);
</script>

<div class="volume">
  <Icon name="volume" />
  <Slider
    label="Volume"
    value={player.volume}
    max={1}
    keyStep={KEY_STEP}
    format={(position) => `${Math.round(position * 100)}%`}
    onChange={setVolume}
    onDrag={setVolume}
  />
</div>

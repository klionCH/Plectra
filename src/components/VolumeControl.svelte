<script lang="ts">
  import type { Player } from "../lib/player.svelte";
  import { VOLUME_KEY_STEP } from "../lib/volume";
  import Icon from "./Icon.svelte";
  import Slider from "./Slider.svelte";

  let { player }: { player: Player } = $props();

  const setVolume = (position: number) => (player.volume = position);
</script>

<div class="volume">
  <Icon name="volume" />
  <Slider
    label="Volume"
    value={player.volume}
    max={1}
    keyStep={VOLUME_KEY_STEP}
    format={(position) => `${Math.round(position * 100)}%`}
    onChange={setVolume}
    onDrag={setVolume}
  />
</div>

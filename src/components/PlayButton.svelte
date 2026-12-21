<script lang="ts">
  import type { Player } from "../lib/player.svelte";
  import Icon from "./Icon.svelte";

  let { player }: { player: Player } = $props();
</script>

<button
  type="button"
  class="icon-button icon-button--primary"
  aria-label={player.isPlaying ? "Pause" : "Play"}
  disabled={!player.song}
  onclick={() => player.toggle()}
>
  <Icon name={player.isPlaying ? "pause" : "play"} />
</button>

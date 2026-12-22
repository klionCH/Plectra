<script lang="ts">
  import type { Player } from "../lib/player.svelte";
  import { SHORTCUT_NAMES } from "../lib/shortcuts";
  import Icon from "./Icon.svelte";

  let { player }: { player: Player } = $props();
</script>

<button
  type="button"
  class="icon-button icon-button--primary"
  aria-label={player.isPlaying ? "Pause" : "Play"}
  title={`${player.isPlaying ? "Pause" : "Play"} (${SHORTCUT_NAMES.toggle})`}
  disabled={!player.song}
  onclick={() => player.toggle()}
>
  <Icon name={player.isPlaying ? "pause" : "play"} />
</button>

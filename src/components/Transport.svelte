<script lang="ts">
  import type { Player } from "../lib/player.svelte";
  import Icon from "./Icon.svelte";
  import PlayButton from "./PlayButton.svelte";

  let { player }: { player: Player } = $props();
</script>

<div class="transport">
  <button
    type="button"
    class="icon-button"
    aria-label="Previous song"
    disabled={!player.song}
    onclick={() => player.previous()}
  >
    <Icon name="previous" />
  </button>
  <PlayButton {player} />
  <button
    type="button"
    class="icon-button"
    aria-label="Next song"
    disabled={!player.hasNext}
    onclick={() => player.next()}
  >
    <Icon name="next" />
  </button>
</div>

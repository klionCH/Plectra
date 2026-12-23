<script lang="ts">
  import type { Player } from "../lib/player.svelte";
  import type { Repeat } from "../lib/queue";
  import { keysFor } from "../lib/shortcuts";
  import Icon from "./Icon.svelte";
  import PlayButton from "./PlayButton.svelte";

  let { player }: { player: Player } = $props();

  const REPEAT_LABELS: Record<Repeat, string> = {
    off: "Repeat is off",
    all: "Repeating all songs",
    one: "Repeating this song",
  };
</script>

<div class="transport">
  <button
    type="button"
    class="icon-button toggle transport__extra"
    aria-label="Shuffle"
    title="Shuffle"
    aria-pressed={player.isShuffled}
    onclick={() => player.toggleShuffle()}
  >
    <Icon name="shuffle" />
  </button>
  <button
    type="button"
    class="icon-button transport__extra"
    aria-label="Previous song"
    title={`Previous song (${keysFor("previous")})`}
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
    title={`Next song (${keysFor("next")})`}
    disabled={!player.hasNext}
    onclick={() => player.next()}
  >
    <Icon name="next" />
  </button>
  <button
    type="button"
    class="icon-button toggle transport__extra"
    aria-label={REPEAT_LABELS[player.repeat]}
    title={REPEAT_LABELS[player.repeat]}
    aria-pressed={player.repeat !== "off"}
    onclick={() => player.cycleRepeat()}
  >
    <Icon name={player.repeat === "one" ? "repeatOne" : "repeat"} />
  </button>
</div>

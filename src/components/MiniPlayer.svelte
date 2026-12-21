<script lang="ts">
  import { coverUrl } from "../lib/api";
  import { artistName } from "../lib/artists";
  import type { Player } from "../lib/player.svelte";
  import { QUEUE_LINK } from "../lib/routes";
  import Cover from "./Cover.svelte";
  import Icon from "./Icon.svelte";
  import SeekBar from "./SeekBar.svelte";
  import Transport from "./Transport.svelte";
  import VolumeControl from "./VolumeControl.svelte";

  type Props = { player: Player; streamUrl: string; onOpen: () => void };
  let { player, streamUrl, onOpen }: Props = $props();

  const progress = $derived(player.duration > 0 ? player.elapsed / player.duration : 0);
</script>

<section class="mini glass" aria-label="Player">
  <span class="mini__progress" style:--filled={progress}></span>
  {#if player.song}
    <button type="button" class="mini__song" aria-label="Open player" onclick={onOpen}>
      <Cover url={coverUrl(streamUrl, player.song.albumId)} title={player.song.title} />
      {#if player.error}
        <span class="mini__error" role="alert">{player.error}</span>
      {:else}
        <span class="mini__text">
          <span class="mini__title">{player.song.title}</span>
          <span class="mini__artist">{artistName(player.song)}</span>
        </span>
      {/if}
    </button>
  {:else}
    <p class="mini__song mini__artist">Choose a song to play</p>
  {/if}
  <div class="mini__controls">
    <SeekBar {player} />
    <Transport {player} />
  </div>
  <div class="mini__side">
    <a class="icon-button" href={QUEUE_LINK} aria-label="Up next" title="Up next">
      <Icon name="queue" />
    </a>
    <VolumeControl {player} />
  </div>
</section>

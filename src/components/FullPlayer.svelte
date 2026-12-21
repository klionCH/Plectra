<script lang="ts">
  import { onMount } from "svelte";
  import { coverUrl, type Album } from "../lib/api";
  import { artistName } from "../lib/artists";
  import { closeOnBack, overlayClosed } from "../lib/overlay";
  import type { Player } from "../lib/player.svelte";
  import { QUEUE_LINK } from "../lib/routes";
  import Cover from "./Cover.svelte";
  import Icon from "./Icon.svelte";
  import SeekBar from "./SeekBar.svelte";
  import Transport from "./Transport.svelte";
  import VolumeControl from "./VolumeControl.svelte";

  type Props = {
    player: Player;
    album: Album | undefined;
    streamUrl: string;
    onClose: () => void;
  };
  let { player, album, streamUrl, onClose }: Props = $props();

  let dialog: HTMLDialogElement;

  onMount(() => {
    dialog.showModal();
    return closeOnBack(() => dialog.close());
  });

  async function showQueue(event: MouseEvent) {
    event.preventDefault();
    dialog.close();
    await overlayClosed();
    location.hash = QUEUE_LINK;
  }
</script>

<dialog class="player glass" aria-label="Player" bind:this={dialog} onclose={onClose}>
  <div class="player__bar">
    <a
      class="icon-button"
      href={QUEUE_LINK}
      aria-label="Up next"
      title="Up next"
      onclick={showQueue}
    >
      <Icon name="queue" />
    </a>
    <button
      type="button"
      class="icon-button"
      aria-label="Close player"
      onclick={() => dialog.close()}
    >
      <Icon name="close" />
    </button>
  </div>
  {#if player.song}
    <Cover url={coverUrl(streamUrl, player.song.albumId)} title={player.song.title} />
    <div class="player__panel">
      <div class="player__song">
        <h2 class="player__title">{player.song.title}</h2>
        <p class="player__line">{artistName(player.song)}</p>
        <p class="player__line player__album">{album?.title ?? ""}</p>
      </div>
      <SeekBar {player} />
      <Transport {player} />
      <VolumeControl {player} />
      <p class="player__error" role="alert">{player.error}</p>
    </div>
  {/if}
</dialog>

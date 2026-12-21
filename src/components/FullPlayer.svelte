<script lang="ts">
  import { onMount } from "svelte";
  import { coverUrl, type Album } from "../lib/api";
  import { artistName } from "../lib/artists";
  import type { Player } from "../lib/player.svelte";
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

  onMount(() => dialog.showModal());
</script>

<dialog class="player glass" aria-label="Player" bind:this={dialog} onclose={onClose}>
  <button
    type="button"
    class="icon-button player__close"
    aria-label="Close player"
    onclick={() => dialog.close()}
  >
    <Icon name="close" />
  </button>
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

<script lang="ts">
  import { onMount } from "svelte";
  import { coverUrl, lyrics as loadLyrics, type Album, type Lyrics } from "../lib/api";
  import { artistName } from "../lib/artists";
  import { closeOnBack } from "../lib/overlay";
  import type { Player } from "../lib/player.svelte";
  import Cover from "./Cover.svelte";
  import Icon from "./Icon.svelte";
  import LyricsView from "./LyricsView.svelte";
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

  const NO_LYRICS: Lyrics = { kind: "none" };

  let dialog: HTMLDialogElement;
  let lyrics = $state.raw<Lyrics>(NO_LYRICS);
  let isShowingLyrics = $state(true);
  /** Large lyrics shrink the cover to a thumbnail beside the song. */
  let isLarge = $state(false);
  let songHeight = $state(0);
  const hasLyrics = $derived(lyrics.kind !== "none");
  const areLyricsShown = $derived(isShowingLyrics && hasLyrics);
  const isExpanded = $derived(isLarge && areLyricsShown);

  $effect(() => {
    const song = player.song?.id;
    lyrics = NO_LYRICS;
    if (song !== undefined) void showLyricsOf(song);
  });

  async function showLyricsOf(song: number) {
    try {
      const loaded = await loadLyrics(song);
      if (player.song?.id === song) lyrics = loaded;
    } catch (error) {
      console.warn("Lyrics could not be loaded", song, error);
    }
  }

  onMount(() => {
    dialog.showModal();
    return closeOnBack(() => dialog.close());
  });
</script>

<dialog
  class={["player glass", { "is-expanded": isExpanded }]}
  style:--song-height="{songHeight}px"
  aria-label="Player"
  bind:this={dialog}
  onclose={onClose}
>
  <div class="player__bar">
    <button
      type="button"
      class="icon-button"
      aria-label="Close player"
      onclick={() => dialog.close()}
    >
      <Icon name="close" />
    </button>
    {#if hasLyrics && !isExpanded}
      <button
        type="button"
        class="icon-button toggle player__lyrics-toggle"
        aria-label="Lyrics"
        title="Lyrics"
        aria-pressed={isShowingLyrics}
        onclick={() => (isShowingLyrics = !isShowingLyrics)}
      >
        <Icon name="lyrics" />
      </button>
    {/if}
  </div>
  {#if player.song}
    <div class="player__body">
      <div class="player__now">
        <Cover url={coverUrl(streamUrl, player.song.albumId)} title={player.song.title} />
        <div class="player__song" bind:clientHeight={songHeight}>
          <h2 class="player__title">{player.song.title}</h2>
          <p class="player__line">{artistName(player.song)}</p>
          <p class="player__line player__album">{album?.title ?? ""}</p>
        </div>
      </div>
      <div class="player__lyrics">
        {#if areLyricsShown}
          <LyricsView {lyrics} seconds={player.elapsed} onSeek={(seconds) => player.seek(seconds)} />
          <button
            type="button"
            class="icon-button player__resize"
            aria-label={isExpanded ? "Smaller lyrics" : "Larger lyrics"}
            title={isExpanded ? "Smaller lyrics" : "Larger lyrics"}
            onclick={() => (isLarge = !isExpanded)}
          >
            <Icon name={isExpanded ? "collapse" : "expand"} />
          </button>
        {/if}
      </div>
      <div class="player__controls">
        <SeekBar {player} />
        <Transport {player} />
        <VolumeControl {player} />
        <p class="player__error" role="alert">{player.error}</p>
      </div>
    </div>
  {/if}
</dialog>

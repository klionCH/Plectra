<script lang="ts">
  import { onMount } from "svelte";
  import { coverUrl, lyrics as loadLyrics, type Album, type Lyrics } from "../lib/api";
  import { artistName } from "../lib/artists";
  import { closeOnBack } from "../lib/overlay";
  import type { Player } from "../lib/player.svelte";
  import Cover from "./Cover.svelte";
  import Icon from "./Icon.svelte";
  import LyricsStrip from "./LyricsStrip.svelte";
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
  /** Stays on for the next songs, which show their cover only if they have no lyrics. */
  let isShowingLyrics = $state(false);
  const hasLyrics = $derived(lyrics.kind !== "none");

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

<dialog class="player glass" aria-label="Player" bind:this={dialog} onclose={onClose}>
  <div class="player__bar">
    <button
      type="button"
      class="icon-button"
      aria-label="Close player"
      onclick={() => dialog.close()}
    >
      <Icon name="close" />
    </button>
    {#if hasLyrics}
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
    {#if isShowingLyrics && hasLyrics}
      <LyricsView {lyrics} seconds={player.elapsed} onSeek={(seconds) => player.seek(seconds)} />
    {:else}
      <Cover url={coverUrl(streamUrl, player.song.albumId)} title={player.song.title} />
    {/if}
    <div class="player__panel">
      <div class="player__song">
        <h2 class="player__title">{player.song.title}</h2>
        <p class="player__line">{artistName(player.song)}</p>
        <p class="player__line player__album">{album?.title ?? ""}</p>
      </div>
      <LyricsStrip {lyrics} seconds={player.elapsed} isHidden={isShowingLyrics} />
      <SeekBar {player} />
      <Transport {player} />
      <VolumeControl {player} />
      <p class="player__error" role="alert">{player.error}</p>
    </div>
  {/if}
</dialog>

<script lang="ts">
  import type { Song } from "../lib/api";
  import { artistName } from "../lib/artists";
  import { formatTime } from "../lib/time";
  import PlayNextButton from "./PlayNextButton.svelte";

  type Props = {
    songs: Song[];
    playingId: number | undefined;
    /** What stands in front of the title, such as the track number. */
    leading?: (song: Song) => string;
    onPlay: (position: number) => void;
    onPlayNext: (song: Song) => void;
  };
  let { songs, playingId, leading, onPlay, onPlayNext }: Props = $props();
</script>

<ul class="rows">
  {#each songs as song, position (song.id)}
    <li class="song-entry">
      <button
        type="button"
        class={["row", "song", { "has-leading": leading }]}
        aria-current={song.id === playingId ? "true" : undefined}
        onclick={() => onPlay(position)}
      >
        {#if leading}
          <span class="song__leading">{leading(song)}</span>
        {/if}
        <span class="song__title">{song.title}</span>
        <span class="song__artist">{artistName(song)}</span>
        <span class="song__time">{song.seconds === null ? "" : formatTime(song.seconds)}</span>
      </button>
      <PlayNextButton title={song.title} onPlayNext={() => onPlayNext(song)} />
    </li>
  {/each}
</ul>

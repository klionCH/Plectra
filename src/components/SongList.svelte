<script lang="ts">
  import type { Song } from "../lib/api";
  import { artistName } from "../lib/artists";
  import { formatTime } from "../lib/time";
  import Icon from "./Icon.svelte";
  import SongMenu from "./SongMenu.svelte";

  type Props = {
    songs: Song[];
    playingId: number | undefined;
    /** What stands in front of the title, such as the track number. */
    leading?: (song: Song) => string;
    onPlay: (position: number) => void;
    onPlayNext: (song: Song) => void;
    onAdd: (songs: Song[]) => void;
  };
  let { songs, playingId, leading, onPlay, onPlayNext, onAdd }: Props = $props();

  let menu: SongMenu;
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
      <button
        type="button"
        class="icon-button song-entry__more"
        aria-label={`More for ${song.title}`}
        aria-haspopup="true"
        onclick={(event) => menu.open(song, event.currentTarget)}
      >
        <Icon name="more" />
      </button>
    </li>
  {/each}
</ul>
<SongMenu
  bind:this={menu}
  actions={[
    { label: "Play next", run: onPlayNext },
    { label: "Add to playlist", run: (song) => onAdd([song]) },
  ]}
/>

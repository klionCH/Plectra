<script lang="ts">
  import type { Song } from "../lib/api";
  import { artistName } from "../lib/artists";
  import { formatTime } from "../lib/time";
  import ArtistLink from "./ArtistLink.svelte";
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

<ul class={["rows", { "rows--plain": leading }]}>
  {#each songs as song, position (song.id)}
    {const isPlaying = $derived(song.id === playingId)}
    <li class="song-entry">
      <div
        class={["row", "song", "stretch", { "has-leading": leading }]}
        aria-current={isPlaying ? "true" : undefined}
      >
        <button
          type="button"
          class="stretch__target"
          aria-label={`Play ${song.title} by ${artistName(song)}`}
          aria-current={isPlaying ? "true" : undefined}
          onclick={() => onPlay(position)}
        ></button>
        {#if leading}
          <span class="song__leading" aria-hidden="true">{isPlaying ? ">" : leading(song)}</span>
          <span class="entry__text">
            <span class="song__title">{song.title}</span>
            <ArtistLink class="entry__artist" name={artistName(song)} />
          </span>
        {:else}
          <span class="song__title">{song.title}</span>
          <ArtistLink class="song__artist" name={artistName(song)} />
        {/if}
        <span class="song__time">{song.seconds === null ? "" : formatTime(song.seconds)}</span>
      </div>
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

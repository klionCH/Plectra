<script lang="ts">
  import { coverUrl, type Album } from "../lib/api";
  import { artistName } from "../lib/artists";
  import { albumLink } from "../lib/routes";
  import Cover from "./Cover.svelte";
  import Icon from "./Icon.svelte";

  type Props = {
    albums: Album[];
    streamUrl: string;
    /** The album of the song in the player. Its button stays visible and pauses it. */
    loadedAlbumId: number | undefined;
    isPlaying: boolean;
    onPlay: (album: Album) => void;
    onToggle: () => void;
  };
  let { albums, streamUrl, loadedAlbumId, isPlaying, onPlay, onToggle }: Props = $props();

  const isPausable = (album: Album) => album.id === loadedAlbumId && isPlaying;
</script>

<ul class="albums">
  {#each albums as album (album.id)}
    {const isLoaded = $derived(album.id === loadedAlbumId)}
    <li class="album">
      <button
        type="button"
        class={["album__cover", { "is-loaded": isLoaded }]}
        aria-label={`${isPausable(album) ? "Pause" : "Play"} ${album.title}`}
        onclick={() => (isLoaded ? onToggle() : onPlay(album))}
      >
        <Cover url={coverUrl(streamUrl, album.id)} title={album.title} />
        <span class="album__play">
          <Icon name={isPausable(album) ? "pause" : "play"} />
        </span>
      </button>
      <a class="album__text" href={albumLink(album.id)}>
        <span class="album__title">{album.title}</span>
        <span class="album__artist">{artistName(album)}</span>
      </a>
    </li>
  {/each}
</ul>

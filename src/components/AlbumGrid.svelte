<script lang="ts">
  import { coverUrl, type Album } from "../lib/api";
  import { artistName } from "../lib/artists";
  import { albumLink } from "../lib/routes";
  import Cover from "./Cover.svelte";
  import Icon from "./Icon.svelte";

  type Props = { albums: Album[]; streamUrl: string; onPlay: (album: Album) => void };
  let { albums, streamUrl, onPlay }: Props = $props();
</script>

<ul class="albums">
  {#each albums as album (album.id)}
    <li class="album">
      <button
        type="button"
        class="album__cover"
        aria-label={`Play ${album.title}`}
        onclick={() => onPlay(album)}
      >
        <Cover url={coverUrl(streamUrl, album.id)} title={album.title} />
        <span class="album__play"><Icon name="play" /></span>
      </button>
      <a class="album__text" href={albumLink(album.id)}>
        <span class="album__title">{album.title}</span>
        <span class="album__artist">{artistName(album)}</span>
      </a>
    </li>
  {/each}
</ul>

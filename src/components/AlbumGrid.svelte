<script lang="ts">
  import { coverUrl, type Album } from "../lib/api";
  import { artistName } from "../lib/artists";
  import { albumLink } from "../lib/routes";
  import Cover from "./Cover.svelte";

  let { albums, streamUrl }: { albums: Album[]; streamUrl: string } = $props();
</script>

<ul class="albums">
  {#each albums as album (album.id)}
    <li>
      <a class="album" href={albumLink(album.id)}>
        <Cover url={coverUrl(streamUrl, album.id)} title={album.title} />
        <span class="album__title">{album.title}</span>
        <span class="album__artist">{artistName(album)}</span>
      </a>
    </li>
  {/each}
</ul>

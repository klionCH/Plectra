<script lang="ts">
  import { coverUrl, type Album } from "../lib/api";
  import { groupByArtist } from "../lib/artists";
  import { artistLink } from "../lib/routes";
  import Cover from "./Cover.svelte";

  let { albums, streamUrl }: { albums: Album[]; streamUrl: string } = $props();

  const artists = $derived(groupByArtist(albums));
</script>

<ul class="rows">
  {#each artists as artist (artist.name)}
    <li>
      <a class="row artist" href={artistLink(artist.name)}>
        <Cover url={coverUrl(streamUrl, artist.albums[0].id)} title={artist.name} />
        <span class="artist__name">{artist.name}</span>
        <span class="artist__count">
          {artist.albums.length === 1 ? "1 album" : `${artist.albums.length} albums`}
        </span>
      </a>
    </li>
  {/each}
</ul>

<script lang="ts">
  import { coverUrl } from "../lib/api";
  import { mosaicAlbums } from "../lib/playlist-entries";
  import Cover from "./Cover.svelte";

  /** `albums` are the albums of the songs, in order; repeats are fine. */
  let { albums, streamUrl, title }: { albums: number[]; streamUrl: string; title: string } =
    $props();

  const shown = $derived(mosaicAlbums(albums));
</script>

{#if shown.length > 1}
  <span class="mosaic">
    {#each shown as album, place (place)}
      <Cover url={coverUrl(streamUrl, album)} {title} />
    {/each}
  </span>
{:else}
  <Cover url={shown.length === 1 ? coverUrl(streamUrl, shown[0]) : ""} {title} />
{/if}

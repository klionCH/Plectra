<script lang="ts">
  import type { Playlist } from "../lib/api";
  import Icon from "./Icon.svelte";
  import PlaylistList from "./PlaylistList.svelte";

  type Props = {
    playlists: Playlist[];
    /** The playlist shown beside the list, on wide windows. */
    chosen: string | undefined;
    streamUrl: string;
    albumsOf: (playlist: Playlist) => number[];
    /** Opens a playlist. Without it, the links lead to their own pages. */
    onChoose?: (file: string) => void;
    onCreate: () => void;
  };
  let { playlists, chosen, streamUrl, albumsOf, onChoose, onCreate }: Props = $props();
</script>

<div class="playlists__heading">
  <h2 class="playlists__title">Your playlists</h2>
  <button
    type="button"
    class="icon-button"
    aria-label="New playlist"
    title="New playlist"
    onclick={onCreate}
  >
    <Icon name="add" />
  </button>
</div>
<PlaylistList {playlists} {chosen} {streamUrl} {albumsOf} {onChoose} />

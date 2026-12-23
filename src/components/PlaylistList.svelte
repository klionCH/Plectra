<script lang="ts">
  import type { Playlist } from "../lib/api";
  import { songCount } from "../lib/playlist-entries";
  import { playlistLink } from "../lib/routes";
  import CoverMosaic from "./CoverMosaic.svelte";

  type Props = {
    playlists: Playlist[];
    /** The playlist shown beside the list, on wide windows. */
    chosen: string | undefined;
    streamUrl: string;
    albumsOf: (playlist: Playlist) => number[];
    /** Opens a playlist. Without it, the links lead to their own pages. */
    onChoose?: (file: string) => void;
  };
  let { playlists, chosen, streamUrl, albumsOf, onChoose }: Props = $props();

  function choose(event: MouseEvent, file: string) {
    if (!onChoose) return;
    event.preventDefault();
    onChoose(file);
  }
</script>

<ul class="rows">
  {#each playlists as playlist (playlist.file)}
    <li>
      <a
        class="row playlist"
        href={playlistLink(playlist.file)}
        aria-current={playlist.file === chosen ? "page" : undefined}
        onclick={(event) => choose(event, playlist.file)}
      >
        <CoverMosaic albums={albumsOf(playlist)} {streamUrl} title={playlist.name} />
        <span class="playlist__text">
          <span class="playlist__name">{playlist.name}</span>
          <span class="playlist__count">{songCount(playlist.entries.length)}</span>
        </span>
      </a>
    </li>
  {/each}
</ul>

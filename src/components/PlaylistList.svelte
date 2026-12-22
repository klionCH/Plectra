<script lang="ts">
  import type { Playlist } from "../lib/api";
  import { songCount } from "../lib/playlist-entries";
  import { playlistLink } from "../lib/routes";

  let { playlists }: { playlists: Playlist[] } = $props();
</script>

<ul class="rows rows--inset">
  {#each playlists as playlist (playlist.file)}
    <li>
      <a class="row playlist" href={playlistLink(playlist.file)}>
        <span>{playlist.name}</span>
        <span class="playlist__count">{songCount(playlist.entries.length)}</span>
      </a>
    </li>
  {/each}
</ul>

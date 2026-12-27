<script lang="ts">
  import type { Playlist } from "../lib/api";
  import { songCount } from "../lib/playlist-entries";
  import CoverMosaic from "./CoverMosaic.svelte";
  import Icon from "./Icon.svelte";

  type Props = {
    playlists: Playlist[];
    /** The files of the chosen playlists. */
    chosen: Set<string>;
    streamUrl: string;
    albumsOf: (playlist: Playlist) => number[];
    onChange: (chosen: Set<string>) => void;
    onCreate: () => void;
  };
  let { playlists, chosen, streamUrl, albumsOf, onChange, onCreate }: Props = $props();

  function toggle(file: string, isChosen: boolean) {
    const next = new Set(chosen);
    if (isChosen) next.add(file);
    else next.delete(file);
    onChange(next);
  }
</script>

<ul class="choices">
  <li>
    <button type="button" class="row choice" onclick={onCreate}>
      <span class="choice__new"><Icon name="add" /></span>
      New playlist
    </button>
  </li>
  {#each playlists as playlist (playlist.file)}
    <li>
      <label class="row choice">
        <CoverMosaic albums={albumsOf(playlist)} {streamUrl} title={playlist.name} />
        <span class="choice__text">
          <span class="choice__name">{playlist.name}</span>
          <span class="choice__count">{songCount(playlist.entries.length)}</span>
        </span>
        <input
          type="checkbox"
          class="visually-hidden"
          checked={chosen.has(playlist.file)}
          onchange={(event) => toggle(playlist.file, event.currentTarget.checked)}
        />
        <span class="check" aria-hidden="true"><Icon name="done" /></span>
      </label>
    </li>
  {/each}
</ul>

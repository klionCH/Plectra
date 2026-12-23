<script lang="ts">
  import type { Snippet } from "svelte";
  import PlaylistList from "../components/PlaylistList.svelte";
  import type { Playlist } from "../lib/api";

  type Props = {
    playlists: Playlist[];
    /** False until the playlists were read once, so "none" is not shown too early. */
    isChecked: boolean;
    /** The playlist in the address. Wide windows show the first one if there is none. */
    file: string | undefined;
    isWide: boolean;
    streamUrl: string;
    albumsOf: (playlist: Playlist) => number[];
    onChoose: (file: string) => void;
    onCreate: () => void;
    page: Snippet<[Playlist]>;
  };
  let {
    playlists,
    isChecked,
    file,
    isWide,
    streamUrl,
    albumsOf,
    onChoose,
    onCreate,
    page,
  }: Props = $props();

  const shown = $derived(
    file ? playlists.find((playlist) => playlist.file === file) : isWide ? playlists[0] : undefined,
  );
</script>

<h1 class="visually-hidden">Playlists</h1>
{#if playlists.length === 0}
  {#if isChecked}
    <div class="playlists-empty">
      <button type="button" class="button button--primary" onclick={onCreate}>New playlist</button>
    </div>
  {/if}
{:else}
  <div class="playlists">
    <div class="playlists__side">
      <button type="button" class="button button--secondary" onclick={onCreate}>
        New playlist
      </button>
      <PlaylistList
        {playlists}
        chosen={shown?.file}
        {streamUrl}
        {albumsOf}
        onChoose={isWide ? onChoose : undefined}
      />
    </div>
    {#if shown}
      <section class="playlists__page" aria-label={shown.name}>
        {@render page(shown)}
      </section>
    {/if}
  </div>
{/if}

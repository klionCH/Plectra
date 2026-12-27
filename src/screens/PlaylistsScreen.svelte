<script lang="ts">
  import type { Snippet } from "svelte";
  import PlaylistNav from "../components/PlaylistNav.svelte";
  import type { Playlist } from "../lib/api";

  type Props = {
    playlists: Playlist[];
    /** False until the playlists were read once, so "none" is not shown too early. */
    isChecked: boolean;
    /** Wide windows list the playlists in the sidebar and show this one here. */
    shown: Playlist | undefined;
    isWide: boolean;
    streamUrl: string;
    albumsOf: (playlist: Playlist) => number[];
    onCreate: () => void;
    page: Snippet<[Playlist]>;
  };
  let { playlists, isChecked, shown, isWide, streamUrl, albumsOf, onCreate, page }: Props =
    $props();
</script>

<h1 class="visually-hidden">Playlists</h1>
{#if playlists.length === 0}
  {#if isChecked}
    <div class="playlists-empty">
      <button type="button" class="button button--primary" onclick={onCreate}>New playlist</button>
    </div>
  {/if}
{:else if isWide}
  {#if shown}
    <section class="playlists__page" aria-label={shown.name}>
      {@render page(shown)}
    </section>
  {/if}
{:else}
  <div class="playlists">
    <PlaylistNav {playlists} chosen={undefined} {streamUrl} {albumsOf} {onCreate} />
  </div>
{/if}

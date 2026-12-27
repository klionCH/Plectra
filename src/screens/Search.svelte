<script lang="ts">
  import { onMount } from "svelte";
  import AlbumGrid from "../components/AlbumGrid.svelte";
  import ArtistList from "../components/ArtistList.svelte";
  import SongList from "../components/SongList.svelte";
  import type { Album, Song } from "../lib/api";
  import type { Library } from "../lib/library.svelte";
  import { buildIndex, search } from "../lib/search";

  type Props = {
    library: Library;
    query: string;
    streamUrl: string;
    playingId: number | undefined;
    loadedAlbumId: number | undefined;
    isPlaying: boolean;
    onToggle: () => void;
    onSearch: (query: string) => void;
    onPlay: (songs: Song[], position: number) => void;
    onPlayAlbum: (album: Album) => void;
    onPlayNext: (song: Song) => void;
    onAdd: (songs: Song[]) => void;
  };
  let {
    library,
    query,
    streamUrl,
    playingId,
    loadedAlbumId,
    isPlaying,
    onToggle,
    onSearch,
    onPlay,
    onPlayAlbum,
    onPlayNext,
    onAdd,
  }: Props = $props();

  let field: HTMLInputElement;

  const index = $derived(buildIndex(library.albums, library.songs));
  const results = $derived(search(index, query));
  const isEmpty = $derived(
    results.artists.length + results.albums.length + results.songs.length === 0,
  );

  onMount(() => field.focus());
</script>

<h1 class="visually-hidden">Search</h1>
<div class="search">
  <input
    class="input"
    type="search"
    name="search"
    aria-label="Search songs, albums and artists"
    placeholder="Song, album or artist"
    autocomplete="off"
    autocapitalize="none"
    spellcheck="false"
    value={query}
    bind:this={field}
    oninput={(event) => onSearch(event.currentTarget.value)}
  />
</div>

{#if query.trim() !== "" && isEmpty}
  <p class="library__note" role="status">Nothing found for “{query.trim()}”</p>
{/if}
{#if results.artists.length > 0}
  <h2 class="search__heading">Artists</h2>
  <ArtistList artists={results.artists} {streamUrl} />
{/if}
{#if results.albums.length > 0}
  <h2 class="search__heading">Albums</h2>
  <AlbumGrid
    albums={results.albums}
    {streamUrl}
    {loadedAlbumId}
    {isPlaying}
    onPlay={onPlayAlbum}
    {onToggle}
  />
{/if}
{#if results.songs.length > 0}
  <h2 class="search__heading">Songs</h2>
  <SongList
    songs={results.songs}
    {playingId}
    {onPlayNext}
    {onAdd}
    onPlay={(position) => onPlay(results.songs, position)}
  />
{/if}

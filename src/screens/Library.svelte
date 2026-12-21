<script lang="ts">
  import { onMount } from "svelte";
  import AlbumGrid from "../components/AlbumGrid.svelte";
  import AlbumPage from "../components/AlbumPage.svelte";
  import ArtistList from "../components/ArtistList.svelte";
  import FullPlayer from "../components/FullPlayer.svelte";
  import Icon from "../components/Icon.svelte";
  import MiniPlayer from "../components/MiniPlayer.svelte";
  import MoreMenu from "../components/MoreMenu.svelte";
  import SongList from "../components/SongList.svelte";
  import type { Song } from "../lib/api";
  import { artistName, groupByArtist } from "../lib/artists";
  import { Library } from "../lib/library.svelte";
  import type { Player } from "../lib/player.svelte";
  import { Router } from "../lib/router.svelte";
  import { searchLink } from "../lib/routes";
  import Queue from "./Queue.svelte";
  import Search from "./Search.svelte";

  type Props = {
    player: Player;
    streamUrl: string;
    onChangeFolder: () => void;
    onSignOut: () => void;
  };
  let { player, streamUrl, onChangeFolder, onSignOut }: Props = $props();

  const VIEWS = [
    { page: "albums", label: "Albums" },
    { page: "artists", label: "Artists" },
    { page: "songs", label: "Songs" },
  ];

  const library = new Library();
  const router = new Router();
  let isPlayerOpen = $state(false);

  const route = $derived(router.route);
  const isOverview = $derived(VIEWS.some((view) => view.page === route.page));
  const openAlbum = $derived(route.page === "album" ? library.album(route.id) : undefined);
  const openSongs = $derived(openAlbum ? library.songsOf(openAlbum.id) : []);

  const status = $derived.by(() => {
    if (library.problem) return library.problem;
    if (!library.isScanning) return "";
    if (!library.progress) return "Looking for changes";
    return `Reading song ${library.progress.done} of ${library.progress.total}`;
  });

  onMount(() => {
    void library.open();
    return router.start();
  });

  const playNext = (song: Song) => player.playNext(song, streamUrl);
  const play = (songs: Song[], position: number) => player.playFrom(songs, position, streamUrl);
</script>

<main class="library">
  <div class="library__bar">
    {#if isOverview}
      <nav class="views" aria-label="Library">
        {#each VIEWS as view (view.page)}
          <a
            class="views__link"
            href={`#/${view.page}`}
            aria-current={view.page === route.page ? "page" : undefined}>{view.label}</a
          >
        {/each}
      </nav>
    {:else}
      <button type="button" class="icon-button" aria-label="Back" onclick={() => history.back()}>
        <Icon name="back" />
      </button>
    {/if}
    <div class="library__tools">
      {#if isOverview}
        <a class="icon-button" href={searchLink("")} aria-label="Search" title="Search">
          <Icon name="search" />
        </a>
      {/if}
      <MoreMenu
        actions={[
          { label: "Scan again", run: () => library.scan() },
          { label: "Change music folder", run: onChangeFolder },
          { label: "Sign out", run: onSignOut },
        ]}
      />
    </div>
  </div>
  <p class={["library__status", { "is-problem": library.problem !== "" }]} role="status">
    {status}
  </p>

  {#if !isPlayerOpen}
    <MiniPlayer {player} {streamUrl} onOpen={() => (isPlayerOpen = true)} />
  {/if}

  {#if route.page === "queue"}
    <Queue {player} />
  {:else if library.songs.length === 0}
    {#if library.isLoaded && !library.isScanning}
      <section class="library__empty">
        <h1>No songs found</h1>
        <button type="button" class="button button--primary" onclick={onChangeFolder}>
          Choose another folder
        </button>
      </section>
    {/if}
  {:else if route.page === "albums"}
    <h1 class="visually-hidden">Albums</h1>
    <AlbumGrid albums={library.albums} {streamUrl} />
  {:else if route.page === "artists"}
    <h1 class="visually-hidden">Artists</h1>
    <ArtistList artists={groupByArtist(library.albums)} {streamUrl} />
  {:else if route.page === "songs"}
    <h1 class="visually-hidden">Songs</h1>
    <SongList
      songs={library.songs}
      playingId={player.song?.id}
      onPlay={(position) => play(library.songs, position)}
      onPlayNext={playNext}
    />
  {:else if route.page === "search"}
    <Search
      {library}
      query={route.query}
      {streamUrl}
      playingId={player.song?.id}
      onSearch={(query) => router.replace(searchLink(query))}
      onPlay={play}
      onPlayNext={playNext}
    />
  {:else if route.page === "artist"}
    <h1 class="library__title">{route.name}</h1>
    <AlbumGrid
      albums={library.albums.filter(
        (album) => artistName(album).toLowerCase() === route.name.toLowerCase(),
      )}
      {streamUrl}
    />
  {:else if openAlbum}
    <AlbumPage
      album={openAlbum}
      songs={openSongs}
      {streamUrl}
      playingId={player.song?.id}
      onPlay={(position) => play(openSongs, position)}
      onPlayNext={playNext}
    />
  {:else}
    <h1 class="library__title">This album is no longer in your library</h1>
  {/if}
</main>

{#if isPlayerOpen}
  <FullPlayer
    {player}
    {streamUrl}
    album={player.song && library.album(player.song.albumId)}
    onClose={() => (isPlayerOpen = false)}
  />
{/if}

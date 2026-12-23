<script lang="ts">
  import { onMount, untrack } from "svelte";
  import AlbumGrid from "../components/AlbumGrid.svelte";
  import AlbumPage from "../components/AlbumPage.svelte";
  import ArtistList from "../components/ArtistList.svelte";
  import FullPlayer from "../components/FullPlayer.svelte";
  import Lettering from "../components/Lettering.svelte";
  import Icon from "../components/Icon.svelte";
  import MiniPlayer from "../components/MiniPlayer.svelte";
  import MoreMenu from "../components/MoreMenu.svelte";
  import Notice, { type Message } from "../components/Notice.svelte";
  import PlaylistList from "../components/PlaylistList.svelte";
  import PlaylistSheet, { type PlaylistTask } from "../components/PlaylistSheet.svelte";
  import SongList from "../components/SongList.svelte";
  import type { Album, Playlist, PlaylistEntry, Song } from "../lib/api";
  import { artistName, groupByArtist } from "../lib/artists";
  import { messageFor, wasCancelled } from "../lib/errors";
  import { whenIdle } from "../lib/idle";
  import { Library } from "../lib/library.svelte";
  import type { Player } from "../lib/player.svelte";
  import { songCount } from "../lib/playlist-entries";
  import { overlayClosed } from "../lib/overlay";
  import { Playlists } from "../lib/playlists.svelte";
  import { rememberPlayback } from "../lib/remember-playback.svelte";
  import { loadPlayback } from "../lib/resume";
  import { Router } from "../lib/router.svelte";
  import { PLAYLISTS_LINK, playlistLink, searchLink, SETTINGS_LINK } from "../lib/routes";
  import { describeSong } from "../lib/system-media";
  import PlaylistPage from "./PlaylistPage.svelte";
  import Queue from "./Queue.svelte";
  import Search from "./Search.svelte";
  import Settings from "./Settings.svelte";

  type Props = {
    player: Player;
    streamUrl: string;
    onChangeFolder: () => void;
    onSignOut: () => void;
  };
  let { player, streamUrl, onChangeFolder, onSignOut }: Props = $props();

  const OPEN_PLAYER_AFTER_MS = 60_000;
  const VIEWS = [
    { page: "albums", label: "Albums" },
    { page: "artists", label: "Artists" },
    { page: "songs", label: "Songs" },
  ];

  const library = new Library();
  const router = new Router();
  let isPlayerOpen = $state(false);
  let task = $state.raw<PlaylistTask | null>(null);
  let message = $state.raw<Message | null>(null);
  const playlists = new Playlists((text) => (message = { text, isProblem: true }));
  let importField: HTMLInputElement;

  const route = $derived(router.route);
  const isInLibrary = $derived(VIEWS.some((view) => view.page === route.page));
  const isOverview = $derived(isInLibrary || route.page === "playlists");
  const openAlbum = $derived(route.page === "album" ? library.album(route.id) : undefined);
  const openSongs = $derived(openAlbum ? library.songsOf(openAlbum.id) : []);

  const openPlaylist = $derived(
    route.page === "playlist" ? playlists.find(route.file) : undefined,
  );

  /** Only an album or a playlist has actions of its own. */
  const actions = $derived.by(() => {
    if (openPlaylist) {
      const playlist = openPlaylist;
      return [
        { label: "Rename playlist", run: () => (task = { kind: "rename", playlist }) },
        { label: "Delete playlist", run: () => (task = { kind: "delete", playlist }) },
      ];
    }
    if (openAlbum) return [{ label: "Add to playlist", run: () => addToPlaylist(openSongs) }];
    return [];
  });

  const status = $derived.by(() => {
    const isAboutPlaylists = route.page === "playlists" || route.page === "playlist";
    if (isAboutPlaylists && playlists.isOffline && playlists.hasWaitingChanges) {
      return "Saved on this device. Uploads when your Nextcloud can be reached.";
    }
    if (library.problem) return library.problem;
    if (!library.isScanning) return "";
    if (!library.progress) return "Looking for changes";
    return `Reading song ${library.progress.done} of ${library.progress.total}`;
  });

  let stopRemembering: (() => void) | null = null;

  /** Waits for songs: an empty library, as after an update, would leave every song out. */
  $effect(() => {
    if (library.songs.length === 0 || stopRemembering) return;
    untrack(continuePlayback);
  });

  /** After a restart, the last song waits paused where it stopped. */
  function continuePlayback() {
    if (!player.song) player.resume(loadPlayback((id) => library.song(id)), streamUrl);
    stopRemembering = rememberPlayback(player);
  }

  const playingAlbum = $derived(player.song && library.album(player.song.albumId));
  $effect(() => describeSong(player.song, playingAlbum, streamUrl));

  onMount(() => {
    void open();
    const stopSync = playlists.start();
    const stopRouter = router.start();
    const stopIdle = whenIdle(window, OPEN_PLAYER_AFTER_MS, showPlayingSong);
    return () => {
      stopRemembering?.();
      stopSync();
      stopRouter();
      stopIdle();
    };
  });

  /** A sheet that waits for an answer stays on top. */
  function showPlayingSong() {
    if (player.isPlaying && !task) isPlayerOpen = true;
  }

  async function open() {
    await reportProblems(() => playlists.load());
    await update(() => library.open());
  }

  const scan = () => update(() => library.scan());

  /** Which songs of a playlist are missing is only known after the scan. */
  async function update(scanLibrary: () => Promise<void>) {
    await Promise.all([scanLibrary(), playlists.sync()]);
    await reportProblems(() => playlists.load());
  }

  /** Signing out deletes everything on this device, so waiting changes are uploaded first. */
  async function signOut() {
    if (playlists.hasWaitingChanges) await playlists.sync();
    if (playlists.hasWaitingChanges) task = { kind: "signOut" };
    else onSignOut();
  }

  async function reportProblems(action: () => Promise<unknown>) {
    try {
      await action();
    } catch (error) {
      if (!wasCancelled(error)) message = { text: messageFor(error), isProblem: true };
    }
  }

  function addToPlaylist(songs: Song[]) {
    const ids = songs.map((song) => song.id);
    task = { kind: playlists.all.length > 0 ? "add" : "create", songs: ids };
  }

  const editPlaylist = (file: string, entries: PlaylistEntry[]) =>
    reportProblems(() => playlists.edit(file, entries));

  function removeEntry({ file, entries }: Playlist, entry: PlaylistEntry) {
    void editPlaylist(file, entries.filter((kept) => kept !== entry));
    message = { text: "Song removed", undo: () => void editPlaylist(file, entries) };
  }

  function showAdded(playlist: Playlist) {
    task = null;
    message = { text: `Added to “${playlist.name}”` };
  }

  async function showCreated(playlist: Playlist, songs: number[]) {
    if (songs.length > 0) return showAdded(playlist);
    task = null;
    await overlayClosed();
    location.hash = playlistLink(playlist.file);
  }

  async function importPlaylist() {
    const file = importField.files?.[0];
    if (!file) return;
    await reportProblems(async () => {
      const playlist = await playlists.import(file);
      const missing = playlist.entries.filter((entry) => entry.songId === null).length;
      if (missing > 0) message = { text: `${songCount(missing)} not found in your library` };
      location.hash = playlistLink(playlist.file);
    });
    // Without this, choosing the same file again would do nothing.
    importField.value = "";
  }

  function playNext(song: Song) {
    player.playNext(song, streamUrl);
    message = { text: `“${song.title}” plays next` };
  }

  const play = (songs: Song[], position: number) => player.playFrom(songs, position, streamUrl);
  const playAlbum = (album: Album) => play(library.songsOf(album.id), 0);
</script>

<main class="library">
  <div class="library__bar">
    {#if isOverview}
      <nav class="views" aria-label="Main">
        <a class="views__link" href="#/albums" aria-current={isInLibrary ? "page" : undefined}>
          Library
        </a>
        <a
          class="views__link"
          href={PLAYLISTS_LINK}
          aria-current={route.page === "playlists" ? "page" : undefined}
        >
          Playlists
        </a>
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
      {#if actions.length > 0}
        <MoreMenu {actions} />
      {:else if route.page !== "settings"}
        <a class="icon-button" href={SETTINGS_LINK} aria-label="Settings" title="Settings">
          <Icon name="settings" />
        </a>
      {/if}
    </div>
  </div>
  {#if isInLibrary}
    <nav class="views views--within" aria-label="Library">
      {#each VIEWS as view (view.page)}
        <a
          class="views__link"
          href={`#/${view.page}`}
          aria-current={view.page === route.page ? "page" : undefined}>{view.label}</a
        >
      {/each}
    </nav>
  {/if}
  <p class={["library__status", { "is-problem": status !== "" && status === library.problem }]} role="status">
    {status}
  </p>

  {#if !isPlayerOpen}
    <MiniPlayer {player} {streamUrl} onOpen={() => (isPlayerOpen = true)} />
  {/if}

  {#if route.page === "queue"}
    <Queue {player} />
  {:else if route.page === "settings"}
    <Settings
      section={route.section}
      songTotal={library.songs.length}
      isScanning={library.isScanning}
      onSwitch={(hash) => router.replace(hash)}
      onScan={scan}
      {onChangeFolder}
      onSignOut={signOut}
    />
  {:else if route.page === "playlists"}
    <h1 class="visually-hidden">Playlists</h1>
    <div class="actions">
      <button
        type="button"
        class="button button--primary"
        onclick={() => (task = { kind: "create", songs: [] })}
      >
        New playlist
      </button>
      <button type="button" class="button button--secondary" onclick={() => importField.click()}>
        Import playlist
      </button>
    </div>
    {#if playlists.all.length > 0}
      <PlaylistList playlists={playlists.all} />
    {:else if playlists.isChecked}
      <p class="library__note">No playlists yet</p>
    {/if}
  {:else if openPlaylist}
    <PlaylistPage
      playlist={openPlaylist}
      {library}
      {streamUrl}
      playingId={player.song?.id}
      onPlay={play}
      onEdit={(entries) => {
        // Undoing an earlier change would now also undo this one.
        message = null;
        void editPlaylist(openPlaylist.file, entries);
      }}
      onRemove={(entry) => removeEntry(openPlaylist, entry)}
    />
  {:else if route.page === "playlist"}
    <h1 class="library__title">This playlist no longer exists</h1>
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
    <AlbumGrid albums={library.albums} {streamUrl} onPlay={playAlbum} />
    <Lettering />
  {:else if route.page === "artists"}
    <h1 class="visually-hidden">Artists</h1>
    <ArtistList artists={groupByArtist(library.albums)} {streamUrl} />
  {:else if route.page === "songs"}
    <h1 class="visually-hidden">Songs</h1>
    <SongList
      onAdd={addToPlaylist}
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
      onPlayAlbum={playAlbum}
      onPlayNext={playNext}
      onAdd={addToPlaylist}
    />
  {:else if route.page === "artist"}
    <h1 class="library__title">{route.name}</h1>
    <AlbumGrid
      albums={library.albums.filter(
        (album) => artistName(album).toLowerCase() === route.name.toLowerCase(),
      )}
      {streamUrl}
      onPlay={playAlbum}
    />
  {:else if openAlbum}
    <AlbumPage
      album={openAlbum}
      songs={openSongs}
      {streamUrl}
      playingId={player.song?.id}
      onPlay={(position) => play(openSongs, position)}
      onPlayNext={playNext}
      onAdd={addToPlaylist}
    />
  {:else}
    <h1 class="library__title">This album is no longer in your library</h1>
  {/if}
</main>

<input
  type="file"
  accept=".m3u,.m3u8"
  hidden
  aria-label="Playlist to import"
  bind:this={importField}
  onchange={importPlaylist}
/>

{#if message && !isPlayerOpen}
  {#key message}
    <Notice {message} onClose={() => (message = null)} />
  {/key}
{/if}

{#if task}
  <PlaylistSheet
    {task}
    {playlists}
    onTask={(next) => (task = next)}
    onClose={() => (task = null)}
    onCreated={showCreated}
    onAdded={showAdded}
    {onSignOut}
    onRenamed={async (playlist) => {
      task = null;
      await overlayClosed();
      router.replace(playlistLink(playlist.file));
    }}
    onDeleted={async () => {
      task = null;
      await overlayClosed();
      history.back();
    }}
  />
{/if}

{#if isPlayerOpen}
  <FullPlayer
    {player}
    {streamUrl}
    album={playingAlbum}
    onClose={() => (isPlayerOpen = false)}
  />
{/if}

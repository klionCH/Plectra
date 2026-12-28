<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { MediaQuery } from "svelte/reactivity";
  import AlbumGrid from "../components/AlbumGrid.svelte";
  import AlbumPage from "../components/AlbumPage.svelte";
  import ArtistList from "../components/ArtistList.svelte";
  import FullPlayer from "../components/FullPlayer.svelte";
  import Lettering from "../components/Lettering.svelte";
  import Icon from "../components/Icon.svelte";
  import LibraryNav, { LIBRARY_VIEWS, type LibraryView } from "../components/LibraryNav.svelte";
  import MiniPlayer from "../components/MiniPlayer.svelte";
  import MoreMenu from "../components/MoreMenu.svelte";
  import Notice, { type Message } from "../components/Notice.svelte";
  import PlaylistNav from "../components/PlaylistNav.svelte";
  import PlaylistSheet, { type PlaylistTask } from "../components/PlaylistSheet.svelte";
  import Sidebar from "../components/Sidebar.svelte";
  import SongList from "../components/SongList.svelte";
  import * as api from "../lib/api";
  import type { Album, Playlist, PlaylistEntry, Song } from "../lib/api";
  import { artistName, groupByArtist } from "../lib/artists";
  import { messageFor, wasCancelled } from "../lib/errors";
  import { songCount } from "../lib/playlist-entries";
  import { describeExport } from "../lib/export";
  import { behavior } from "../lib/behavior.svelte";
  import { whenIdle } from "../lib/idle";
  import { WIDE_WINDOW } from "../lib/layout";
  import { Library } from "../lib/library.svelte";
  import type { Player } from "../lib/player.svelte";
  import { overlayClosed } from "../lib/overlay";
  import { Playlists } from "../lib/playlists.svelte";
  import { rememberPlayback } from "../lib/remember-playback.svelte";
  import { loadPlayback } from "../lib/resume";
  import { Router } from "../lib/router.svelte";
  import { PLAYLISTS_LINK, playlistLink, searchLink, SETTINGS_LINK } from "../lib/routes";
  import { describeSong } from "../lib/system-media";
  import PlaylistPage from "./PlaylistPage.svelte";
  import PlaylistsScreen from "./PlaylistsScreen.svelte";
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

  const MS_PER_SECOND = 1000;

  const library = new Library();
  const router = new Router();
  let isPlayerOpen = $state(false);
  let task = $state.raw<PlaylistTask | null>(null);
  let message = $state.raw<Message | null>(null);
  const playlists = new Playlists((text) => (message = { text, isProblem: true }));
  const isWide = new MediaQuery(WIDE_WINDOW);
  let canExport = $state(false);
  /** The playlist whose songs the player has, so its page can offer to pause them. */
  let playingPlaylist = $state<string | null>(null);

  const route = $derived(router.route);
  const isInLibrary = $derived(LIBRARY_VIEWS.some((view) => view.page === route.page));
  const isInPlaylists = $derived(
    route.page === "playlists" || (route.page === "playlist" && isWide.current),
  );
  const isOverview = $derived(isInLibrary || isInPlaylists);
  /** Wide windows keep an album or artist beside the views of the library. */
  const isInLibraryDetail = $derived(
    isWide.current && (route.page === "album" || route.page === "artist"),
  );
  const isInLibraryTab = $derived(isInLibrary || isInLibraryDetail);
  /** Wide windows show the links of the open tab in a sidebar. Playlists need one to choose from. */
  const hasSidebar = $derived(
    isWide.current && (isInLibraryTab || (isInPlaylists && playlists.all.length > 0)),
  );
  /** The main links stay at the top. An album or artist beside the sidebar has its own way back. */
  const hasMainLinks = $derived(isOverview || isInLibraryDetail);
  /** The view an album or artist belongs to, marked in the sidebar. */
  const currentView = $derived.by((): LibraryView | undefined => {
    if (route.page === "album") return "albums";
    if (route.page === "artist") return "artists";
    return LIBRARY_VIEWS.find((view) => view.page === route.page)?.page;
  });
  /** The playlist in the address. Wide windows show the first one if there is none. */
  const shownPlaylist = $derived(
    route.page === "playlist"
      ? playlists.find(route.file)
      : isWide.current
        ? playlists.all[0]
        : undefined,
  );
  const openAlbum = $derived(route.page === "album" ? library.album(route.id) : undefined);
  const openSongs = $derived(openAlbum ? library.songsOf(openAlbum.id) : []);

  const openPlaylist = $derived(
    route.page === "playlist" ? playlists.find(route.file) : undefined,
  );

  /** Only an album has actions of its own. A playlist shows its actions on its page. */
  const actions = $derived(
    openAlbum ? [{ label: "Add to playlist", run: () => addToPlaylist(openSongs) }] : [],
  );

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
  $effect(() => describeSong(player.song, playingAlbum, player.duration, streamUrl));

  onMount(() => {
    void open();
    const stopSync = playlists.start();
    const stopRouter = router.start();
    return () => {
      stopRemembering?.();
      stopSync();
      stopRouter();
    };
  });

  // Follows the settings: changing them starts the wait anew.
  $effect(() => {
    if (!behavior.opensPlayerWhenIdle) return;
    return whenIdle(window, behavior.idleSeconds * MS_PER_SECOND, showPlayingSong);
  });

  /** A sheet that waits for an answer stays on top. */
  function showPlayingSong() {
    if (player.isPlaying && !task) isPlayerOpen = true;
  }

  async function open() {
    void reportProblems(async () => (canExport = await api.canExport()));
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

  const exportPlaylist = (playlist: Playlist) =>
    reportProblems(async () => {
      const summary = await api.exportPlaylist(playlist);
      if (summary) message = { text: describeExport(playlist.name, summary.missing) };
    });

  async function showCreated(playlist: Playlist, songs: number[]) {
    task = null;
    if (songs.length > 0) {
      message = { text: `Added to “${playlist.name}”` };
      return;
    }
    await overlayClosed();
    location.hash = playlistLink(playlist.file);
  }

  /** Wide windows show the playlist beside the list. Changing it is not a step of its own. */
  async function deletedPlaylist() {
    task = null;
    await overlayClosed();
    if (isWide.current) router.replace(PLAYLISTS_LINK);
    else history.back();
  }

  const albumsOf = (playlist: Playlist) =>
    playlist.entries.flatMap((entry) => {
      const song = entry.songId === null ? undefined : library.song(entry.songId);
      return song ? [song.albumId] : [];
    });

  function playPlaylist(file: string, songs: Song[], position: number) {
    player.playFrom(songs, position, streamUrl);
    playingPlaylist = file;
  }

  function shufflePlaylist(file: string, songs: Song[]) {
    player.playShuffled(songs, streamUrl);
    playingPlaylist = file;
  }

  function playNext(song: Song) {
    player.playNext(song, streamUrl);
    message = { text: `“${song.title}” plays next` };
  }

  function play(songs: Song[], position: number) {
    player.playFrom(songs, position, streamUrl);
    playingPlaylist = null;
  }
  const playAlbum = (album: Album) => play(library.songsOf(album.id), 0);

  const albumCount = (count: number) => (count === 1 ? "1 album" : `${count} albums`);
  const artistCount = (count: number) => (count === 1 ? "1 artist" : `${count} artists`);
</script>

{#snippet viewTitle(title: string, count: string)}
  <header class="view-title">
    <h1>{title}</h1>
    <p class="view-title__count">{count}</p>
  </header>
{/snippet}

{#snippet playlistPage(playlist: Playlist)}
  {const isLoaded = $derived(playingPlaylist === playlist.file && player.song !== undefined)}
  <PlaylistPage
    {playlist}
    {library}
    {streamUrl}
    playingId={player.song?.id}
    {isLoaded}
    isPlaying={isLoaded && player.isPlaying}
    onPlay={(songs, position) => playPlaylist(playlist.file, songs, position)}
    onShuffle={(songs) => shufflePlaylist(playlist.file, songs)}
    onToggle={() => player.toggle()}
    onRename={() => (task = { kind: "rename", playlist })}
    onDelete={() => (task = { kind: "delete", playlist })}
    onExport={canExport ? () => exportPlaylist(playlist) : undefined}
    onEdit={(entries) => {
      // Undoing an earlier change would now also undo this one.
      message = null;
      void editPlaylist(playlist.file, entries);
    }}
    onRemove={(entry) => removeEntry(playlist, entry)}
  />
{/snippet}

<main class={["library", { "library--sidebar": hasSidebar }]}>
  <div class="library__bar">
    {#if hasMainLinks}
      <nav class="views" aria-label="Main">
        <a class="views__link" href="#/albums" aria-current={isInLibraryTab ? "page" : undefined}>
          Library
        </a>
        <a
          class="views__link"
          href={PLAYLISTS_LINK}
          aria-current={isInPlaylists ? "page" : undefined}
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
      {#if hasMainLinks}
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
      {#each LIBRARY_VIEWS as view (view.page)}
        <a
          class="views__link"
          href={`#/${view.page}`}
          aria-current={view.page === route.page ? "page" : undefined}>{view.label}</a
        >
      {/each}
    </nav>
  {/if}
  {#if hasSidebar}
    <Sidebar>
      {#if isInPlaylists}
        <PlaylistNav
          playlists={playlists.all}
          chosen={shownPlaylist?.file}
          {streamUrl}
          {albumsOf}
          onChoose={(file) => router.replace(playlistLink(file))}
          onCreate={() => (task = { kind: "create", songs: [] })}
        />
      {:else}
        <LibraryNav current={currentView} />
      {/if}
    </Sidebar>
  {/if}
  <div class="library__content">
    {#if isInLibraryDetail}
      <button
        type="button"
        class="icon-button library__back"
        aria-label="Back"
        onclick={() => history.back()}
      >
        <Icon name="back" />
      </button>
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
    {:else if isInPlaylists}
      <PlaylistsScreen
        playlists={playlists.all}
        isChecked={playlists.isChecked}
        shown={shownPlaylist}
        isWide={isWide.current}
        {streamUrl}
        {albumsOf}
        onCreate={() => (task = { kind: "create", songs: [] })}
        page={playlistPage}
      />
    {:else if openPlaylist}
      {@render playlistPage(openPlaylist)}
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
      {@render viewTitle("Albums", albumCount(library.albums.length))}
      <AlbumGrid
        albums={library.albums}
        {streamUrl}
        loadedAlbumId={player.song?.albumId}
        isPlaying={player.isPlaying}
        onPlay={playAlbum}
        onToggle={() => player.toggle()}
      />
      <Lettering />
    {:else if route.page === "artists"}
      {const artists = groupByArtist(library.albums)}
      {@render viewTitle("Artists", artistCount(artists.length))}
      <ArtistList {artists} {streamUrl} />
    {:else if route.page === "songs"}
      {@render viewTitle("Songs", songCount(library.songs.length))}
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
        loadedAlbumId={player.song?.albumId}
        isPlaying={player.isPlaying}
        onToggle={() => player.toggle()}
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
        loadedAlbumId={player.song?.albumId}
        isPlaying={player.isPlaying}
        onToggle={() => player.toggle()}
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
  </div>
</main>

{#if message && !isPlayerOpen}
  {#key message}
    <Notice {message} onClose={() => (message = null)} />
  {/key}
{/if}

{#if task}
  <PlaylistSheet
    {task}
    {playlists}
    {streamUrl}
    {albumsOf}
    onTask={(next) => (task = next)}
    onClose={() => (task = null)}
    onCreated={showCreated}
    onChosen={(notice) => {
      task = null;
      if (notice) message = { text: notice };
    }}
    {onSignOut}
    onRenamed={async (playlist) => {
      task = null;
      await overlayClosed();
      router.replace(playlistLink(playlist.file));
    }}
    onDeleted={deletedPlaylist}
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

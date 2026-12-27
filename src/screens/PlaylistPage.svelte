<script lang="ts">
  import Cover from "../components/Cover.svelte";
  import CoverMosaic from "../components/CoverMosaic.svelte";
  import ArtistLink from "../components/ArtistLink.svelte";
  import Icon from "../components/Icon.svelte";
  import MoreMenu from "../components/MoreMenu.svelte";
  import SortableList from "../components/SortableList.svelte";
  import { coverUrl, type Playlist, type PlaylistEntry, type Song } from "../lib/api";
  import type { Library } from "../lib/library.svelte";
  import { describe, moved, songCount } from "../lib/playlist-entries";
  import { albumLink } from "../lib/routes";
  import { describeLength, formatTime } from "../lib/time";

  type Props = {
    playlist: Playlist;
    library: Library;
    streamUrl: string;
    playingId: number | undefined;
    /** True while the player plays the songs of this playlist. */
    isPlaying: boolean;
    /** True if the player's songs came from this playlist, playing or paused. */
    isLoaded: boolean;
    onPlay: (songs: Song[], position: number) => void;
    onShuffle: (songs: Song[]) => void;
    onToggle: () => void;
    onRename: () => void;
    onDelete: () => void;
    /** Missing where exporting is not possible. */
    onExport: (() => void) | undefined;
    onEdit: (entries: PlaylistEntry[]) => void;
    onRemove: (entry: PlaylistEntry) => void;
  };
  let {
    playlist,
    library,
    streamUrl,
    playingId,
    isPlaying,
    isLoaded,
    onPlay,
    onShuffle,
    onToggle,
    onRename,
    onDelete,
    onExport,
    onEdit,
    onRemove,
  }: Props = $props();

  /** Tells two entries of the same song apart. */
  const keys = new WeakMap<PlaylistEntry, number>();
  let nextKey = 0;

  /** The order while a row is being dragged. */
  let draft = $state.raw<PlaylistEntry[] | null>(null);

  const entries = $derived(draft ?? playlist.entries);
  const songOf = (entry: PlaylistEntry) =>
    entry.songId === null ? undefined : library.song(entry.songId);
  const playable = $derived(entries.filter((entry) => songOf(entry)));
  const songs = $derived(playable.map(songOf).filter((song) => song !== undefined));
  const rows = $derived(
    entries.map((entry) => ({
      key: keyOf(entry),
      item: entry,
      isPlaying: entry.songId !== null && entry.songId === playingId,
      ...describe(entry, songOf(entry)),
    })),
  );
  /** Deleting comes last, away from the others. */
  const actions = $derived([
    { label: "Rename", run: onRename },
    ...(onExport ? [{ label: "Export to HiBy R1", run: onExport }] : []),
    { label: "Delete", run: onDelete },
  ]);
  const totalSeconds = $derived(songs.reduce((total, song) => total + (song.seconds ?? 0), 0));

  function keyOf(entry: PlaylistEntry): number {
    const key = keys.get(entry) ?? nextKey++;
    keys.set(entry, key);
    return key;
  }

  /** Continues where it paused, if this playlist is already in the player. */
  function play() {
    if (isLoaded) onToggle();
    else onPlay(songs, 0);
  }

  function saveOrder() {
    if (draft) onEdit(draft);
    draft = null;
  }
</script>

{#snippet grip(row: { item: PlaylistEntry; title: string })}
  {const song = $derived(songOf(row.item))}
  <Cover url={song ? coverUrl(streamUrl, song.albumId) : ""} title={row.title} />
{/snippet}

{#snippet cells(row: { item: PlaylistEntry; title: string; artist: string })}
  {const song = $derived(songOf(row.item))}
  <span class="entry__text">
    <span class="song__title">{row.title}</span>
    {#if song}
      <ArtistLink class="entry__artist" name={row.artist} />
    {:else}
      <span class="entry__artist">{row.artist}</span>
    {/if}
  </span>
  {#if song}
    <a class="entry__album album-link" href={albumLink(song.albumId)}>
      {library.album(song.albumId)?.title ?? ""}
    </a>
  {:else}
    <span class="entry__album"></span>
  {/if}
  <span class="entry__time">{song?.seconds ? formatTime(song.seconds) : ""}</span>
{/snippet}

<header class="playlist-header">
  <CoverMosaic albums={songs.map((song) => song.albumId)} {streamUrl} title={playlist.name} />
  <div class="playlist-header__text">
    <h1>{playlist.name}</h1>
    <p class="playlist-header__count">
      {songCount(entries.length)}{songs.length > 0 ? `, ${describeLength(totalSeconds)}` : ""}
    </p>
    <div class="playlist-header__actions">
      <button
        type="button"
        class="button button--primary"
        disabled={songs.length === 0}
        onclick={play}
      >
        <Icon name={isPlaying ? "pause" : "play"} />
        {isPlaying ? "Pause" : "Play"}
      </button>
      <button
        type="button"
        class="button button--secondary"
        disabled={songs.length === 0}
        onclick={() => onShuffle(songs)}
      >
        <Icon name="shuffle" />
        Shuffle
      </button>
      <MoreMenu {actions} />
    </div>
  </div>
</header>
{#if entries.length === 0}
  <p class="library__note">Add songs with the menu next to each song in your library</p>
{:else}
  <SortableList
    {rows}
    {grip}
    {cells}
    isNumbered
    onSelect={(entry) => onPlay(songs, playable.indexOf(entry))}
    {onRemove}
    onMove={(entry, place) => (draft = moved(entries, entry, place))}
    onMoved={saveOrder}
  />
{/if}

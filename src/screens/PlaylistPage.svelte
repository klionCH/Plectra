<script lang="ts">
  import Cover from "../components/Cover.svelte";
  import SortableList from "../components/SortableList.svelte";
  import { coverUrl, type Playlist, type PlaylistEntry, type Song } from "../lib/api";
  import type { Library } from "../lib/library.svelte";
  import { describe, moved, songCount } from "../lib/playlist-entries";

  type Props = {
    playlist: Playlist;
    library: Library;
    streamUrl: string;
    playingId: number | undefined;
    onPlay: (songs: Song[], position: number) => void;
    onEdit: (entries: PlaylistEntry[]) => void;
    onRemove: (entry: PlaylistEntry) => void;
  };
  let { playlist, library, streamUrl, playingId, onPlay, onEdit, onRemove }: Props = $props();

  /** Tells two entries of the same song apart. */
  const keys = new WeakMap<PlaylistEntry, number>();
  let nextKey = 0;

  /** The order while a row is being dragged. */
  let draft = $state.raw<PlaylistEntry[] | null>(null);

  const entries = $derived(draft ?? playlist.entries);
  const songOf = (entry: PlaylistEntry) =>
    entry.songId === null ? undefined : library.song(entry.songId);
  const playable = $derived(entries.filter((entry) => songOf(entry)));
  const rows = $derived(
    entries.map((entry) => ({
      key: keyOf(entry),
      item: entry,
      isPlaying: entry.songId !== null && entry.songId === playingId,
      ...describe(entry, songOf(entry)),
    })),
  );
  const cover = $derived(playable.length > 0 ? songOf(playable[0]) : undefined);

  function keyOf(entry: PlaylistEntry): number {
    const key = keys.get(entry) ?? nextKey++;
    keys.set(entry, key);
    return key;
  }

  function playFrom(position: number) {
    const songs = playable.map(songOf).filter((song) => song !== undefined);
    onPlay(songs, position);
  }

  function saveOrder() {
    if (draft) onEdit(draft);
    draft = null;
  }
</script>

<header class="album-header">
  <Cover url={cover ? coverUrl(streamUrl, cover.albumId) : ""} title={playlist.name} />
  <div class="album-header__text">
    <h1>{playlist.name}</h1>
    <p class="album-header__count">{songCount(entries.length)}</p>
    <button
      type="button"
      class="button button--primary"
      disabled={playable.length === 0}
      onclick={() => playFrom(0)}>Play</button
    >
  </div>
</header>
{#if entries.length === 0}
  <p class="library__note">Add songs with the menu next to each song in your library</p>
{:else}
  <SortableList
    {rows}
    onSelect={(entry) => playFrom(playable.indexOf(entry))}
    {onRemove}
    onMove={(entry, place) => (draft = moved(entries, entry, place))}
    onMoved={saveOrder}
  />
{/if}

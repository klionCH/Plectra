<script lang="ts">
  import { coverUrl, type Album, type Song } from "../lib/api";
  import { artistName } from "../lib/artists";
  import { artistLink } from "../lib/routes";
  import Cover from "./Cover.svelte";
  import SongList from "./SongList.svelte";

  type Props = {
    album: Album;
    songs: Song[];
    streamUrl: string;
    playingId: number | undefined;
    onPlay: (position: number) => void;
    onPlayNext: (song: Song) => void;
    onAdd: (songs: Song[]) => void;
  };
  let { album, songs, streamUrl, playingId, onPlay, onPlayNext, onAdd }: Props = $props();
</script>

<header class="album-header">
  <Cover url={coverUrl(streamUrl, album.id)} title={album.title} />
  <div class="album-header__text">
    <h1>{album.title}</h1>
    <a class="link" href={artistLink(artistName(album))}>{artistName(album)}</a>
    <button type="button" class="button button--primary" onclick={() => onPlay(0)}>Play</button>
  </div>
</header>
<SongList
  {songs}
  {playingId}
  {onPlay}
  {onPlayNext}
  {onAdd}
  leading={(song) => String(song.track ?? "")}
/>

<script lang="ts">
  import { MediaQuery } from "svelte/reactivity";
  import { coverUrl } from "../lib/api";
  import { artistName } from "../lib/artists";
  import { WIDE_WINDOW } from "../lib/layout";
  import type { Player } from "../lib/player.svelte";
  import { albumLink, QUEUE_LINK } from "../lib/routes";
  import ArtistLink from "./ArtistLink.svelte";
  import Cover from "./Cover.svelte";
  import Icon from "./Icon.svelte";
  import SeekBar from "./SeekBar.svelte";
  import Transport from "./Transport.svelte";
  import VolumeControl from "./VolumeControl.svelte";

  type Props = { player: Player; streamUrl: string; onOpen: () => void };
  let { player, streamUrl, onOpen }: Props = $props();

  /** On a phone the whole song area opens the player; a link in it is too easily hit by mistake. */
  const isWide = new MediaQuery(WIDE_WINDOW);
  const progress = $derived(player.duration > 0 ? player.elapsed / player.duration : 0);
</script>

<section class="mini glass" aria-label="Player">
  <span class="mini__progress" style:--filled={progress}></span>
  {#if player.song}
    <div class="mini__song stretch">
      <button type="button" class="stretch__target" aria-label="Open player" onclick={onOpen}
      ></button>
      <Cover url={coverUrl(streamUrl, player.song.albumId)} title={player.song.title} />
      {#if player.error}
        <span class="mini__error" role="alert">{player.error}</span>
      {:else}
        <span class="mini__text">
          <a class="mini__title" href={albumLink(player.song.albumId)}>{player.song.title}</a>
          {#if isWide.current}
            <ArtistLink class="mini__artist" name={artistName(player.song)} />
          {:else}
            <span class="mini__artist">{artistName(player.song)}</span>
          {/if}
        </span>
      {/if}
    </div>
  {:else}
    <p class="mini__song mini__artist">Choose a song to play</p>
  {/if}
  <div class="mini__controls">
    <SeekBar {player} />
    <Transport {player} />
  </div>
  <div class="mini__side">
    <a class="icon-button" href={QUEUE_LINK} aria-label="Up next" title="Up next">
      <Icon name="queue" />
    </a>
    <VolumeControl {player} />
  </div>
</section>

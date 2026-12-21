<script lang="ts">
  import SortableList from "../components/SortableList.svelte";
  import { artistName } from "../lib/artists";
  import type { Player } from "../lib/player.svelte";
  import { songCount } from "../lib/playlist-entries";

  let { player }: { player: Player } = $props();

  /** A queue can hold the whole library. Nobody rearranges that far ahead. */
  const MAX_SHOWN = 100;

  const rows = $derived(
    player.upcoming.slice(0, MAX_SHOWN).map(({ key, item }) => ({
      key,
      item: key,
      title: item.title,
      artist: artistName(item),
    })),
  );
  const hidden = $derived(player.upcoming.length - rows.length);
</script>

<h1 class="library__title">Up next</h1>
{#if rows.length === 0}
  <p class="library__note">Nothing comes after this song</p>
{:else}
  <SortableList
    {rows}
    onSelect={(key) => player.jumpTo(key)}
    onRemove={(key) => player.remove(key)}
    onMove={(key, place) => player.move(key, place)}
  />
  {#if hidden > 0}
    <p class="library__note">And {songCount(hidden)} more</p>
  {/if}
{/if}

<script lang="ts">
  import type { Song } from "../lib/api";

  type Action = { label: string; run: (song: Song) => void };
  let { actions }: { actions: Action[] } = $props();

  const GAP_PX = 8;

  let menu: HTMLElement;
  let song = $state.raw<Song | null>(null);
  let top = $state(0);
  let right = $state(0);

  /** One menu serves the whole list and opens next to the button that was pressed. */
  export function open(chosen: Song, button: HTMLElement) {
    song = chosen;
    menu.showPopover();
    const place = button.getBoundingClientRect();
    const fitsBelow = place.bottom + menu.offsetHeight + GAP_PX < innerHeight;
    top = fitsBelow ? place.bottom : place.top - menu.offsetHeight;
    right = document.documentElement.clientWidth - place.right;
    menu.querySelector("button")?.focus();
  }

  function choose(action: Action) {
    menu.hidePopover();
    if (song) action.run(song);
  }
</script>

<svelte:window onscroll={() => menu.hidePopover()} />

<div
  class="song-menu glass"
  popover
  aria-label={song ? `Actions for ${song.title}` : undefined}
  style:top={`${top}px`}
  style:right={`${right}px`}
  bind:this={menu}
>
  {#each actions as action (action.label)}
    <button type="button" class="row" onclick={() => choose(action)}>{action.label}</button>
  {/each}
</div>

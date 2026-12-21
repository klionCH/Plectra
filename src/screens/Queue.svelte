<script lang="ts">
  import Icon from "../components/Icon.svelte";
  import { artistName } from "../lib/artists";
  import type { Player } from "../lib/player.svelte";

  let { player }: { player: Player } = $props();

  /** A queue can hold the whole library. Nobody rearranges that far ahead. */
  const MAX_SHOWN = 100;
  const MOVES: Record<string, number> = { ArrowUp: -1, ArrowDown: 1 };

  const shown = $derived(player.upcoming.slice(0, MAX_SHOWN));
  const hidden = $derived(player.upcoming.length - shown.length);

  let list = $state<HTMLElement>();
  let dragged = $state<number | null>(null);

  /** Listens on the window, because the row moves within the page while it is dragged. */
  function startDrag(event: PointerEvent, key: number) {
    if (event.button !== 0) return;
    event.preventDefault();
    dragged = key;
    addEventListener("pointermove", drag);
    addEventListener("pointerup", stopDrag);
    addEventListener("pointercancel", stopDrag);
  }

  function drag(event: PointerEvent) {
    if (dragged === null || !list || shown.length === 0) return;
    const { top, height } = list.getBoundingClientRect();
    const place = Math.floor(((event.clientY - top) / height) * shown.length);
    player.move(dragged, Math.min(Math.max(place, 0), shown.length - 1));
  }

  function stopDrag() {
    dragged = null;
    removeEventListener("pointermove", drag);
    removeEventListener("pointerup", stopDrag);
    removeEventListener("pointercancel", stopDrag);
  }

  function moveByKey(event: KeyboardEvent & { currentTarget: HTMLElement }, key: number, place: number) {
    const step = MOVES[event.key];
    if (step === undefined) return;
    event.preventDefault();
    const handle = event.currentTarget;
    player.move(key, Math.max(place + step, 0));
    // The browser drops the focus when the row moves within the page.
    requestAnimationFrame(() => handle.focus());
  }

  $effect(() => stopDrag);
</script>

<h1 class="library__title">Up next</h1>
{#if shown.length === 0}
  <p class="queue__note">Nothing comes after this song</p>
{:else}
  <ul class="rows" bind:this={list}>
    {#each shown as { key, item }, place (key)}
      <li class={["queue__entry", { "is-dragged": key === dragged }]}>
        <button
          type="button"
          class="icon-button queue__handle"
          aria-label={`Move ${item.title}. Use the up and down arrow keys.`}
          onpointerdown={(event) => startDrag(event, key)}
          onkeydown={(event) => moveByKey(event, key, place)}
        >
          <Icon name="handle" />
        </button>
        <button type="button" class="row song" onclick={() => player.jumpTo(key)}>
          <span class="song__title">{item.title}</span>
          <span class="song__artist">{artistName(item)}</span>
        </button>
        <button
          type="button"
          class="icon-button"
          aria-label={`Remove ${item.title}`}
          onclick={() => player.remove(key)}
        >
          <Icon name="remove" />
        </button>
      </li>
    {/each}
  </ul>
  {#if hidden > 0}
    <p class="queue__note">{hidden === 1 ? "1 more song" : `${hidden} more songs`}</p>
  {/if}
{/if}

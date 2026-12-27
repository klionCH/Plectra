<script lang="ts" generics="Item">
  import type { Snippet } from "svelte";
  import ArtistLink from "./ArtistLink.svelte";
  import Icon from "./Icon.svelte";

  type Row = {
    key: number;
    item: Item;
    title: string;
    artist: string;
    isPlaying?: boolean;
    isMissing?: boolean;
  };
  type Props = {
    rows: Row[];
    onSelect: (item: Item) => void;
    onRemove: (item: Item) => void;
    /** Runs many times while a row is dragged. */
    onMove: (item: Item, place: number) => void;
    /** Runs once the row has reached its place. */
    onMoved?: () => void;
    /** What the handle shows instead of its lines, such as a cover. */
    grip?: Snippet<[Row]>;
    /** The row's text instead of its title and artist side by side. */
    cells?: Snippet<[Row]>;
    /** Wide windows show each row's place in front of it. */
    isNumbered?: boolean;
  };
  let { rows, onSelect, onRemove, onMove, onMoved, grip, cells, isNumbered = false }: Props = $props();

  const STEPS: Record<string, number> = { ArrowUp: -1, ArrowDown: 1 };
  const SCROLL_ZONE_PX = 96;
  const SCROLL_STEP_PX = 8;

  let list: HTMLElement;
  let dragged = $state.raw<Row | null>(null);
  let pointerY = 0;
  let frame = 0;

  /** Listens on the window, because the row moves within the page while it is dragged. */
  function startDrag(event: PointerEvent, row: Row) {
    if (event.button !== 0) return;
    event.preventDefault();
    dragged = row;
    pointerY = event.clientY;
    frame = requestAnimationFrame(scrollNearEdge);
    addEventListener("pointermove", drag);
    addEventListener("pointerup", drop);
    addEventListener("pointercancel", drop);
  }

  function drag(event: PointerEvent) {
    pointerY = event.clientY;
    moveToPointer();
  }

  function moveToPointer() {
    if (!dragged) return;
    const { top, height } = list.getBoundingClientRect();
    const place = Math.floor(((pointerY - top) / height) * rows.length);
    moveTo(dragged, place);
  }

  function moveTo(row: Row, place: number) {
    const target = Math.min(Math.max(place, 0), rows.length - 1);
    if (rows[target].key !== row.key) onMove(row.item, target);
  }

  function scrollNearEdge() {
    const isNearTop = pointerY < SCROLL_ZONE_PX;
    const isNearBottom = pointerY > innerHeight - SCROLL_ZONE_PX;
    if (isNearTop || isNearBottom) {
      scrollBy(0, isNearTop ? -SCROLL_STEP_PX : SCROLL_STEP_PX);
      moveToPointer();
    }
    frame = requestAnimationFrame(scrollNearEdge);
  }

  function drop() {
    stopListening();
    if (dragged) onMoved?.();
    dragged = null;
  }

  function stopListening() {
    cancelAnimationFrame(frame);
    removeEventListener("pointermove", drag);
    removeEventListener("pointerup", drop);
    removeEventListener("pointercancel", drop);
  }

  function moveByKey(
    event: KeyboardEvent & { currentTarget: HTMLElement },
    row: Row,
    place: number,
  ) {
    const step = STEPS[event.key];
    if (step === undefined) return;
    event.preventDefault();
    const handle = event.currentTarget;
    moveTo(row, place + step);
    onMoved?.();
    // The browser drops the focus when the row moves within the page.
    requestAnimationFrame(() => handle.focus());
  }

  $effect(() => stopListening);
</script>

<ul class="rows" bind:this={list}>
  {#each rows as row, place (row.key)}
    <li
      class={[
        "sortable",
        { "sortable--numbered": isNumbered, "is-dragged": row.key === dragged?.key },
      ]}
    >
      {#if isNumbered}
        <span class="sortable__place" aria-hidden="true">{row.isPlaying ? ">" : place + 1}</span>
      {/if}
      <button
        type="button"
        class="icon-button sortable__handle"
        aria-label={`Move ${row.title}. Use the up and down arrow keys.`}
        onpointerdown={(event) => startDrag(event, row)}
        onkeydown={(event) => moveByKey(event, row, place)}
      >
        {#if grip}
          {@render grip(row)}
        {:else}
          <Icon name="handle" />
        {/if}
      </button>
      <div
        class={["row", "song", "stretch", { "is-missing": row.isMissing }]}
        aria-current={row.isPlaying ? "true" : undefined}
      >
        <button
          type="button"
          class="stretch__target"
          aria-label={`Play ${row.title} by ${row.artist}`}
          aria-current={row.isPlaying ? "true" : undefined}
          disabled={row.isMissing}
          onclick={() => onSelect(row.item)}
        ></button>
        {#if cells}
          {@render cells(row)}
        {:else}
          <span class="song__title">{row.title}</span>
          <ArtistLink class="song__artist" name={row.artist} />
        {/if}
      </div>
      <button
        type="button"
        class="icon-button"
        aria-label={`Remove ${row.title}`}
        onclick={() => onRemove(row.item)}
      >
        <Icon name="remove" />
      </button>
    </li>
  {/each}
</ul>

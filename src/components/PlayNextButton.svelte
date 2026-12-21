<script lang="ts">
  import Icon from "./Icon.svelte";

  let { title, onPlayNext }: { title: string; onPlayNext: () => void } = $props();

  const CONFIRMATION_MS = 1500;

  let isAdded = $state(false);
  let timer: ReturnType<typeof setTimeout> | undefined;

  function add() {
    onPlayNext();
    isAdded = true;
    clearTimeout(timer);
    timer = setTimeout(() => (isAdded = false), CONFIRMATION_MS);
  }

  $effect(() => () => clearTimeout(timer));
</script>

<button
  type="button"
  class={["icon-button", "play-next", { "is-added": isAdded }]}
  title="Play next"
  aria-label={isAdded ? `${title} plays next` : `Play ${title} next`}
  onclick={add}
>
  <Icon name={isAdded ? "done" : "add"} />
</button>

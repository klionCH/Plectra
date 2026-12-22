<script lang="ts" module>
  export type Message = { text: string; isProblem?: boolean; undo?: () => void };
</script>

<script lang="ts">
  import Icon from "./Icon.svelte";

  let { message, onClose }: { message: Message; onClose: () => void } = $props();

  const VISIBLE_MS = 6000;

  /** Problems stay until they are closed, so nobody misses them. */
  $effect(() => {
    if (message.isProblem) return;
    const timer = setTimeout(onClose, VISIBLE_MS);
    return () => clearTimeout(timer);
  });

  function undo() {
    message.undo?.();
    onClose();
  }
</script>

<div class="notice" role={message.isProblem ? "alert" : "status"}>
  <p class={["notice__text", { "is-problem": message.isProblem }]}>{message.text}</p>
  {#if message.undo}
    <button type="button" class="button button--secondary" onclick={undo}>Undo</button>
  {/if}
  <button type="button" class="icon-button" aria-label="Close message" onclick={onClose}>
    <Icon name="remove" />
  </button>
</div>

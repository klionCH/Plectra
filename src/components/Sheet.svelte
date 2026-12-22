<script lang="ts">
  import { onMount, type Snippet } from "svelte";
  import { closeOnBack } from "../lib/overlay";

  type Props = { title: string; problem: string; onClose: () => void; children: Snippet };
  let { title, problem, onClose, children }: Props = $props();

  let dialog: HTMLDialogElement;

  onMount(() => {
    dialog.showModal();
    return closeOnBack(() => dialog.close());
  });

  function closeFromOutside(event: MouseEvent) {
    if (event.target === dialog) dialog.close();
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
<dialog
  class="sheet glass"
  aria-labelledby="sheet-title"
  bind:this={dialog}
  onclose={onClose}
  onclick={closeFromOutside}
>
  <div class="sheet__content">
    <h2 id="sheet-title" class="sheet__title">{title}</h2>
    {@render children()}
    <button type="button" class="button button--secondary" onclick={() => dialog.close()}>Cancel</button>
    <p class="sheet__problem" role="alert">{problem}</p>
  </div>
</dialog>

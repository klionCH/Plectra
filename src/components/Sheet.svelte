<script lang="ts">
  import { onMount, type Snippet } from "svelte";
  import { closeOnBack } from "../lib/overlay";

  type Props = {
    title: string;
    /** The one button that does what the sheet is for. Enter presses it too. */
    action: string;
    isBusy: boolean;
    problem: string;
    onSubmit: () => void;
    onClose: () => void;
    children: Snippet;
  };
  let { title, action, isBusy, problem, onSubmit, onClose, children }: Props = $props();

  let dialog: HTMLDialogElement;

  onMount(() => {
    dialog.showModal();
    return closeOnBack(() => dialog.close());
  });

  function closeFromOutside(event: MouseEvent) {
    if (event.target === dialog) dialog.close();
  }

  function submit(event: SubmitEvent) {
    event.preventDefault();
    onSubmit();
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
  <form class="sheet__content" onsubmit={submit}>
    <h2 id="sheet-title" class="sheet__title">{title}</h2>
    {@render children()}
    <p class="sheet__problem" role="alert">{problem}</p>
    <div class="sheet__actions">
      <button type="button" class="button" onclick={() => dialog.close()}>Cancel</button>
      <button type="submit" class="button button--primary" disabled={isBusy}>{action}</button>
    </div>
  </form>
</dialog>

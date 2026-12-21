<script lang="ts">
  import { onMount } from "svelte";

  type Props = {
    name?: string;
    action: string;
    isBusy: boolean;
    onSubmit: (name: string) => void;
  };
  let { name = "", action, isBusy, onSubmit }: Props = $props();

  let field: HTMLInputElement;

  onMount(() => field.select());

  function submit(event: SubmitEvent) {
    event.preventDefault();
    onSubmit(field.value);
  }
</script>

<form class="sheet__form" onsubmit={submit}>
  <input
    class="input"
    name="playlist-name"
    aria-label="Playlist name"
    placeholder="Name"
    autocomplete="off"
    maxlength="100"
    required
    value={name}
    bind:this={field}
  />
  <button type="submit" class="button button--primary" disabled={isBusy}>{action}</button>
</form>

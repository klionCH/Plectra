<script lang="ts">
  import { onMount } from "svelte";

  let { name = $bindable() }: { name: string } = $props();

  let field: HTMLInputElement;

  onMount(() => field.select());
</script>

<label class="field">
  <span class="field__label">Name</span>
  <input
    class="input"
    name="playlist-name"
    autocomplete="off"
    maxlength="100"
    required
    bind:value={name}
    bind:this={field}
  />
</label>

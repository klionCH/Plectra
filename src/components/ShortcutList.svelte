<script lang="ts">
  import { ALL_SHORTCUTS } from "../lib/shortcuts";
</script>

<section class="setting-group" aria-labelledby="keyboard-settings">
  <h2 class="setting-group__title" id="keyboard-settings">Keyboard</h2>
  <ul class="rows">
    {#each ALL_SHORTCUTS as { keys, description } (keys)}
      <li class="setting">
        <span class="setting__text">{description}</span>
        <kbd class="setting__keys">{keys}</kbd>
      </li>
    {/each}
  </ul>
</section>

<script lang="ts">
  import { ALL_SHORTCUTS } from "../lib/shortcuts";
</script>

<ul class="rows">
  {#each ALL_SHORTCUTS as { keys, description } (keys)}
    <li class="shortcut">
      <span>{description}</span>
      <kbd class="shortcut__keys">{keys}</kbd>
    </li>
  {/each}
</ul>

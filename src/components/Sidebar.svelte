<script lang="ts">
  import type { Snippet } from "svelte";
  import Lettering from "./Lettering.svelte";

  /** Every tab shows its own links in the same sidebar, with the lettering in the same place. */
  let { children }: { children: Snippet } = $props();
</script>

<aside class="sidebar">
  <div class="sidebar__content">
    {@render children()}
  </div>
  <Lettering />
</aside>

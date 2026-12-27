<script lang="ts">
  import { artistLink } from "../lib/routes";

  let { name, class: className }: { name: string; class: string } = $props();
</script>

<a class={["artist-link", className]} href={artistLink(name)}>{name}</a>

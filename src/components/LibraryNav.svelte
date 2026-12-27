<script lang="ts" module>
  export const LIBRARY_VIEWS = [
    { page: "albums", label: "Albums", icon: "album" },
    { page: "artists", label: "Artists", icon: "artist" },
    { page: "songs", label: "Songs", icon: "song" },
  ] as const;

  export type LibraryView = (typeof LIBRARY_VIEWS)[number]["page"];
</script>

<script lang="ts">
  import Icon from "./Icon.svelte";

  /** The view to mark. An album counts as part of the albums, an artist of the artists. */
  let { current }: { current: LibraryView | undefined } = $props();
</script>

<nav class="sidebar__links" aria-label="Library">
  {#each LIBRARY_VIEWS as { page, label, icon } (page)}
    <a
      class="row sidebar__link"
      href={`#/${page}`}
      aria-current={page === current ? "page" : undefined}
    >
      <Icon name={icon} />
      {label}
    </a>
  {/each}
</nav>

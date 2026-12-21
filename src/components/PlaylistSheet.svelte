<script lang="ts" module>
  import type { Playlist } from "../lib/api";

  export type PlaylistTask =
    | { kind: "create"; songs: number[] }
    | { kind: "add"; songs: number[] }
    | { kind: "rename"; playlist: Playlist }
    | { kind: "delete"; playlist: Playlist }
    | { kind: "signOut" };
</script>

<script lang="ts">
  import { messageFor } from "../lib/errors";
  import type { Playlists } from "../lib/playlists.svelte";
  import NameForm from "./NameForm.svelte";
  import Sheet from "./Sheet.svelte";

  type Props = {
    task: PlaylistTask;
    playlists: Playlists;
    onTask: (task: PlaylistTask) => void;
    onClose: () => void;
    onCreated: (playlist: Playlist, songs: number[]) => void;
    onAdded: (playlist: Playlist) => void;
    onRenamed: (playlist: Playlist) => void;
    onDeleted: () => void;
    onSignOut: () => void;
  };
  let {
    task,
    playlists,
    onTask,
    onClose,
    onCreated,
    onAdded,
    onRenamed,
    onDeleted,
    onSignOut,
  }: Props = $props();

  const TITLES: Record<PlaylistTask["kind"], string> = {
    create: "New playlist",
    add: "Add to playlist",
    rename: "Rename playlist",
    delete: "Delete playlist",
    signOut: "Sign out",
  };

  let isBusy = $state(false);
  let problem = $state("");

  /** The sheet stays open if something goes wrong, so nothing has to be entered again. */
  async function run<Result>(action: () => Promise<Result>, onDone: (result: Result) => void) {
    if (isBusy) return;
    isBusy = true;
    problem = "";
    try {
      onDone(await action());
    } catch (error) {
      problem = messageFor(error);
    } finally {
      isBusy = false;
    }
  }

  function createInstead(songs: number[]) {
    problem = "";
    onTask({ kind: "create", songs });
  }
</script>

<Sheet title={TITLES[task.kind]} {problem} {onClose}>
  {#if task.kind === "create"}
    {const songs = $derived(task.songs)}
    <NameForm
      action="Create"
      {isBusy}
      onSubmit={(name) =>
        run(
          () => playlists.create(name, songs),
          (playlist) => onCreated(playlist, songs),
        )}
    />
  {:else if task.kind === "add"}
    {const songs = $derived(task.songs)}
    <ul class="rows sheet__list">
      {#each playlists.all as playlist (playlist.file)}
        <li>
          <button
            type="button"
            class="row"
            disabled={isBusy}
            onclick={() => run(() => playlists.add(playlist.file, songs), onAdded)}
          >
            {playlist.name}
          </button>
        </li>
      {/each}
    </ul>
    <button
      type="button"
      class="button button--primary"
      disabled={isBusy}
      onclick={() => createInstead(songs)}
    >
      New playlist
    </button>
  {:else if task.kind === "rename"}
    {const playlist = $derived(task.playlist)}
    <NameForm
      name={playlist.name}
      action="Rename"
      {isBusy}
      onSubmit={(name) => run(() => playlists.rename(playlist.file, name), onRenamed)}
    />
  {:else if task.kind === "signOut"}
    <p>Some playlist changes are not on your Nextcloud yet. Signing out deletes them.</p>
    <button type="button" class="button button--primary" onclick={onSignOut}>Sign out anyway</button>
  {:else}
    {const playlist = $derived(task.playlist)}
    <p>“{playlist.name}” will be deleted from your Nextcloud. Your songs stay.</p>
    <button
      type="button"
      class="button button--primary"
      disabled={isBusy}
      onclick={() => run(() => playlists.delete(playlist.file), onDeleted)}
    >
      Delete
    </button>
  {/if}
</Sheet>

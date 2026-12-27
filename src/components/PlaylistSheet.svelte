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
  import { untrack } from "svelte";
  import { messageFor } from "../lib/errors";
  import { choiceChanges, chosenAtStart, describeChoice, withoutSongs } from "../lib/playlist-choice";
  import type { Playlists } from "../lib/playlists.svelte";
  import NameField from "./NameField.svelte";
  import PlaylistChoice from "./PlaylistChoice.svelte";
  import Sheet from "./Sheet.svelte";

  type Props = {
    task: PlaylistTask;
    playlists: Playlists;
    streamUrl: string;
    albumsOf: (playlist: Playlist) => number[];
    onTask: (task: PlaylistTask) => void;
    onClose: () => void;
    onCreated: (playlist: Playlist, songs: number[]) => void;
    /** `notice` is empty when nothing changed. */
    onChosen: (notice: string) => void;
    onRenamed: (playlist: Playlist) => void;
    onDeleted: () => void;
    onSignOut: () => void;
  };
  let {
    task,
    playlists,
    streamUrl,
    albumsOf,
    onTask,
    onClose,
    onCreated,
    onChosen,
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
  const ACTIONS: Record<PlaylistTask["kind"], string> = {
    create: "Create",
    add: "Save",
    rename: "Rename",
    delete: "Delete",
    signOut: "Sign out",
  };

  let isBusy = $state(false);
  let problem = $state("");
  let name = $state(untrack(() => (task.kind === "rename" ? task.playlist.name : "")));
  /** What the playlists hold. Each saved change moves it, so trying again repeats nothing. */
  let saved = $state.raw(
    untrack(() => (task.kind === "add" ? chosenAtStart(playlists.all, task.songs) : new Set<string>())),
  );
  let chosen = $state.raw(untrack(() => saved));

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

  async function saveChoice(songs: number[]): Promise<string> {
    const changes = choiceChanges(playlists.all, saved, chosen);
    const notice = describeChoice(changes, (file) => playlists.find(file)?.name ?? file);
    for (const file of changes.addTo) {
      await playlists.add(file, songs);
      saved = new Set(saved).add(file);
    }
    for (const file of changes.removeFrom) {
      const playlist = playlists.find(file);
      if (playlist) await playlists.edit(file, withoutSongs(playlist.entries, songs));
      saved = new Set([...saved].filter((kept) => kept !== file));
    }
    return notice;
  }

  function submit() {
    switch (task.kind) {
      case "create": {
        const songs = task.songs;
        return run(
          () => playlists.create(name, songs),
          (playlist) => onCreated(playlist, songs),
        );
      }
      case "add": {
        const songs = task.songs;
        return run(() => saveChoice(songs), onChosen);
      }
      case "rename": {
        const file = task.playlist.file;
        return run(() => playlists.rename(file, name), onRenamed);
      }
      case "delete": {
        const file = task.playlist.file;
        return run(() => playlists.delete(file), onDeleted);
      }
      case "signOut":
        return onSignOut();
    }
  }

  function createInstead(songs: number[]) {
    problem = "";
    onTask({ kind: "create", songs });
  }
</script>

<Sheet
  title={TITLES[task.kind]}
  action={ACTIONS[task.kind]}
  {isBusy}
  {problem}
  onSubmit={submit}
  {onClose}
>
  {#if task.kind === "create" || task.kind === "rename"}
    <NameField bind:name />
  {:else if task.kind === "add"}
    {const songs = $derived(task.songs)}
    <PlaylistChoice
      playlists={playlists.all}
      {chosen}
      {streamUrl}
      {albumsOf}
      onChange={(next) => (chosen = next)}
      onCreate={() => createInstead(songs)}
    />
  {:else if task.kind === "signOut"}
    <p>Some playlist changes are not on your Nextcloud yet. Signing out deletes them.</p>
  {:else}
    <p>“{task.playlist.name}” will be deleted from your Nextcloud. Your songs stay.</p>
  {/if}
</Sheet>

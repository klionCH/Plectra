<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "../lib/api";
  import { messageFor } from "../lib/errors";

  let { onDone, onCancel }: { onDone: () => void; onCancel?: () => void } = $props();

  let path = $state("");
  let folders = $state.raw<string[]>([]);
  let isLoading = $state(true);
  let problem = $state("");

  const nameOf = (folder: string) => folder.slice(folder.lastIndexOf("/") + 1);
  const parentOf = (folder: string) => folder.slice(0, Math.max(folder.lastIndexOf("/"), 0));

  onMount(() => open(""));

  async function open(folder: string) {
    path = folder;
    folders = [];
    isLoading = true;
    problem = "";
    try {
      const found = await api.listFolders(folder);
      if (path === folder) folders = found;
    } catch (error) {
      if (path === folder) problem = messageFor(error);
    } finally {
      if (path === folder) isLoading = false;
    }
  }

  async function choose() {
    problem = "";
    try {
      await api.chooseFolder(path);
      onDone();
    } catch (error) {
      problem = messageFor(error);
    }
  }
</script>

<main class="folders">
  <header class="folders__header">
    <h1>Choose your music folder</h1>
    <p class="folders__path">/{path}</p>
  </header>

  <ul class="folders__list" aria-busy={isLoading}>
    {#if path !== ""}
      <li>
        <button type="button" class="row" onclick={() => open(parentOf(path))}>.. Back</button>
      </li>
    {/if}
    {#each folders as folder (folder)}
      <li>
        <button type="button" class="row" onclick={() => open(folder)}>{nameOf(folder)}/</button>
      </li>
    {/each}
    {#if isLoading}
      <li class="folders__note">Loading folders</li>
    {:else if problem}
      <li class="folders__note">
        <p role="alert">{problem}</p>
        <button type="button" class="button button--secondary" onclick={() => open(path)}>Try again</button>
      </li>
    {:else if folders.length === 0}
      <li class="folders__note">No folders in here</li>
    {/if}
  </ul>

  <footer class="folders__actions">
    <button
      type="button"
      class="button button--primary"
      disabled={isLoading || problem !== ""}
      onclick={choose}
    >
      {path === "" ? "Use all folders" : "Use this folder"}
    </button>
    {#if onCancel}
      <button type="button" class="button button--secondary" onclick={onCancel}>Cancel</button>
    {/if}
  </footer>
</main>

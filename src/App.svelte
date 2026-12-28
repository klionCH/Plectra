<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "./lib/api";
  import type { LibraryState } from "./lib/api";
  import { followPlayback } from "./lib/background-playback";
  import { messageFor } from "./lib/errors";
  import { Player } from "./lib/player.svelte";
  import { forgetPlayback } from "./lib/resume";
  import { followShortcuts } from "./lib/shortcuts";
  import { describeTimeline, followSystemButtons } from "./lib/system-media";
  import ChooseFolder from "./screens/ChooseFolder.svelte";
  import LibraryScreen from "./screens/Library.svelte";
  import SignIn from "./screens/SignIn.svelte";

  const player = new Player(new Audio(), new Audio());
  followSystemButtons(player);
  followShortcuts(window, player);

  let library = $state.raw<LibraryState | null>(null);
  let isChangingFolder = $state(false);
  let problem = $state("");

  onMount(load);
  $effect(() => followPlayback(player.isPlaying));
  $effect(() => describeTimeline(player.timeline, player.duration));

  async function load() {
    problem = "";
    try {
      library = await api.libraryState();
      isChangingFolder = false;
    } catch (error) {
      problem = messageFor(error);
    }
  }

  async function signOut() {
    player.stop();
    forgetPlayback();
    try {
      await api.signOut();
      await load();
    } catch (error) {
      problem = messageFor(error);
    }
  }
</script>

{#if problem}
  <main class="step">
    <h1>The app can’t continue</h1>
    <p role="alert">{problem}</p>
    <button type="button" class="button button--primary" onclick={load}>Try again</button>
  </main>
{:else if library?.step === "signedOut"}
  <SignIn onDone={load} />
{:else if library?.step === "needsFolder"}
  <ChooseFolder onDone={load} />
{:else if library?.step === "ready" && isChangingFolder}
  <ChooseFolder onDone={load} onCancel={() => (isChangingFolder = false)} />
{:else if library?.step === "ready"}
  <LibraryScreen
    {player}
    streamUrl={library.streamUrl}
    onChangeFolder={() => (isChangingFolder = true)}
    onSignOut={signOut}
  />
{/if}

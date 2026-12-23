<script lang="ts">
  import * as api from "../lib/api";
  import { messageFor } from "../lib/errors";
  import { songCount } from "../lib/playlist-entries";
  import { describeDay } from "../lib/time";
  import Switch from "./Switch.svelte";

  let {
    songTotal,
    isScanning,
    onScan,
    onChangeFolder,
    onSignOut,
  }: {
    songTotal: number;
    isScanning: boolean;
    onScan: () => void;
    onChangeFolder: () => void;
    onSignOut: () => void;
  } = $props();

  let settings = $state.raw<api.NextcloudSettings | null>(null);
  let problem = $state("");

  const scanState = $derived.by(() => {
    if (isScanning) return "Looking for changes";
    if (!settings) return "";
    if (settings.lastScan === null) return "Not scanned yet";
    return `Last scanned ${describeDay(new Date(settings.lastScan), new Date())}`;
  });

  // Loads again after every scan, which changes the time of the last one.
  $effect(() => {
    if (!isScanning) void load();
  });

  async function load() {
    try {
      settings = await api.nextcloudSettings();
    } catch (error) {
      problem = messageFor(error);
    }
  }

  async function changeScanOnOpen(scanOnOpen: boolean) {
    if (!settings) return;
    const previous = settings;
    settings = { ...settings, scanOnOpen };
    try {
      await api.setScanOnOpen(scanOnOpen);
    } catch (error) {
      settings = previous;
      problem = messageFor(error);
    }
  }

  /** The address without its scheme, as people write it. */
  function serverName(server: string): string {
    const { host, pathname } = new URL(server);
    return host + pathname.replace(/\/$/, "");
  }
</script>

{#if problem}
  <p class="setting-problem" role="alert">{problem}</p>
{/if}
<section class="setting-group" aria-labelledby="library-settings">
  <h2 class="setting-group__title" id="library-settings">Library</h2>
  <ul class="rows">
    <li class="setting">
      <span class="setting__text">
        Music folder
        <span class="setting__detail">/{settings?.musicFolder ?? ""}</span>
      </span>
      <button type="button" class="button button--secondary" onclick={onChangeFolder}>
        Change
      </button>
    </li>
    <li class="setting">
      <span class="setting__text">
        {songCount(songTotal)}
        <span class="setting__detail">{scanState}</span>
      </span>
      <button type="button" class="button button--primary" disabled={isScanning} onclick={onScan}>
        Scan again
      </button>
    </li>
    <li class="setting">
      <span class="setting__text">
        Scan when the app opens
        <span class="setting__detail">Finds music added since the last scan</span>
      </span>
      <Switch
        label="Scan when the app opens"
        isOn={settings?.scanOnOpen ?? true}
        onChange={changeScanOnOpen}
      />
    </li>
  </ul>
</section>
<section class="setting-group" aria-labelledby="account-settings">
  <h2 class="setting-group__title" id="account-settings">Account</h2>
  <ul class="rows">
    <li class="setting">
      <span class="setting__text">
        Signed in as {settings?.loginName ?? ""}
        <span class="setting__detail">{settings ? serverName(settings.server) : ""}</span>
      </span>
      <button type="button" class="button button--secondary" onclick={onSignOut}>Sign out</button>
    </li>
  </ul>
</section>

<script lang="ts">
  import type { Snippet } from "svelte";
  import { MediaQuery } from "svelte/reactivity";
  import BehaviorSettings from "../components/BehaviorSettings.svelte";
  import NextcloudSettings from "../components/NextcloudSettings.svelte";
  import ShortcutList from "../components/ShortcutList.svelte";
  import ThemeSettings from "../components/ThemeSettings.svelte";
  import { WIDE_WINDOW } from "../lib/layout";
  import { settingsLink, SETTINGS_SECTIONS, type SettingsSection } from "../lib/routes";
  const FIRST_SECTION: SettingsSection = SETTINGS_SECTIONS[0];

  let {
    section,
    songTotal,
    isScanning,
    onSwitch,
    onScan,
    onChangeFolder,
    onSignOut,
  }: {
    section?: SettingsSection;
    songTotal: number;
    isScanning: boolean;
    /** Shows another address without adding a step for the back button. */
    onSwitch: (hash: string) => void;
    onScan: () => void;
    onChangeFolder: () => void;
    onSignOut: () => void;
  } = $props();

  const SECTIONS: Record<SettingsSection, { title: string; content: Snippet }> = {
    theme: { title: "Theme", content: theme },
    behavior: { title: "Behavior", content: behaviorSection },
    shortcuts: { title: "Shortcuts", content: shortcuts },
    nextcloud: { title: "Nextcloud", content: nextcloud },
  };

  const isWide = new MediaQuery(WIDE_WINDOW);
  const shown = $derived(section ?? (isWide.current ? FIRST_SECTION : undefined));
  const isListVisible = $derived(isWide.current || !shown);
  const title = $derived(shown && !isListVisible ? SECTIONS[shown].title : "Settings");

  /**
   * Going from one section to another is not a step of its own, so the back button leaves the
   * settings. Only opening a section from the list on a phone is a step, to return to the list.
   */
  function open(event: MouseEvent, id: SettingsSection) {
    if (!shown) return;
    event.preventDefault();
    onSwitch(settingsLink(id));
  }
</script>

{#snippet theme()}
  <ThemeSettings />
{/snippet}
{#snippet behaviorSection()}
  <BehaviorSettings />
{/snippet}
{#snippet shortcuts()}
  <ShortcutList />
{/snippet}
{#snippet nextcloud()}
  <NextcloudSettings {songTotal} {isScanning} {onScan} {onChangeFolder} {onSignOut} />
{/snippet}

<h1 class="library__title">{title}</h1>
<div class="settings">
  {#if isListVisible}
    <nav aria-label="Settings">
      <ul class="rows">
        {#each SETTINGS_SECTIONS as id (id)}
          <li>
            <a
              class="row settings__section"
              href={settingsLink(id)}
              aria-current={id === shown ? "page" : undefined}
              onclick={(event) => open(event, id)}
            >
              <span class="settings__name">{SECTIONS[id].title}</span>
            </a>
          </li>
        {/each}
      </ul>
    </nav>
  {/if}
  {#if shown}
    <section aria-label={SECTIONS[shown].title}>
      {@render SECTIONS[shown].content()}
    </section>
  {/if}
</div>

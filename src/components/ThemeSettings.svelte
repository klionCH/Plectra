<script lang="ts">
  import { systemColor } from "../lib/system-color.svelte";
  import Slider from "./Slider.svelte";
  import Switch from "./Switch.svelte";
  import {
    accentColor,
    applyTheme,
    isSameTheme,
    loadTheme,
    MAX_HUE,
    PRESETS,
    saveTheme,
    type Theme,
  } from "../lib/theme";

  const HUE_KEY_STEP = 5;
  const INTENSITY_KEY_STEP = 0.05;

  const formatHue = (hue: number) => `${Math.round(hue)}°`;
  const formatIntensity = (intensity: number) => `${Math.round(intensity * 100)}%`;

  let ownTheme = $state.raw(loadTheme());
  const theme = $derived(
    systemColor.isFollowed ? { ...ownTheme, hue: systemColor.hue ?? ownTheme.hue } : ownTheme,
  );

  function preview(changed: Theme) {
    ownTheme = changed;
    applyTheme(changed);
  }

  function choose(changed: Theme) {
    preview(changed);
    saveTheme(changed);
  }

  /** Turning it off keeps the system's color as the own one, so nothing jumps. */
  function followSystem(isOn: boolean) {
    ownTheme = theme;
    systemColor.choose(isOn);
  }
</script>

{#snippet strength()}
  <li class="setting setting--slider">
    <span class="setting__text">Strength</span>
    <span class="setting__value">{formatIntensity(theme.intensity)}</span>
    <Slider
      label="Strength"
      value={theme.intensity}
      max={1}
      keyStep={INTENSITY_KEY_STEP}
      format={formatIntensity}
      onChange={(intensity) => choose({ ...theme, intensity })}
      onDrag={(intensity) => preview({ ...theme, intensity })}
    />
  </li>
{/snippet}

<section class="setting-group" aria-labelledby="color-presets">
  <h2 class="setting-group__title" id="color-presets">Colors</h2>
  <ul>
    {#if systemColor.hue !== undefined}
      <li class="setting">
        <span class="setting__text">Use the system color</span>
        <Switch
          label="Use the system color"
          isOn={systemColor.isChosen}
          onChange={followSystem}
        />
      </li>
    {/if}
    {#if systemColor.isFollowed}
      {@render strength()}
    {:else}
      {#each PRESETS as { name, hue, intensity } (name)}
        {const isChosen = $derived(isSameTheme(theme, { hue, intensity }))}
        <li>
          <button
            type="button"
            class="row preset"
            aria-pressed={isChosen}
            onclick={() => choose({ hue, intensity })}
          >
            <span class="preset__name">{name}</span>
            <span class="preset__color" style:background={accentColor({ hue, intensity })}></span>
          </button>
        </li>
      {/each}
    {/if}
  </ul>
</section>
{#if !systemColor.isFollowed}
  <section class="setting-group" aria-labelledby="own-color">
    <h2 class="setting-group__title" id="own-color">Your own color</h2>
    <ul>
      <li class="setting setting--slider">
        <span class="setting__text">Color</span>
        <span class="setting__value">{formatHue(theme.hue)}</span>
        <Slider
          label="Color"
          value={theme.hue}
          max={MAX_HUE}
          keyStep={HUE_KEY_STEP}
          format={formatHue}
          onChange={(hue) => choose({ ...theme, hue })}
          onDrag={(hue) => preview({ ...theme, hue })}
        />
      </li>
      {@render strength()}
    </ul>
  </section>
{/if}

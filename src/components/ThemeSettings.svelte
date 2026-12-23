<script lang="ts">
  import Slider from "./Slider.svelte";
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

  let theme = $state.raw(loadTheme());

  function preview(changed: Theme) {
    theme = changed;
    applyTheme(changed);
  }

  function choose(changed: Theme) {
    preview(changed);
    saveTheme(changed);
  }
</script>

<section class="setting-group" aria-labelledby="color-presets">
  <h2 class="setting-group__title" id="color-presets">Colors</h2>
  <ul class="rows">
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
  </ul>
</section>
<section class="setting-group" aria-labelledby="own-color">
  <h2 class="setting-group__title" id="own-color">Your own color</h2>
  <ul class="rows">
    <li class="setting setting--slider">
      <span class="setting__text">
        Color
        <span class="setting__detail">{formatHue(theme.hue)}</span>
      </span>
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
    <li class="setting setting--slider">
      <span class="setting__text">
        Strength
        <span class="setting__detail">{formatIntensity(theme.intensity)}</span>
      </span>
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
  </ul>
</section>

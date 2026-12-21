<script lang="ts">
  import Slider from "../components/Slider.svelte";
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

<h1 class="library__title">Settings</h1>
<h2 class="settings__heading">Color theme</h2>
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
        <span class="preset__color" style:background={accentColor({ hue, intensity })}></span>
        <span class="preset__name">{name}</span>
      </button>
    </li>
  {/each}
</ul>
<h2 class="settings__heading">Your own color</h2>
<div class="settings__sliders">
  <span>Color</span>
  <Slider
    label="Color"
    value={theme.hue}
    max={MAX_HUE}
    keyStep={HUE_KEY_STEP}
    format={(hue) => `${Math.round(hue)}°`}
    onChange={(hue) => choose({ ...theme, hue })}
    onDrag={(hue) => preview({ ...theme, hue })}
  />
  <span>Strength</span>
  <Slider
    label="Strength"
    value={theme.intensity}
    max={1}
    keyStep={INTENSITY_KEY_STEP}
    format={(intensity) => `${Math.round(intensity * 100)}%`}
    onChange={(intensity) => choose({ ...theme, intensity })}
    onDrag={(intensity) => preview({ ...theme, intensity })}
  />
</div>

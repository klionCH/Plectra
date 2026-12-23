<script lang="ts">
  import { describeWait, longerWait, shorterWait } from "../lib/behavior";
  import { behavior, changeBehavior } from "../lib/behavior.svelte";
  import Icon from "./Icon.svelte";
  import Switch from "./Switch.svelte";

  const wait = $derived(behavior.idleSeconds);
  const isOff = $derived(!behavior.opensPlayerWhenIdle);
</script>

<section class="setting-group" aria-labelledby="player-behavior">
  <h2 class="setting-group__title" id="player-behavior">Player</h2>
  <ul>
    <li class="setting">
      <span class="setting__text">Open the player when idle</span>
      <Switch
        label="Open the player when idle"
        isOn={behavior.opensPlayerWhenIdle}
        onChange={(isOn) => changeBehavior({ opensPlayerWhenIdle: isOn })}
      />
    </li>
    <li class="setting">
      <span class="setting__text">Wait before opening</span>
      <span class="stepper">
        <button
          type="button"
          class="icon-button"
          aria-label="Shorter wait"
          disabled={isOff || shorterWait(wait) === wait}
          onclick={() => changeBehavior({ idleSeconds: shorterWait(wait) })}
        >
          <Icon name="subtract" />
        </button>
        <span class={["stepper__value", { "is-off": isOff }]} aria-live="polite">
          {describeWait(wait)}
        </span>
        <button
          type="button"
          class="icon-button"
          aria-label="Longer wait"
          disabled={isOff || longerWait(wait) === wait}
          onclick={() => changeBehavior({ idleSeconds: longerWait(wait) })}
        >
          <Icon name="add" />
        </button>
      </span>
    </li>
  </ul>
</section>

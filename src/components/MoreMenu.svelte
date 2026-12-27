<script lang="ts">
  import Icon from "./Icon.svelte";

  type Action = { label: string; run: () => void };
  let { actions }: { actions: Action[] } = $props();

  /** Several menus can be on one page, each with its own button. */
  const id = $props.id();

  let button: HTMLElement;
  let menu: HTMLElement;
  let top = $state(0);
  let right = $state(0);

  /** Opens below its button, with their right edges in line. */
  function place(event: ToggleEvent) {
    if (event.newState !== "open") return;
    const { bottom, right: buttonRight } = button.getBoundingClientRect();
    top = bottom;
    right = document.documentElement.clientWidth - buttonRight;
  }

  function choose(action: Action) {
    menu.hidePopover();
    action.run();
  }
</script>

<svelte:window onscroll={() => menu.hidePopover()} />

<button
  type="button"
  class="icon-button"
  aria-label="More"
  title="More"
  popovertarget={id}
  bind:this={button}
>
  <Icon name="more" />
</button>
<div
  {id}
  class="more__menu glass"
  popover
  style:top={`${top}px`}
  style:right={`${right}px`}
  onbeforetoggle={place}
  bind:this={menu}
>
  {#each actions as action (action.label)}
    <button type="button" class="row" onclick={() => choose(action)}>{action.label}</button>
  {/each}
</div>

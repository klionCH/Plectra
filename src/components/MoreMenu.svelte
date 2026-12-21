<script lang="ts">
  import Icon from "./Icon.svelte";

  type Action = { label: string; run: () => void };
  let { actions }: { actions: Action[] } = $props();

  let menu: HTMLElement;

  function choose(action: Action) {
    menu.hidePopover();
    action.run();
  }
</script>

<div class="more">
  <button type="button" class="icon-button" aria-label="More" popovertarget="more-menu">
    <Icon name="more" />
  </button>
  <div id="more-menu" class="more__menu glass" popover bind:this={menu}>
    {#each actions as action (action.label)}
      <button type="button" class="row" onclick={() => choose(action)}>{action.label}</button>
    {/each}
  </div>
</div>

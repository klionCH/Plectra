<script lang="ts">
  type Props = { url: string; title: string };
  let { url, title }: Props = $props();

  let missingUrl = $state("");
  const isMissing = $derived(url === "" || missingUrl === url);
</script>

<span class="cover">
  {#if isMissing}
    <span class="cover__letter" aria-hidden="true">{title.slice(0, 1).toUpperCase()}</span>
  {:else}
    <img src={url} alt="" loading="lazy" decoding="async" onerror={() => (missingUrl = url)} />
  {/if}
</span>

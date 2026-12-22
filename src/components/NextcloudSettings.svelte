<script lang="ts">
  let {
    onScan,
    onChangeFolder,
    onSignOut,
  }: { onScan: () => void; onChangeFolder: () => void; onSignOut: () => void } = $props();
</script>

<div class="actions">
  <button type="button" class="button button--primary" onclick={onScan}>Scan again</button>
  <button type="button" class="button button--secondary" onclick={onChangeFolder}>
    Change music folder
  </button>
  <button type="button" class="button button--secondary" onclick={onSignOut}>Sign out</button>
</div>

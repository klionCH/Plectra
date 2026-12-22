<script lang="ts">
  let {
    onScan,
    onChangeFolder,
    onSignOut,
  }: { onScan: () => void; onChangeFolder: () => void; onSignOut: () => void } = $props();
</script>

<ul class="rows">
  <li><button type="button" class="row" onclick={onScan}>Scan again</button></li>
  <li><button type="button" class="row" onclick={onChangeFolder}>Change music folder</button></li>
  <li><button type="button" class="row" onclick={onSignOut}>Sign out</button></li>
</ul>

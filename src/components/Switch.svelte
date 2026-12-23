<script lang="ts">
  let {
    label,
    isOn,
    onChange,
  }: { label: string; isOn: boolean; onChange: (isOn: boolean) => void } = $props();
</script>

<button
  type="button"
  role="switch"
  class="switch"
  aria-label={label}
  aria-checked={isOn}
  onclick={() => onChange(!isOn)}
>
  <span aria-hidden="true">{isOn ? "On" : "Off"}</span>
  <span class="switch__track"></span>
</button>

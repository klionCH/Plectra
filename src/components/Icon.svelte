<script lang="ts" module>
  const SHAPES = {
    play: "M6 4 L20 12 L6 20 Z",
    pause: "M6 4 H10 V20 H6 Z M14 4 H18 V20 H14 Z",
    previous: "M5 4 H8 V20 H5 Z M20 4 V20 L8 12 Z",
    next: "M16 4 H19 V20 H16 Z M4 4 L16 12 L4 20 Z",
    more: "M4 10 H8 V14 H4 Z M10 10 H14 V14 H10 Z M16 10 H20 V14 H16 Z",
    volume: "M3 9 H7 L13 4 V20 L7 15 H3 Z M16 8 H18 V16 H16 Z M20 5 H22 V19 H20 Z",
    back: "M16 4 L18 6 L12 12 L18 18 L16 20 L8 12 Z",
    close: "M4 8 L6 6 L12 12 L18 6 L20 8 L12 16 Z",
  };
</script>

<script lang="ts">
  let { name }: { name: keyof typeof SHAPES } = $props();
</script>

<svg class="icon" viewBox="0 0 24 24" aria-hidden="true"><path d={SHAPES[name]} /></svg>

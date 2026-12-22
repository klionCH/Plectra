<script lang="ts" module>
  const SHAPES = {
    play: "M6 4 L20 12 L6 20 Z",
    pause: "M6 4 H10 V20 H6 Z M14 4 H18 V20 H14 Z",
    previous: "M5 4 H8 V20 H5 Z M20 4 V20 L8 12 Z",
    next: "M16 4 H19 V20 H16 Z M4 4 L16 12 L4 20 Z",
    more: "M4 10 H8 V14 H4 Z M10 10 H14 V14 H10 Z M16 10 H20 V14 H16 Z",
    settings:
      "M10.2 4.4 L10.6 1.6 L13.4 1.6 L13.8 4.4 L16.1 5.3 L18.4 3.7 L20.3 5.6 L18.7 7.9 L19.6 10.2 L22.4 10.6 L22.4 13.4 L19.6 13.8 L18.7 16.1 L20.3 18.4 L18.4 20.3 L16.1 18.7 L13.8 19.6 L13.4 22.4 L10.6 22.4 L10.2 19.6 L7.9 18.7 L5.6 20.3 L3.7 18.4 L5.3 16.1 L4.4 13.8 L1.6 13.4 L1.6 10.6 L4.4 10.2 L5.3 7.9 L3.7 5.6 L5.6 3.7 L7.9 5.3 Z M12 8.5 A3.5 3.5 0 1 0 12 15.5 A3.5 3.5 0 1 0 12 8.5 Z",
    volume: "M3 9 H7 L13 4 V20 L7 15 H3 Z M16 8 H18 V16 H16 Z M20 5 H22 V19 H20 Z",
    back: "M16 4 L18 6 L12 12 L18 18 L16 20 L8 12 Z",
    search: "M10 3 A7 7 0 1 0 14.2 15.6 L19.6 21 L21 19.6 L15.6 14.2 A7 7 0 0 0 10 3 Z M10 5 A5 5 0 1 1 10 15 A5 5 0 0 1 10 5 Z",
    shuffle: "M3 6 H8 L16 16 H18 V13 L22 17 L18 21 V18 H15 L7 8 H3 Z M3 16 H7 L9 13.5 L10.3 15.1 L8 18 H3 Z M15 6 H18 V3 L22 7 L18 11 V8 H16 L13.7 10.9 L12.4 9.3 Z",
    repeat: "M4 6 H17 V3 L21 7 L17 11 V8 H6 V12 H4 Z M20 18 H7 V21 L3 17 L7 13 V16 H18 V12 H20 Z",
    repeatOne: "M4 6 H17 V3 L21 7 L17 11 V8 H6 V12 H4 Z M20 18 H7 V21 L3 17 L7 13 V16 H18 V12 H20 Z M11 10 H13 V15 H11 Z",
    queue: "M3 5 H21 V7 H3 Z M3 11 H21 V13 H3 Z M3 17 H13 V19 H3 Z",
    handle: "M4 8 H20 V10 H4 Z M4 14 H20 V16 H4 Z",
    add: "M11 5 H13 V11 H19 V13 H13 V19 H11 V13 H5 V11 H11 Z",
    done: "M4 12 L6 10 L10 14 L18 6 L20 8 L10 18 Z",
    remove: "M6 4.6 L12 10.6 L18 4.6 L19.4 6 L13.4 12 L19.4 18 L18 19.4 L12 13.4 L6 19.4 L4.6 18 L10.6 12 L4.6 6 Z",
    close: "M4 8 L6 6 L12 12 L18 6 L20 8 L12 16 Z",
  };
</script>

<script lang="ts">
  let { name }: { name: keyof typeof SHAPES } = $props();
</script>

<svg class="icon" viewBox="0 0 24 24" aria-hidden="true"><path d={SHAPES[name]} /></svg>

<script lang="ts">
  type Props = {
    label: string;
    value: number;
    max: number;
    /** How far one press of an arrow key moves. */
    keyStep: number;
    format: (value: number) => string;
    /** Called when the value is chosen: on release, or for every key press. */
    onChange: (value: number) => void;
    /** Called while dragging, for values that can be heard or seen at once. */
    onDrag?: (value: number) => void;
  };
  let { label, value, max, keyStep, format, onChange, onDrag }: Props = $props();

  const STEPS: Record<string, number> = { ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1 };

  let rail: HTMLElement;
  /** The value under the pointer, while it hovers or drags. */
  let pointed = $state<number | null>(null);
  let isDragging = $state(false);

  const shown = $derived(isDragging && pointed !== null ? pointed : value);
  const toShare = (amount: number) => (max > 0 ? Math.min(amount / max, 1) : 0);

  function valueAt(event: PointerEvent): number {
    const { left, width } = rail.getBoundingClientRect();
    return Math.min(Math.max((event.clientX - left) / width, 0), 1) * max;
  }

  function startDrag(event: PointerEvent & { currentTarget: HTMLElement }) {
    if (event.button !== 0 || max === 0) return;
    event.currentTarget.setPointerCapture(event.pointerId);
    isDragging = true;
    follow(event);
  }

  function follow(event: PointerEvent) {
    pointed = valueAt(event);
    if (isDragging) onDrag?.(pointed);
  }

  function release(event: PointerEvent) {
    if (!isDragging) return;
    onChange(valueAt(event));
    isDragging = false;
    // A finger leaves no pointer behind that could still hover.
    if (event.pointerType !== "mouse") pointed = null;
  }

  function cancel() {
    isDragging = false;
    pointed = null;
  }

  function leave() {
    if (!isDragging) pointed = null;
  }

  function moveByKey(event: KeyboardEvent) {
    const direction = STEPS[event.key];
    if (direction === undefined) return;
    event.preventDefault();
    onChange(Math.min(Math.max(value + direction * keyStep, 0), max));
  }
</script>

<!-- The input serves the keyboard and screen readers. The pointer is handled here, so the line, the
     handle and the floating value always agree. -->
<div
  class={["slider", { "is-dragging": isDragging }]}
  role="presentation"
  style:--filled={toShare(shown)}
  onpointerdown={startDrag}
  onpointermove={follow}
  onpointerup={release}
  onpointercancel={cancel}
  onpointerleave={leave}
>
  <input
    type="range"
    class="visually-hidden"
    aria-label={label}
    aria-valuetext={format(shown)}
    min="0"
    {max}
    step="any"
    value={shown}
    onkeydown={moveByKey}
    oninput={(event) => onChange(event.currentTarget.valueAsNumber)}
  />
  <span class="slider__rail" bind:this={rail}><span class="slider__fill"></span></span>
  <span class="slider__carrier"><span class="slider__handle"></span></span>
  {#if pointed !== null && max > 0}
    <span class="slider__carrier" style:--filled={toShare(pointed)} aria-hidden="true">
      <span class="slider__value">{format(pointed)}</span>
    </span>
  {/if}
</div>

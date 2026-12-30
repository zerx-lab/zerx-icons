<script lang="ts">
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/color-picker.css";
  import type { ColorSwatchProps } from "./color-picker";

  let { color, size = 28, selected, class: className, style, ref = $bindable(), ...rest }: ColorSwatchProps = $props();
</script>

<button
  bind:this={ref}
  type="button"
  aria-label={`Select color ${color}`}
  aria-pressed={selected}
  {...rest}
  class={["zx-color-swatch", className]}
  data-selected={selected ? "" : undefined}
  style={`--zx-swatch: ${color}; width: ${size}px; height: ${size}px; ${style ?? ""}`}
></button>

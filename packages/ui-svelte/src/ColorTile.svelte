<script lang="ts">
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/color-picker.css";
  import type { ColorTileProps } from "./color-picker";

  let { color, size = 24, class: className, style, ref = $bindable(), ...rest }: ColorTileProps = $props();
</script>

<span
  bind:this={ref}
  aria-hidden="true"
  {...rest}
  class={["zx-color-tile", className]}
  style={`--zx-swatch: ${color}; width: ${size}px; height: ${size}px; ${style ?? ""}`}
></span>

<script lang="ts">
  import { cardPartAttrs } from "@zerx-ui/core/card";
  import type { CardFeatureProps } from "./card";

  let { icon, title, description, ref = $bindable(), ...rest }: CardFeatureProps = $props();
</script>

<div bind:this={ref} {...rest} {...cardPartAttrs("feature")}>
  {#if icon}<span data-part="feature-icon" aria-hidden="true">{@render icon()}</span>{/if}
  <span data-part="feature-text">
    <span data-part="feature-title">{title}</span>
    <span data-part="feature-description">{description}</span>
  </span>
</div>

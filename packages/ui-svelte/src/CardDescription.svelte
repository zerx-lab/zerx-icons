<script lang="ts">
  import { cardPartAttrs } from "@zerx-ui/core/card";
  import type { CardSectionProps } from "./card";

  let { children, ref = $bindable(), ...rest }: CardSectionProps = $props();
</script>

<div bind:this={ref} {...rest} {...cardPartAttrs("description")}>{@render children?.()}</div>

<script lang="ts">
  import { cardPartAttrs } from "@zerx-ui/core/card";
  import type { CardImageProps } from "./card";

  let { alt = "", ref = $bindable(), ...rest }: CardImageProps = $props();
</script>

<img bind:this={ref} {...rest} {alt} {...cardPartAttrs("image")} />

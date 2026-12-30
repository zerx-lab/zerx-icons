<script lang="ts">
  import { cardPartAttrs } from "@zerx-ui/core/card";
  import type { CardSectionProps } from "./card";
  import { cardTitleContext } from "./context";

  let { children, ref = $bindable(), ...rest }: CardSectionProps = $props();

  const id = cardTitleContext.get();
</script>

<div bind:this={ref} {id} {...rest} {...cardPartAttrs("title")}>
  <span data-part="title-sizer" aria-hidden="true">{@render children?.()}</span>
  <span data-part="title-text">{@render children?.()}</span>
</div>

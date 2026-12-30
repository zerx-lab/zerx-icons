<script lang="ts">
  import { itemBehavior } from "@zerx-ui/core/primitives/layout";
  import { thinkingStepImageEnter } from "@zerx-ui/core/thinking-steps";
  import { behavior } from "./adapter.svelte";
  import type { ThinkingStepImageProps } from "./thinking-steps";

  let { src, alt = "", caption, delay = 0 }: ThinkingStepImageProps = $props();

  const entering = behavior(itemBehavior, () => thinkingStepImageEnter(delay));
</script>

<figure data-part="figure" {@attach entering}>
  <span data-part="frame">
    <img {src} {alt} />
  </span>
  {#if caption}<figcaption data-part="caption">{caption}</figcaption>{/if}
</figure>

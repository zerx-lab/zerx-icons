<script lang="ts">
  import { itemBehavior } from "@zerx-ui/core/primitives/layout";
  import { thinkingStepSourceEnter } from "@zerx-ui/core/thinking-steps";
  import { behavior } from "./adapter.svelte";
  import Badge from "./Badge.svelte";
  import type { ThinkingStepSourceProps } from "./thinking-steps";

  let { children: content, color = "gray", delay = 0 }: ThinkingStepSourceProps = $props();

  const entering = behavior(itemBehavior, () => thinkingStepSourceEnter(delay));
</script>

<span data-part="source" {@attach entering}>
  <Badge size="compact" {color}>{@render content?.()}</Badge>
</span>

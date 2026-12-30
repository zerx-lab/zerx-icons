<script lang="ts">
  import { thinkingStepsPanelAttrs, thinkingStepsPanelBehavior } from "@zerx-ui/core/thinking-steps";
  import type { Snippet } from "svelte";
  import { behavior } from "./adapter.svelte";

  let { open, id, children }: { open: boolean; id: string; children?: Snippet } = $props();

  const collapsing = behavior(thinkingStepsPanelBehavior, () => ({ open }));
</script>

<div {...thinkingStepsPanelAttrs({ id })} {@attach collapsing}>
  <div data-part="collapse-content">
    <div data-part="content">{@render children?.()}</div>
  </div>
</div>

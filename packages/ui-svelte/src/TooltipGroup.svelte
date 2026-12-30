<script lang="ts">
  import { createTooltipGroup } from "@zerx-ui/core/tooltip";
  import { tooltipContext } from "./context";
  import type { TooltipGroupProps } from "./tooltip";

  let { delayDuration, skipDelayDuration, children }: TooltipGroupProps = $props();

  const scope = createTooltipGroup();
  $effect.pre(() => {
    scope.options = { delayDuration, skipDelayDuration };
  });
  tooltipContext.set(scope);
</script>

{@render children?.()}

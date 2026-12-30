<script lang="ts">
  import { createTooltipProvider } from "@zerx-ui/core/tooltip";
  import { tooltipContext } from "./context";
  import type { TooltipProviderProps } from "./tooltip";

  let { delayDuration, skipDelayDuration, children }: TooltipProviderProps = $props();

  const scope = createTooltipProvider();
  $effect.pre(() => {
    scope.options = { delayDuration, skipDelayDuration };
  });
  tooltipContext.set(scope);
</script>

{@render children?.()}

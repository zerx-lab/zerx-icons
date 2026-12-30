<script lang="ts">
  import { thinkingStepsContext } from "./context";
  import type { ThinkingStepsContentProps } from "./thinking-steps";
  import ThinkingStepsPanel from "./ThinkingStepsPanel.svelte";

  let { children }: ThinkingStepsContentProps = $props();

  const steps = thinkingStepsContext.require("ThinkingStepsContent");
</script>

<ThinkingStepsPanel open={steps.open} id={steps.panelId} {children} />

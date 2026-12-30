<script lang="ts">
  import type { ThinkingStepSourcesProps } from "./thinking-steps";

  let { children }: ThinkingStepSourcesProps = $props();
</script>

<div data-part="sources">{@render children?.()}</div>

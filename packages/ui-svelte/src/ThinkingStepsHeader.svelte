<script lang="ts">
  import { thinkingStepsContext } from "./context";
  import type { ThinkingStepsHeaderProps } from "./thinking-steps";
  import ThinkingStepsDisclosure from "./ThinkingStepsDisclosure.svelte";

  let { children: title, meta, onclick, ...rest }: ThinkingStepsHeaderProps = $props();

  const steps = thinkingStepsContext.require("ThinkingStepsHeader");

  function click(event: Parameters<NonNullable<ThinkingStepsHeaderProps["onclick"]>>[0]): void {
    onclick?.(event);
    if (!event.defaultPrevented) steps.toggle();
  }
</script>

<ThinkingStepsDisclosure
  {...rest}
  open={steps.open}
  panelId={steps.panelId}
  shimmer={steps.running}
  {meta}
  onclick={click}
>
  {#if title}{@render title()}{:else}Thinking{/if}
</ThinkingStepsDisclosure>

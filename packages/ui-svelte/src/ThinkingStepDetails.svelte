<script lang="ts">
  import { untrack } from "svelte";
  import type { ThinkingStepDetailsProps } from "./thinking-steps";
  import ThinkingStepsDisclosure from "./ThinkingStepsDisclosure.svelte";
  import ThinkingStepsPanel from "./ThinkingStepsPanel.svelte";

  let { summary, details, defaultOpen = false, children }: ThinkingStepDetailsProps = $props();

  const uid = $props.id();
  const id = `zx-${uid}`;
  let open = $state(untrack(() => defaultOpen));
</script>

<div data-part="details">
  <ThinkingStepsDisclosure {open} panelId={id} onclick={() => (open = !open)}>{summary}</ThinkingStepsDisclosure>
  <ThinkingStepsPanel {open} {id}>
    {#each details ?? [] as line, index (index)}
      <div data-part="detail">{line}</div>
    {/each}
    {@render children?.()}
  </ThinkingStepsPanel>
</div>

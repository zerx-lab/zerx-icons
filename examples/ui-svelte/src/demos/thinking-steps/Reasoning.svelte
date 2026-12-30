<!-- trace 示例里会自动收起的推理。 -->
<script lang="ts">
  import { Button, ThinkingSteps, ThinkingStepsContent, ThinkingStepsHeader } from "@zerx-ui/svelte";
  import { onMount } from "svelte";

  const THINK_MS = 2400;

  let { onReplay }: { onReplay: () => void } = $props();

  let running = $state(true);

  onMount(() => {
    const timer = setTimeout(() => (running = false), THINK_MS);
    return () => clearTimeout(timer);
  });
</script>

<div style="display: flex; flex-direction: column; align-items: flex-start">
  <ThinkingSteps {running}>
    <ThinkingStepsHeader meta={running ? undefined : "12s"}>{running ? "Thinking" : "Thought"}</ThinkingStepsHeader>
    <ThinkingStepsContent>
      The user wants the shortest path to a working build. The lockfile is already committed, so installing with it frozen
      avoids surprises, and the typecheck is the fastest signal that nothing is broken.
    </ThinkingStepsContent>
  </ThinkingSteps>
  <Button variant="ghost" size="compact" onClick={onReplay} disabled={running}>Think again</Button>
</div>

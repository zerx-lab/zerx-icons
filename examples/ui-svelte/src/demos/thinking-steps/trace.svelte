<script lang="ts">
  import { ThinkingStep, ThinkingSteps, ThinkingStepsContent, ThinkingStepsHeader } from "@zerx-ui/svelte";
  import Reasoning from "./Reasoning.svelte";

  let run = $state(0);
</script>

<div style="display: flex; flex-direction: column; gap: 16px; width: 320px; max-width: 100%">
  {#key run}<Reasoning onReplay={() => run++} />{/key}
  <ThinkingSteps>
    <ThinkingStepsHeader meta="3 steps">Worked</ThinkingStepsHeader>
    <ThinkingStepsContent>
      <ThinkingStep label="Installed dependencies" meta="0.4s" />
      <ThinkingStep label="Opened the build guide" href="https://vite.dev/guide/build" />
      <ThinkingStep label="Typecheck failed" description="Two errors in src/theme.ts." status="error" isLast />
    </ThinkingStepsContent>
  </ThinkingSteps>
  <ThinkingSteps>
    <ThinkingStepsHeader meta="1 of 3 done">Plan</ThinkingStepsHeader>
    <ThinkingStepsContent>
      <ThinkingStep label="Reproduce the errors" />
      <ThinkingStep label="Fix the theme types" status="active" />
      <ThinkingStep label="Run the tests" status="upcoming" isLast />
    </ThinkingStepsContent>
  </ThinkingSteps>
</div>

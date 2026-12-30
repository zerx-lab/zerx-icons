<script lang="ts">
  import { ThinkingStep, ThinkingSteps, ThinkingStepsContent, ThinkingStepsHeader } from "@zerx-ui/svelte";
</script>

<ThinkingSteps>
  <ThinkingStepsHeader />
  <ThinkingStepsContent>
    <ThinkingStep label="Ran a command" showIcon={false} />
    <ThinkingStep label="Done" showIcon={false} isLast />
  </ThinkingStepsContent>
</ThinkingSteps>

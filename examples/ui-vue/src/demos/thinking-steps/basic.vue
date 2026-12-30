<script setup lang="ts">
import { ThinkingStep, ThinkingStepDetails, ThinkingSteps, ThinkingStepsContent, ThinkingStepsHeader } from "@zerx-ui/vue";
import { StepIcon } from "./step-icon.ts";

const files = [
  "Read docs/overview.md",
  "Read docs/motion.md",
  "Read docs/tokens.md",
  "Read src/spring.ts",
  "Read src/collapse.ts",
  "Read src/highlight.ts",
];
</script>

<template>
  <ThinkingSteps>
    <ThinkingStepsHeader />
    <ThinkingStepsContent>
      <ThinkingStep label="Searched the web">
        <template #icon><StepIcon d="M10.5 17a6.5 6.5 0 1 0 0-13 6.5 6.5 0 0 0 0 13zM15.2 15.2L20 20" /></template>
      </ThinkingStep>
      <ThinkingStep label="Read 3 pages">
        <template #icon><StepIcon d="M13.5 3H8a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7.5zM13.5 3v4.5H18" /></template>
        <ThinkingStepDetails summary="Opened 6 files" :details="files" />
      </ThinkingStep>
      <ThinkingStep label="Done" is-last>
        <template #icon><StepIcon d="M5 12.5l4.5 4.5L19 7.5" /></template>
      </ThinkingStep>
    </ThinkingStepsContent>
  </ThinkingSteps>
</template>

<script setup lang="ts">
import { ThinkingStep, ThinkingSteps, ThinkingStepsContent, ThinkingStepsHeader, type ThinkingStepStatus } from "@zerx-ui/vue";
import { StepIcon } from "./step-icon.ts";

const props = withDefaults(
  defineProps<{ running?: boolean; meta?: string; showIcon?: boolean; status?: ThinkingStepStatus }>(),
  { running: false, meta: "12s", showIcon: true, status: "complete" },
);
</script>

<template>
  <ThinkingSteps :running="props.running || undefined">
    <ThinkingStepsHeader :meta="props.meta || undefined" />
    <ThinkingStepsContent>
      <ThinkingStep label="Searched the web" :show-icon="props.showIcon">
        <template #icon><StepIcon d="M10.5 17a6.5 6.5 0 1 0 0-13 6.5 6.5 0 0 0 0 13zM15.2 15.2L20 20" /></template>
      </ThinkingStep>
      <ThinkingStep label="Read 3 pages" :show-icon="props.showIcon">
        <template #icon><StepIcon d="M13.5 3H8a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7.5zM13.5 3v4.5H18" /></template>
      </ThinkingStep>
      <ThinkingStep
        :label="props.status === 'error' ? 'Writing failed' : 'Wrote the answer'"
        :status="props.status"
        :show-icon="props.showIcon"
        is-last
      >
        <template #icon><StepIcon d="M5 12.5l4.5 4.5L19 7.5" /></template>
      </ThinkingStep>
    </ThinkingStepsContent>
  </ThinkingSteps>
</template>

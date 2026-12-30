<script setup lang="ts">
import {
  Button,
  ThinkingStep,
  ThinkingStepSource,
  ThinkingStepSources,
  ThinkingSteps,
  ThinkingStepsContent,
  ThinkingStepsHeader,
  type ThinkingStepStatus,
} from "@zerx-ui/vue";
import { usePlayback } from "./playback.ts";
import { StepIcon } from "./step-icon.ts";

const times = [400, 1800, 3200, 4200, 5200];

const steps = [
  ["Searching the web", "M10.5 17a6.5 6.5 0 1 0 0-13 6.5 6.5 0 0 0 0 13zM15.2 15.2L20 20"],
  ["Reading the results", "M13.5 3H8a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7.5zM13.5 3v4.5H18"],
  ["Comparing the approaches", "M8 5v14M4.5 15.5L8 19l3.5-3.5M16 19V5M12.5 8.5L16 5l3.5 3.5"],
  ["Writing the answer", "M5 15L15.5 4.5a2.12 2.12 0 0 1 3 3L8 18l-4 1zM13.5 6.5l3 3"],
] as const;

const { step, playing, run, done, toggle, reset } = usePlayback(times);
const status = (index: number): ThinkingStepStatus =>
  index >= step.value ? "pending" : index === step.value - 1 && !done.value ? "active" : "complete";
</script>

<template>
  <div style="display: flex; flex-direction: column; gap: 8px; width: 320px; max-width: 100%">
    <div style="display: flex; gap: 4px">
      <Button variant="ghost" size="compact" :disabled="done" @click="toggle">{{ playing ? "Pause" : "Play" }}</Button>
      <Button variant="ghost" size="compact" @click="reset">Reset</Button>
    </div>
    <ThinkingSteps :key="run">
      <ThinkingStepsHeader>Research</ThinkingStepsHeader>
      <ThinkingStepsContent>
        <ThinkingStep
          v-for="([label, path], index) in steps"
          :key="label"
          :label="label"
          :status="status(index)"
          :is-last="index === Math.min(step, steps.length) - 1"
        >
          <template #icon><StepIcon :d="path" /></template>
          <ThinkingStepSources v-if="index === 0 && step >= 2">
            <ThinkingStepSource>react.dev</ThinkingStepSource>
            <ThinkingStepSource :delay="0.05">developer.mozilla.org</ThinkingStepSource>
            <ThinkingStepSource :delay="0.1">w3.org</ThinkingStepSource>
          </ThinkingStepSources>
        </ThinkingStep>
      </ThinkingStepsContent>
    </ThinkingSteps>
  </div>
</template>

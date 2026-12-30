<script setup lang="ts">
import {
  Button,
  ThinkingStep,
  ThinkingStepImage,
  ThinkingSteps,
  ThinkingStepsContent,
  ThinkingStepsHeader,
  type ThinkingStepStatus,
} from "@zerx-ui/vue";
import { usePlayback } from "./playback.ts";
import { screenshot } from "./screenshot.ts";
import { StepIcon } from "./step-icon.ts";

const times = [400, 1800, 3400, 5000, 6000];

const steps = [
  ["Opened the dashboard", "M14 4h6v6M20 4l-9 9M18 14v4a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h4"],
  ["Captured the page", "M6 4h12a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2zM20 15l-4.5-4.5L6 20"],
  ["Inspected the chart", "M10.5 17a6.5 6.5 0 1 0 0-13 6.5 6.5 0 0 0 0 13zM15.2 15.2L20 20"],
  ["Reported the finding", "M5 12.5l4.5 4.5L19 7.5"],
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
      <ThinkingStepsHeader>Vision agent</ThinkingStepsHeader>
      <ThinkingStepsContent>
        <ThinkingStep
          v-for="([label, path], index) in steps"
          :key="label"
          :label="label"
          :status="status(index)"
          :is-last="index === Math.min(step, steps.length) - 1"
        >
          <template #icon><StepIcon :d="path" /></template>
          <ThinkingStepImage
            v-if="index === 1"
            :src="screenshot"
            alt="Dashboard with a bar chart"
            caption="The weekly chart drops its last label."
            :delay="0.2"
          />
        </ThinkingStep>
      </ThinkingStepsContent>
    </ThinkingSteps>
  </div>
</template>

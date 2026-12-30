<script setup lang="ts">
import {
  Button,
  ThinkingStep,
  ThinkingStepDetails,
  ThinkingStepImage,
  ThinkingStepSource,
  ThinkingStepSources,
  ThinkingSteps,
  ThinkingStepsContent,
  ThinkingStepsHeader,
  type ThinkingStepStatus,
} from "@zerx-ui/vue";
import { computed } from "vue";
import { usePlayback } from "./playback.ts";
import { screenshot } from "./screenshot.ts";
import { StepIcon } from "./step-icon.ts";

const search = "M10.5 17a6.5 6.5 0 1 0 0-13 6.5 6.5 0 0 0 0 13zM15.2 15.2L20 20";
const page = "M13.5 3H8a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2V7.5zM13.5 3v4.5H18";
const picture = "M6 4h12a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2zM20 15l-4.5-4.5L6 20";
const pencil = "M5 15L15.5 4.5a2.12 2.12 0 0 1 3 3L8 18l-4 1zM13.5 6.5l3 3";
const check = "M5 12.5l4.5 4.5L19 7.5";

const times = [400, 1600, 2800, 3800, 5000, 6200, 7200];

const { step, playing, run, done, toggle, reset } = usePlayback(times);
const status = (index: number): ThinkingStepStatus =>
  index >= step.value ? "pending" : index === step.value - 1 && !done.value ? "active" : "complete";
const last = computed(() => Math.min(step.value, 6) - 1);
</script>

<template>
  <div style="display: flex; flex-direction: column; gap: 8px; width: 320px; max-width: 100%">
    <div style="display: flex; gap: 4px">
      <Button variant="ghost" size="compact" :disabled="done" @click="toggle">{{ playing ? "Pause" : "Play" }}</Button>
      <Button variant="ghost" size="compact" @click="reset">Reset</Button>
    </div>
    <ThinkingSteps :key="run">
      <ThinkingStepsHeader :meta="done ? '6 steps' : undefined">Research agent</ThinkingStepsHeader>
      <ThinkingStepsContent>
        <ThinkingStep label="Searched for prior work" :status="status(0)" :is-last="last === 0">
          <template #icon><StepIcon :d="search" /></template>
          <ThinkingStepSources>
            <ThinkingStepSource>arxiv.org</ThinkingStepSource>
            <ThinkingStepSource color="blue" :delay="0.05">nngroup.com</ThinkingStepSource>
            <ThinkingStepSource color="violet" :delay="0.1">web.dev</ThinkingStepSource>
          </ThinkingStepSources>
        </ThinkingStep>
        <ThinkingStep label="Read the two closest papers" :status="status(1)" :is-last="last === 1">
          <template #icon><StepIcon :d="page" /></template>
          <ThinkingStepDetails summary="Opened 2 files" :details="['Read motion-perception.pdf', 'Read response-times.pdf']" />
        </ThinkingStep>
        <ThinkingStep label="Compared the findings" description="Both agree that feedback under 100ms feels immediate." :status="status(2)" :is-last="last === 2">
          <template #icon><StepIcon :d="check" /></template>
        </ThinkingStep>
        <ThinkingStep label="Checked the product" :status="status(3)" :is-last="last === 3">
          <template #icon><StepIcon :d="picture" /></template>
          <ThinkingStepImage :src="screenshot" alt="Dashboard with a bar chart" caption="Current dashboard" :delay="0.2" />
        </ThinkingStep>
        <ThinkingStep label="Drafted the summary" :status="status(4)" :is-last="last === 4">
          <template #icon><StepIcon :d="pencil" /></template>
        </ThinkingStep>
        <ThinkingStep label="Done" :status="status(5)" is-last>
          <template #icon><StepIcon :d="check" /></template>
        </ThinkingStep>
      </ThinkingStepsContent>
    </ThinkingSteps>
  </div>
</template>

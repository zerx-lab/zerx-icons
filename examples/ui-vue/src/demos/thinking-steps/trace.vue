<script setup lang="ts">
import { Button, ThinkingStep, ThinkingSteps, ThinkingStepsContent, ThinkingStepsHeader } from "@zerx-ui/vue";
import { onMounted, onUnmounted, shallowRef } from "vue";

const THINK_MS = 2400;
const THOUGHT =
  "The user wants the shortest path to a working build. The lockfile is already committed, so installing with it frozen avoids surprises, and the typecheck is the fastest signal that nothing is broken.";

const run = shallowRef(0);
const running = shallowRef(true);
let timer: ReturnType<typeof setTimeout> | undefined;

function think(): void {
  running.value = true;
  clearTimeout(timer);
  timer = setTimeout(() => (running.value = false), THINK_MS);
}

/** 第一段整个重建,重新想一遍。 */
function replay(): void {
  run.value++;
  think();
}

onMounted(think);
onUnmounted(() => clearTimeout(timer));
</script>

<template>
  <div style="display: flex; flex-direction: column; gap: 16px; width: 320px; max-width: 100%">
    <div :key="run" style="display: flex; flex-direction: column; align-items: flex-start">
      <ThinkingSteps :running="running">
        <ThinkingStepsHeader :meta="running ? undefined : '12s'">{{ running ? "Thinking" : "Thought" }}</ThinkingStepsHeader>
        <ThinkingStepsContent>{{ THOUGHT }}</ThinkingStepsContent>
      </ThinkingSteps>
      <Button variant="ghost" size="compact" :disabled="running" @click="replay">Think again</Button>
    </div>
    <ThinkingSteps>
      <ThinkingStepsHeader meta="3 steps">Worked</ThinkingStepsHeader>
      <ThinkingStepsContent>
        <ThinkingStep label="Installed dependencies" meta="0.4s" />
        <ThinkingStep label="Opened the build guide" href="https://vite.dev/guide/build" />
        <ThinkingStep label="Typecheck failed" description="Two errors in src/theme.ts." status="error" is-last />
      </ThinkingStepsContent>
    </ThinkingSteps>
    <ThinkingSteps>
      <ThinkingStepsHeader meta="1 of 3 done">Plan</ThinkingStepsHeader>
      <ThinkingStepsContent>
        <ThinkingStep label="Reproduce the errors" />
        <ThinkingStep label="Fix the theme types" status="active" />
        <ThinkingStep label="Run the tests" status="upcoming" is-last />
      </ThinkingStepsContent>
    </ThinkingSteps>
  </div>
</template>

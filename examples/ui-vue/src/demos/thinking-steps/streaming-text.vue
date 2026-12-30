<script setup lang="ts">
import { Button, ThinkingStep, ThinkingSteps, ThinkingStepsContent, ThinkingStepsHeader, type ThinkingStepStatus } from "@zerx-ui/vue";
import { computed, defineComponent, onWatcherCleanup, shallowRef, watch, type PropType } from "vue";
import { usePlayback } from "./playback.ts";

const times = [400, 6000, 12000, 18000, 24000, 30000, 32000];
/** 每个字符的间隔(ms)。 */
const TYPE_MS = 20;

const steps = [
  [
    "Understanding the request",
    "The question is how the three spring tiers differ and when each one applies. A short comparison with one concrete example per tier will answer it better than a long definition.",
  ],
  [
    "Collecting the constraints",
    "Every tier has its own entrance duration and a matching exit. Only the slowest one is allowed to bounce, and even that bounce is small enough to read as weight rather than play.",
  ],
  [
    "Looking for examples",
    "Hover fills and tooltips use the fast tier, selection indicators and switches use the moderate tier, and dialogs use the slow tier because the moving surface is large.",
  ],
  [
    "Checking the exceptions",
    "A few motions fall outside the three tiers, such as looping indicators and the recoil of a queued card. Each of them is listed by name and may not be reused elsewhere.",
  ],
  [
    "Drafting the answer",
    "Lead with the rule that size picks the tier, then give the three examples, then mention that exits never bounce and follow the tier of the entrance.",
  ],
  [
    "Reviewing the draft",
    "The draft is accurate and short. One sentence repeats the rule about size, so it can go. Reduced motion deserves a closing note because it changes all three tiers.",
  ],
] as const;

const Typed = defineComponent(
  (props: { text: string; status: ThinkingStepStatus; playing: boolean }) => {
    const length = shallowRef(0);
    const typing = computed(() => props.status === "active" && props.playing && length.value < props.text.length);
    watch(
      typing,
      (on) => {
        if (!on) return;
        const timer = setInterval(() => length.value++, TYPE_MS);
        onWatcherCleanup(() => clearInterval(timer));
      },
      { immediate: true },
    );
    return () => (props.status === "complete" ? props.text : props.text.slice(0, length.value));
  },
  {
    props: {
      text: { type: String, required: true },
      status: { type: String as PropType<ThinkingStepStatus>, required: true },
      playing: { type: Boolean, required: true },
    },
  },
);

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
      <ThinkingStepsHeader>Reasoning</ThinkingStepsHeader>
      <ThinkingStepsContent>
        <ThinkingStep
          v-for="([label, description], index) in steps"
          :key="label"
          :label="label"
          :status="status(index)"
          :show-icon="false"
          :is-last="index === Math.min(step, steps.length) - 1"
        >
          <div><Typed :text="description" :status="status(index)" :playing="playing" /></div>
        </ThinkingStep>
      </ThinkingStepsContent>
    </ThinkingSteps>
  </div>
</template>

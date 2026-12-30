<script setup lang="ts">
import { useThinkingSteps } from "./thinking-steps.props.ts";
import ThinkingStepsPanel from "./ThinkingStepsPanel.vue";

defineSlots<{ default?(): unknown }>();
const context = useThinkingSteps();
</script>

<template>
  <ThinkingStepsPanel :open="context.open" :id="context.panelId"><slot /></ThinkingStepsPanel>
</template>

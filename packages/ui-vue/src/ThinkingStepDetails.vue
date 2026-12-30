<script setup lang="ts">
import { shallowRef, useId } from "vue";
import { thinkingStepDetailsProps } from "./thinking-steps.props.ts";
import ThinkingStepsDisclosure from "./ThinkingStepsDisclosure.vue";
import ThinkingStepsPanel from "./ThinkingStepsPanel.vue";

const props = defineProps(thinkingStepDetailsProps);
defineSlots<{ default?(): unknown }>();

const open = shallowRef(props.defaultOpen);
const id = useId();
</script>

<template>
  <div data-part="details">
    <ThinkingStepsDisclosure :open="open" :panel-id="id" @click="open = !open">{{ props.summary }}</ThinkingStepsDisclosure>
    <ThinkingStepsPanel :open="open" :id="id">
      <div v-for="(line, index) in props.details" :key="index" data-part="detail">{{ line }}</div>
      <slot />
    </ThinkingStepsPanel>
  </div>
</template>

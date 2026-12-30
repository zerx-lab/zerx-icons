<script setup lang="ts">
import { thinkingStepsHeaderProps, useThinkingSteps } from "./thinking-steps.props.ts";
import ThinkingStepsDisclosure from "./ThinkingStepsDisclosure.vue";

const props = defineProps(thinkingStepsHeaderProps);
const emit = defineEmits<{ click: [event: MouseEvent] }>();
const slots = defineSlots<{ default?(): unknown; meta?(): unknown }>();
const context = useThinkingSteps();

/** 使用者 `preventDefault` 就不开合。 */
function onClick(event: MouseEvent): void {
  emit("click", event);
  if (!event.defaultPrevented) context.toggle();
}
</script>

<template>
  <ThinkingStepsDisclosure
    :open="context.open"
    :panel-id="context.panelId"
    :shimmer="context.running"
    :meta="props.meta"
    @click="onClick"
  >
    <slot>Thinking</slot>
    <template v-if="slots.meta" #meta><slot name="meta" /></template>
  </ThinkingStepsDisclosure>
</template>

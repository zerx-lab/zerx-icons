<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/thinking-steps.css";
import { thinkingStepsAttrs, thinkingStepsOpen } from "@zerx-ui/core/thinking-steps";
import { computed, provide, shallowRef, useId } from "vue";
import { thinkingStepsKey, thinkingStepsProps } from "./thinking-steps.props.ts";

const props = defineProps(thinkingStepsProps);
const emit = defineEmits<{ "update:open": [open: boolean]; openChange: [open: boolean] }>();
defineSlots<{ default?(): unknown }>();

/** 读者最后一次手动开合。 */
const manual = shallowRef<boolean>();
const shown = computed(() =>
  thinkingStepsOpen({ open: props.open, manual: manual.value, running: props.running, defaultOpen: props.defaultOpen }),
);

provide(thinkingStepsKey, {
  get open() {
    return shown.value;
  },
  get running() {
    return props.running === true;
  },
  panelId: useId(),
  toggle() {
    const next = !shown.value;
    manual.value = next;
    emit("update:open", next);
    emit("openChange", next);
  },
});
</script>

<template>
  <div v-bind="thinkingStepsAttrs({ size: props.size })"><slot /></div>
</template>

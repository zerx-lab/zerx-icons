<script setup lang="ts">
// 可收起的面板,不对外导出。
import { thinkingStepsPanelAttrs, thinkingStepsPanelBehavior } from "@zerx-ui/core/thinking-steps";
import { useBehavior } from "./adapter.ts";

const props = defineProps({
  open: { type: Boolean, required: true },
  id: { type: String, required: true },
});
defineSlots<{ default?(): unknown }>();

const panel = useBehavior(thinkingStepsPanelBehavior, () => ({ open: props.open }));
</script>

<template>
  <div v-bind="thinkingStepsPanelAttrs({ id: props.id })" :ref="panel.ref">
    <div data-part="collapse-content">
      <div data-part="content"><slot /></div>
    </div>
  </div>
</template>

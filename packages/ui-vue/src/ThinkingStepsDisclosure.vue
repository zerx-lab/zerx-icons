<script setup lang="ts">
// 标题行与 ThinkingStepDetails 共用的折叠按钮,不对外导出。
import { chevronRight } from "@zerx-ui/core/glyphs";
import { thinkingStepsHeaderAttrs } from "@zerx-ui/core/thinking-steps";
import Icon from "./Icon.vue";

const props = defineProps({
  open: { type: Boolean, required: true },
  panelId: { type: String, required: true },
  shimmer: Boolean,
  meta: [String, Number],
});
const slots = defineSlots<{ default?(): unknown; meta?(): unknown }>();
</script>

<template>
  <button v-bind="thinkingStepsHeaderAttrs({ open: props.open, panelId: props.panelId })">
    <span data-part="label">
      <span data-part="sizer" aria-hidden="true"><slot /></span>
      <span data-part="title" :data-zx-shimmer="props.shimmer ? '' : undefined"><slot /></span>
    </span>
    <span v-if="slots.meta || props.meta !== undefined" data-part="meta"><slot name="meta">{{ props.meta }}</slot></span>
    <Icon :glyph="chevronRight" data-part="chevron" />
  </button>
</template>

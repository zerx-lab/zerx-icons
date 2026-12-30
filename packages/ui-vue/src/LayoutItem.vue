<script setup lang="ts">
// 带进退场的列表项(layout 的 itemBehavior)。属性落在渲染出的元素上;不对外导出。
import { itemBehavior, type ItemOptions } from "@zerx-ui/core/primitives/layout";
import type { PropType } from "vue";
import { Tag, useBehavior } from "./adapter.ts";

const props = defineProps({
  tag: { type: String, default: "div" },
  /** 进场起点与节奏。 */
  enter: { type: Object as PropType<ItemOptions>, required: true },
  exiting: Boolean,
});
const emit = defineEmits<{ exited: [] }>();
defineSlots<{ default?(): unknown }>();

const item = useBehavior(itemBehavior, () => ({
  ...props.enter,
  exiting: props.exiting,
  onExitComplete: () => emit("exited"),
}));
</script>

<template>
  <Tag :tag="props.tag" :ref="item.ref"><slot /></Tag>
</template>

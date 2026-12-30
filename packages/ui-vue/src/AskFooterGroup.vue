<script setup lang="ts">
// 页脚一侧的按钮组:撤下的按钮留到退场播完。不对外导出。
import { askActionItem } from "@zerx-ui/core/ask-user-questions";
import * as layout from "@zerx-ui/core/primitives/layout";
import type { PropType } from "vue";
import { useBehavior } from "./adapter.ts";
import LayoutItem from "./LayoutItem.vue";
import { useExiting } from "./list.ts";

const props = defineProps({
  part: { type: String, required: true },
  names: { type: Array as PropType<readonly string[]>, required: true },
});
// 每个按钮一个以它命名的插槽;`end` 排在按钮之后。
defineSlots<{ [name: string]: (() => unknown) | undefined }>();

const NONE = {};
const actions = useExiting(
  () => props.names,
  (name) => name,
);
const list = useBehavior(layout.behavior, () => NONE);
</script>

<template>
  <div :data-part="props.part" data-zx-layout="" :ref="list.ref">
    <LayoutItem
      v-for="entry in actions.entries.value"
      :key="entry.key"
      tag="span"
      data-part="action"
      :data-exiting="entry.exiting ? '' : undefined"
      :enter="askActionItem"
      :exiting="entry.exiting"
      @exited="actions.remove(entry.key)"
    >
      <slot :name="entry.key" />
    </LayoutItem>
    <slot name="end" />
  </div>
</template>

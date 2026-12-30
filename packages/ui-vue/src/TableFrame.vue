<script setup lang="ts">
/** `Table` 与 `DataTable` 共用的外框;比 `Table` 多出来的属性是内部接口,不是公共 API。 */
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/table.css";
import type { Attrs } from "@zerx-ui/core/attrs";
import { tableAttrs, tableBehavior, type TableBehaviorOptions } from "@zerx-ui/core/table";
import { computed, provide, type PropType } from "vue";
import { useBehavior } from "./adapter.ts";
import { tableProps, tableSelectionKey } from "./table.props.ts";

const props = defineProps({
  ...tableProps,
  fastSelection: Boolean,
  openHead: Number,
  hideHeadHighlight: Boolean,
  onHighlightFrame: Function as PropType<NonNullable<TableBehaviorOptions["onHighlightFrame"]>>,
  /** `<table>` 上的属性。 */
  gridAttrs: Object as PropType<Attrs>,
});
defineSlots<{
  default?(): unknown;
  /** 随行高亮一起滑动的标记。 */
  marker?(): unknown;
}>();

provide(
  tableSelectionKey,
  computed(() => new Set(props.selectedIndices)),
);
const root = useBehavior(tableBehavior, () => ({
  snapKey: props.snapKey,
  fastSelection: props.fastSelection,
  openHead: props.openHead,
  hideHeadHighlight: props.hideHeadHighlight,
  onHighlightFrame: props.onHighlightFrame,
}));
</script>

<template>
  <div v-bind="tableAttrs({ size: props.size })" :ref="root.ref">
    <div data-part="merge-layer" aria-hidden="true"></div>
    <div data-part="highlight" aria-hidden="true">
      <slot name="marker" />
    </div>
    <div data-part="head-highlight" aria-hidden="true"></div>
    <table v-bind="props.gridAttrs" data-part="table">
      <slot />
    </table>
  </div>
</template>

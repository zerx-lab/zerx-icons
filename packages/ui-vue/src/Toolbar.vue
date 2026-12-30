<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/button.css";
import "@zerx-ui/core/styles/toolbar.css";
import { toolbarAttrs, toolbarBehavior } from "@zerx-ui/core/toolbar";
import { createTooltipGroup } from "@zerx-ui/core/tooltip";
import { provide } from "vue";
import { useBehavior } from "./adapter.ts";
import { toolbarKey, toolbarProps } from "./toolbar.props.ts";
import { tooltipKey } from "./tooltip.props.ts";

const props = defineProps(toolbarProps);
defineSlots<{ default?(): unknown }>();

const toolbar = useBehavior(toolbarBehavior, () => ({ orientation: props.orientation, loop: props.loop }));

// 整条工具栏是一个 tooltip 组。
provide(tooltipKey, createTooltipGroup({}));
provide(toolbarKey, {
  orientation: () => props.orientation,
  tooltipSide: () => props.tooltipSide ?? (props.orientation === "vertical" ? "right" : "top"),
});
</script>

<template>
  <div v-bind="toolbarAttrs(props)" :ref="toolbar.ref">
    <div data-part="highlight" aria-hidden="true"></div>
    <slot />
  </div>
</template>

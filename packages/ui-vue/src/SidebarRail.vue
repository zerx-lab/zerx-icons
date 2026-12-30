<script setup lang="ts">
import { sidebarRailAttrs } from "@zerx-ui/core/sidebar";
import { mergeProps } from "vue";
import KbdGroup from "./KbdGroup.vue";
import { sidebarRailProps, useSidebarInternal } from "./sidebar.props.ts";
import Tooltip from "./Tooltip.vue";

defineOptions({ inheritAttrs: false });
const props = defineProps(sidebarRailProps);

const sidebar = useSidebarInternal();
</script>

<template>
  <Tooltip
    :side="sidebar.side === 'left' ? 'right' : 'left'"
    :side-offset="8"
    follow-cursor="y"
    :open="sidebar.dragging ? false : props.tooltipOpen"
  >
    <button v-bind="mergeProps({ ...sidebarRailAttrs({ lit: props.tooltipOpen === true }) }, $attrs)"></button>
    <template #content>
      <span class="zx-sidebar-rail-tip">
        <span><b>Drag</b> to resize</span>
        <span><b>Click</b> to collapse<KbdGroup v-if="sidebar.shortcut !== null" :keys="[sidebar.shortcut]" tone="inverted" /></span>
      </span>
    </template>
  </Tooltip>
</template>

<script setup lang="ts">
import { sidebarPart } from "@zerx-ui/core/sidebar";
import { createTooltipGroup } from "@zerx-ui/core/tooltip";
import { provide } from "vue";
import { sidebarMenuActionsProps } from "./sidebar.props.ts";
import { tooltipKey } from "./tooltip.props.ts";

const props = defineProps(sidebarMenuActionsProps);
defineSlots<{ default?(): unknown }>();

provide(tooltipKey, createTooltipGroup({}));
</script>

<template>
  <div v-bind="sidebarPart('menu-actions')" :data-show-on-hover="props.showOnHover ? '' : undefined">
    <slot />
  </div>
</template>

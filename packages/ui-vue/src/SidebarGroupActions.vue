<script setup lang="ts">
import { sidebarPart } from "@zerx-ui/core/sidebar";
import { createTooltipGroup } from "@zerx-ui/core/tooltip";
import { provide } from "vue";
import { tooltipKey } from "./tooltip.props.ts";

defineSlots<{ default?(): unknown }>();

provide(tooltipKey, createTooltipGroup({}));
</script>

<template>
  <div v-bind="sidebarPart('group-actions')">
    <slot />
  </div>
</template>

<script setup lang="ts">
import { createTooltipProvider } from "@zerx-ui/core/tooltip";
import { provide } from "vue";
import { tooltipGroupProps, tooltipKey } from "./tooltip.props.ts";

const props = defineProps(tooltipGroupProps);
defineSlots<{ default?(): unknown }>();

// 直接传 `props`:行为在事件里读取,拿到的总是当前值。
provide(tooltipKey, createTooltipProvider(props));
</script>

<template>
  <slot />
</template>

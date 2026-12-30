<script setup lang="ts">
import { thinkingStepSourceEnter } from "@zerx-ui/core/thinking-steps";
import Badge from "./Badge.vue";
import LayoutItem from "./LayoutItem.vue";
import { thinkingStepSourceProps } from "./thinking-steps.props.ts";

const props = defineProps(thinkingStepSourceProps);
defineSlots<{ default?(): unknown }>();
</script>

<template>
  <LayoutItem tag="span" data-part="source" :enter="thinkingStepSourceEnter(props.delay)">
    <Badge size="compact" :color="props.color"><slot /></Badge>
  </LayoutItem>
</template>

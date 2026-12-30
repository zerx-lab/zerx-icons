<script setup lang="ts">
import { thinkingStepImageEnter } from "@zerx-ui/core/thinking-steps";
import LayoutItem from "./LayoutItem.vue";
import { thinkingStepImageProps } from "./thinking-steps.props.ts";

const props = defineProps(thinkingStepImageProps);
</script>

<template>
  <LayoutItem tag="figure" data-part="figure" :enter="thinkingStepImageEnter(props.delay)">
    <span data-part="frame"><img :src="props.src" :alt="props.alt" /></span>
    <figcaption v-if="props.caption" data-part="caption">{{ props.caption }}</figcaption>
  </LayoutItem>
</template>

<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/card.css";
import { cardGroupAttrs, cardGroupBehavior, cardGroupStyle } from "@zerx-ui/core/card";
import { provide } from "vue";
import { useBehavior } from "./adapter.ts";
import { cardGroupKey, cardGroupProps } from "./card.props.ts";

const props = defineProps(cardGroupProps);
defineSlots<{ default?(): unknown }>();

provide(cardGroupKey, props);
const behavior = useBehavior(cardGroupBehavior, () => ({
  fluidHover: props.fluidHover,
  columns: props.columns,
  separated: props.separated,
}));
</script>

<template>
  <div v-bind="cardGroupAttrs(props)" :style="cardGroupStyle(props)" :ref="behavior.ref">
    <div v-if="props.fluidHover" data-part="highlight" aria-hidden="true"></div>
    <slot />
  </div>
</template>

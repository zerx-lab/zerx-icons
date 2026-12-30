<script setup lang="ts">
import { cardPartAttrs } from "@zerx-ui/core/card";
import { cardFeatureProps } from "./card.props.ts";

const props = defineProps(cardFeatureProps);
defineSlots<{ icon?(): unknown }>();
</script>

<template>
  <div v-bind="cardPartAttrs('feature')">
    <span v-if="$slots.icon" data-part="feature-icon" aria-hidden="true"><slot name="icon" /></span>
    <span data-part="feature-text">
      <span data-part="feature-title">{{ props.title }}</span>
      <span data-part="feature-description">{{ props.description }}</span>
    </span>
  </div>
</template>

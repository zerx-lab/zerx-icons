<script setup lang="ts">
import { cardPartAttrs } from "@zerx-ui/core/card";
import { cardImageProps } from "./card.props.ts";

const props = defineProps(cardImageProps);
</script>

<template>
  <img v-bind="cardPartAttrs('image')" :src="props.src" :alt="props.alt" />
</template>

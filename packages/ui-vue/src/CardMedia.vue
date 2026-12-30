<script setup lang="ts">
import { cardLogos, cardMediaAttrs } from "@zerx-ui/core/card";
import { computed } from "vue";
import { cardMediaProps } from "./card.props.ts";

const props = defineProps(cardMediaProps);
defineSlots<{ icon?(): unknown }>();

const logos = computed(() => cardLogos(props.logo));
</script>

<template>
  <span v-bind="cardMediaAttrs({ logo: logos.length > 0, accent: props.accent })">
    <template v-if="logos.length">
      <img data-part="logo" :src="logos[0]" :alt="props.logoAlt" :width="props.size" :height="props.size" />
      <template v-if="logos.length > 1">
        <span data-part="link" aria-hidden="true"></span>
        <img data-part="logo" :src="logos[1]" alt="" :width="props.size" :height="props.size" />
      </template>
    </template>
    <slot v-else name="icon" />
  </span>
</template>

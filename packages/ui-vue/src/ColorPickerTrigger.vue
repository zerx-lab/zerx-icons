<script setup lang="ts">
import { type PropType } from "vue";
import ColorTile from "./ColorTile.vue";

const props = defineProps({
  color: { type: String, required: true },
  /** 不传就不显示色值。 */
  text: String,
  label: String,
  labelPosition: { type: String as PropType<"left" | "right">, required: true },
});
</script>

<template>
  <button type="button">
    <span v-if="props.label && props.labelPosition === 'left'" data-part="label">{{ props.label }}</span>
    <ColorTile :color="props.color" />
    <span v-if="props.text !== undefined" data-part="hex">{{ props.text }}</span>
    <span v-if="props.label && props.labelPosition === 'right'" data-part="label">{{ props.label }}</span>
  </button>
</template>

<script setup lang="ts">
import { colorHexBehavior, colorInputAttrs } from "@zerx-ui/core/color-picker";
import { useBehavior } from "./adapter.ts";

const props = defineProps({ text: { type: String, required: true } });
const emit = defineEmits<{ commit: [hex: string] }>();
const input = useBehavior(colorHexBehavior, () => ({
  text: props.text,
  onCommit: (hex: string) => emit("commit", hex),
}));
</script>

<template>
  <input type="text" autocomplete="off" spellcheck="false" v-bind="colorInputAttrs('Hex')" :ref="input.ref" />
</template>

<script setup lang="ts">
import { colorChannelBehavior, colorInputAttrs, type ChannelSpec } from "@zerx-ui/core/color-picker";
import type { PropType } from "vue";
import { useBehavior } from "./adapter.ts";

const props = defineProps({
  spec: { type: Object as PropType<ChannelSpec>, required: true },
  value: { type: Number, required: true },
});
const emit = defineEmits<{ commit: [value: number] }>();
const input = useBehavior(colorChannelBehavior, () => ({
  spec: props.spec,
  value: props.value,
  onCommit: (value: number) => emit("commit", value),
}));
</script>

<template>
  <input type="text" inputmode="decimal" autocomplete="off" v-bind="colorInputAttrs(props.spec.label)" :ref="input.ref" />
</template>

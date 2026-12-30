<script setup lang="ts">
import { confirmationResultAttrs, confirmationResultBehavior } from "@zerx-ui/core/banner";
import { check, close } from "@zerx-ui/core/glyphs";
import { useBehavior } from "./adapter.ts";
import Icon from "./Icon.vue";

const props = defineProps({
  appear: Boolean,
  approved: Boolean,
  label: { type: String, required: true },
});

const result = useBehavior(confirmationResultBehavior, () => ({ appear: props.appear }));
</script>

<template>
  <div v-bind="confirmationResultAttrs()" :ref="result.ref">
    <Icon :glyph="props.approved ? check : close" />
    <span>{{ props.label }}</span>
  </div>
</template>

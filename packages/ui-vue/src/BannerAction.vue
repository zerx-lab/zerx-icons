<script setup lang="ts">
import { bannerActionProps } from "./banner.props.ts";
import Button from "./Button.vue";

// 其余 `Button` 属性(`href`、`loading`、`disabled` 等)透传给它。
const props = defineProps(bannerActionProps);
const emit = defineEmits<{ click: [event: MouseEvent] }>();
defineSlots<{ default?(): unknown; leadingIcon?(): unknown; trailingIcon?(): unknown }>();
</script>

<template>
  <Button :variant="props.variant" size="compact" @click="emit('click', $event)">
    <template v-if="$slots.leadingIcon" #leadingIcon><slot name="leadingIcon" /></template>
    <template v-if="$slots.trailingIcon" #trailingIcon><slot name="trailingIcon" /></template>
    <slot />
  </Button>
</template>

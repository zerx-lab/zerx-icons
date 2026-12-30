<script setup lang="ts">
import { toolbarToggleAttrs } from "@zerx-ui/core/toolbar";
import { computed, inject, mergeProps } from "vue";
import { useControllable } from "./adapter.ts";
import ToolbarButton from "./toolbar-button.ts";
import { toolbarGroupKey, toolbarToggleProps } from "./toolbar.props.ts";

defineOptions({ inheritAttrs: false });
const props = defineProps(toolbarToggleProps);
const emit = defineEmits<{ "update:pressed": [pressed: boolean]; pressedChange: [pressed: boolean] }>();
defineSlots<{ default?(): unknown; leadingIcon?(): unknown; trailingIcon?(): unknown }>();

const group = inject(toolbarGroupKey, null);
const own = useControllable<boolean>(
  () => props.pressed,
  props.defaultPressed,
  (next) => {
    emit("update:pressed", next);
    emit("pressedChange", next);
  },
);
const grouped = computed(() => (group?.type() !== undefined && props.value !== undefined ? group : null));
const on = computed(() => (grouped.value ? grouped.value.values().includes(props.value as string) : own.value));
function onClick(event: MouseEvent): void {
  if (event.defaultPrevented) return;
  if (grouped.value) grouped.value.toggle(props.value as string);
  else own.value = !on.value;
}
</script>

<template>
  <ToolbarButton
    v-bind="mergeProps($attrs, { ...toolbarToggleAttrs({ type: grouped?.type(), pressed: on }) }, { onClick })"
    :label="props.label"
    :shortcut="props.shortcut"
    :loading="props.loading"
    :disabled="props.disabled"
    :active="on"
  >
    <template v-if="$slots.default" #default><slot /></template>
    <template v-if="$slots.leadingIcon" #leadingIcon><slot name="leadingIcon" /></template>
    <template v-if="$slots.trailingIcon" #trailingIcon><slot name="trailingIcon" /></template>
  </ToolbarButton>
</template>

<script setup lang="ts">
import { dialogCloseAttrs } from "@zerx-ui/core/dialog";
import { Slot as AsChild } from "./adapter.ts";
import { dialogActionProps, useDialog } from "./dialog.props.ts";

const props = defineProps(dialogActionProps);
const emit = defineEmits<{ click: [event: MouseEvent] }>();
defineSlots<{ default?(): unknown }>();

const dialog = useDialog();

function onClick(event: MouseEvent): void {
  emit("click", event);
  if (!event.defaultPrevented) dialog.setOpen(false);
}
</script>

<template>
  <AsChild v-if="props.asChild" @click="onClick"><slot /></AsChild>
  <button v-else v-bind="dialogCloseAttrs()" @click="onClick"><slot /></button>
</template>

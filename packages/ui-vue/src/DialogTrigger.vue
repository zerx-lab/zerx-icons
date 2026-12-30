<script setup lang="ts">
import { dialogTriggerAttrs } from "@zerx-ui/core/dialog";
import { computed } from "vue";
import { Slot as AsChild } from "./adapter.ts";
import { dialogActionProps, useDialog } from "./dialog.props.ts";

const props = defineProps(dialogActionProps);
const emit = defineEmits<{ click: [event: MouseEvent] }>();
defineSlots<{ default?(): unknown }>();

const dialog = useDialog();
const attrs = computed(() => dialogTriggerAttrs({ asChild: props.asChild, open: dialog.open(), ids: dialog.ids }));

function onClick(event: MouseEvent): void {
  emit("click", event);
  if (!event.defaultPrevented) dialog.setOpen(true);
}
</script>

<template>
  <AsChild v-if="props.asChild" v-bind="attrs" @click="onClick"><slot /></AsChild>
  <button v-else v-bind="attrs" @click="onClick"><slot /></button>
</template>

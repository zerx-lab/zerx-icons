<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/dialog.css";
import { dialogIds } from "@zerx-ui/core/dialog";
import { provide, useId } from "vue";
import { useControllable } from "./adapter.ts";
import { dialogKey, dialogProps } from "./dialog.props.ts";

const props = defineProps(dialogProps);
const emit = defineEmits<{ "update:open": [open: boolean]; openChange: [open: boolean] }>();
defineSlots<{ default?(): unknown }>();

const open = useControllable<boolean>(
  () => props.open,
  props.defaultOpen,
  (next) => {
    emit("update:open", next);
    emit("openChange", next);
  },
);

provide(dialogKey, {
  open: () => open.value,
  modal: () => props.modal,
  ids: dialogIds(useId()),
  setOpen: (next) => (open.value = next),
});
</script>

<template>
  <slot />
</template>

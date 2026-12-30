<script setup lang="ts">
import { COMMAND_MENU_DIALOG, commandMenuShortcutBehavior } from "@zerx-ui/core/command-menu";
import { DIALOG_SR_ONLY } from "@zerx-ui/core/dialog";
import { provide, shallowRef, watch } from "vue";
import { useBehavior, useControllable } from "./adapter.ts";
import { commandDialogKey, commandMenuDialogProps } from "./command-menu.props.ts";
import CommandMenuPortal from "./CommandMenuPortal.vue";
import Dialog from "./Dialog.vue";
import DialogContent from "./DialogContent.vue";
import DialogDescription from "./DialogDescription.vue";
import DialogTitle from "./DialogTitle.vue";

const props = defineProps(commandMenuDialogProps);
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
const setOpen = (next: boolean): void => {
  open.value = next;
};
const anchor = useBehavior(commandMenuShortcutBehavior, () => ({
  shortcut: props.shortcut,
  open: open.value,
  onOpenChange: setOpen,
  scope: props.shortcutScope,
}));
provide(commandDialogKey, () => setOpen(false));

// 容器换一个就换一个 `key`。
const portal = shallowRef(0);
watch(
  () => props.container,
  () => portal.value++,
);
</script>

<template>
  <span hidden :ref="anchor.ref"></span>
  <CommandMenuPortal :key="portal" :container="props.container ?? undefined">
    <Dialog :open="open" :modal="props.modal" @open-change="setOpen">
      <DialogContent size="lg" :show-close-button="false" :class="COMMAND_MENU_DIALOG">
        <DialogTitle :class="DIALOG_SR_ONLY">{{ props.title }}</DialogTitle>
        <DialogDescription :class="DIALOG_SR_ONLY">{{ props.description }}</DialogDescription>
        <slot />
      </DialogContent>
    </Dialog>
  </CommandMenuPortal>
</template>

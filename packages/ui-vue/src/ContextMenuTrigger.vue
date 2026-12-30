<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/context-menu.css";
import { contextMenuTriggerAttrs, contextMenuTriggerBehavior } from "@zerx-ui/core/context-menu";
import { Slot, useBehavior } from "./adapter.ts";
import { contextMenuTriggerProps, useContextMenu } from "./context-menu.props.ts";

const props = defineProps(contextMenuTriggerProps);
// `open`:本区域打开了菜单,在这里记下点中了什么。
const emit = defineEmits<{ open: [] }>();
defineSlots<{ default?(): unknown }>();

const { state, root } = useContextMenu();
const trigger = useBehavior(contextMenuTriggerBehavior, () => ({
  context: state,
  open: root.open(),
  disabled: root.disabled() || props.disabled,
  filter: props.filter,
  onOpen: () => emit("open"),
  onOpenChange: root.setOpen,
}));
</script>

<template>
  <Slot v-if="props.asChild" v-bind="contextMenuTriggerAttrs({ asChild: true })" :element-ref="trigger.ref">
    <slot />
  </Slot>
  <div v-else v-bind="contextMenuTriggerAttrs()" :ref="trigger.ref">
    <slot />
  </div>
</template>

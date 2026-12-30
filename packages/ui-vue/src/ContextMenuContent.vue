<script setup lang="ts">
import "@zerx-ui/core/styles/context-menu.css";
import { contextMenuContentAttrs, contextMenuPopupOptions } from "@zerx-ui/core/context-menu";
import { contextMenuContentProps, useContextMenu } from "./context-menu.props.ts";
import MenuPopup from "./MenuPopup.vue";

defineOptions({ inheritAttrs: false });
const props = defineProps(contextMenuContentProps);
defineSlots<{ default?(): unknown }>();

const { state, root } = useContextMenu();
const anchored = contextMenuPopupOptions(state);
</script>

<template>
  <MenuPopup
    v-bind="$attrs"
    :id="root.id"
    :menu="state.menu"
    :open="root.open()"
    :set-open="root.setOpen"
    :multiple="props.multiple"
    :size="root.size()"
    :popup-attrs="contextMenuContentAttrs"
    :options="{
      ...anchored,
      sideOffset: props.sideOffset ?? anchored.sideOffset,
      width: props.width,
      collisionPadding: props.collisionPadding,
    }"
  >
    <slot />
  </MenuPopup>
</template>

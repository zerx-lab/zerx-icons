<script setup lang="ts">
import { createContextMenu } from "@zerx-ui/core/context-menu";
import { provide } from "vue";
import { contextMenuKey, contextMenuProps } from "./context-menu.props.ts";
import { useMenuRootState } from "./menu-root.ts";

const props = defineProps(contextMenuProps);
const emit = defineEmits<{ openChange: [open: boolean] }>();
defineSlots<{ default?(): unknown }>();

const state = createContextMenu();
provide(contextMenuKey, { state, root: useMenuRootState(props, (next) => emit("openChange", next), state.menu) });
</script>

<template>
  <slot />
</template>

<script setup lang="ts">
import { createDropdownMenu } from "@zerx-ui/core/dropdown";
import { provide } from "vue";
import { dropdownKey, dropdownMenuProps } from "./dropdown.props.ts";
import { useMenuRootState } from "./menu-root.ts";

const props = defineProps(dropdownMenuProps);
const emit = defineEmits<{ "update:open": [open: boolean]; openChange: [open: boolean] }>();
defineSlots<{ default?(): unknown }>();

provide(
  dropdownKey,
  useMenuRootState(
    props,
    (next) => {
      emit("update:open", next);
      emit("openChange", next);
    },
    createDropdownMenu(),
  ),
);
</script>

<template>
  <slot />
</template>

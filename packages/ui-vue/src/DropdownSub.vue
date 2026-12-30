<script setup lang="ts">
import { createDropdownMenu } from "@zerx-ui/core/dropdown";
import { provide } from "vue";
import { dropdownSubKey, dropdownSubProps } from "./dropdown.props.ts";
import { useMenuRootState } from "./menu-root.ts";
import { useMenuPanel } from "./menu.props.ts";

const props = defineProps(dropdownSubProps);
const emit = defineEmits<{ "update:open": [open: boolean]; openChange: [open: boolean] }>();
defineSlots<{ default?(): unknown }>();

provide(
  dropdownSubKey,
  useMenuRootState(
    props,
    (next) => {
      emit("update:open", next);
      emit("openChange", next);
    },
    createDropdownMenu(useMenuPanel().menu),
  ),
);
</script>

<template>
  <slot />
</template>

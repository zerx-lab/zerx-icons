<script setup lang="ts">
import "@zerx-ui/core/styles/dropdown.css";
import { dropdownSubContentProps, useDropdownSub } from "./dropdown.props.ts";
import { useMenuPanel } from "./menu.props.ts";
import MenuPopup from "./MenuPopup.vue";

const props = defineProps(dropdownSubContentProps);
defineSlots<{ default?(): unknown }>();

const sub = useDropdownSub();
const parent = useMenuPanel();
</script>

<template>
  <MenuPopup
    :id="sub.id"
    :menu="sub.menu"
    :open="sub.open()"
    :set-open="sub.setOpen"
    sub
    :multiple="props.multiple"
    :size="parent.size()"
    :options="props"
  >
    <slot />
  </MenuPopup>
</template>

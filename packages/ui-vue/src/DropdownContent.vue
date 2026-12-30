<script setup lang="ts">
import "@zerx-ui/core/styles/dropdown.css";
import { dropdownContentProps, useDropdown } from "./dropdown.props.ts";
import MenuPopup from "./MenuPopup.vue";

const props = defineProps(dropdownContentProps);
defineSlots<{ default?(): unknown }>();

const dropdown = useDropdown();
</script>

<template>
  <MenuPopup
    :id="dropdown.id"
    :menu="dropdown.menu"
    :open="dropdown.open()"
    :set-open="dropdown.setOpen"
    :multiple="props.multiple"
    :size="dropdown.size()"
    :options="props"
  >
    <slot />
  </MenuPopup>
</template>

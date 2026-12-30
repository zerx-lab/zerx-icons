<script setup lang="ts">
import { dropdownTriggerAttrs, dropdownTriggerBehavior } from "@zerx-ui/core/dropdown";
import { computed } from "vue";
import { Slot as AsChild, useBehavior } from "./adapter.ts";
import { dropdownTriggerProps, useDropdown } from "./dropdown.props.ts";

const props = defineProps(dropdownTriggerProps);
defineSlots<{ default?(): unknown }>();

const dropdown = useDropdown();
const disabled = computed(() => dropdown.disabled() || props.disabled);
const trigger = useBehavior(dropdownTriggerBehavior, () => ({
  menu: dropdown.menu,
  open: dropdown.open(),
  disabled: disabled.value,
  openOnHover: props.openOnHover,
  delay: props.delay,
  closeDelay: props.closeDelay,
  onOpenChange: dropdown.setOpen,
}));
</script>

<template>
  <AsChild
    v-bind="{ ...dropdownTriggerAttrs({ id: dropdown.id, open: dropdown.open(), disabled, size: dropdown.size() }) }"
    :element-ref="trigger.ref"
  >
    <slot />
  </AsChild>
</template>

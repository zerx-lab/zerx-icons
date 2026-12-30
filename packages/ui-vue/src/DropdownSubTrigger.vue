<script setup lang="ts">
import { dropdownSubTriggerAttrs, dropdownSubTriggerBehavior } from "@zerx-ui/core/dropdown";
import { useBehavior } from "./adapter.ts";
import { dropdownSubTriggerProps, useDropdownSub } from "./dropdown.props.ts";
import MenuRow from "./MenuRow.vue";

const props = defineProps(dropdownSubTriggerProps);
defineSlots<{ icon?(): unknown }>();

const sub = useDropdownSub();
const row = useBehavior(dropdownSubTriggerBehavior, () => ({
  menu: sub.menu,
  open: sub.open(),
  disabled: props.disabled,
  onOpenChange: sub.setOpen,
}));
</script>

<template>
  <MenuRow
    v-bind="dropdownSubTriggerAttrs({ ...props, id: sub.id, open: sub.open() })"
    :ref="row.ref"
    :label="props.label"
    chevron
  >
    <template v-if="$slots.icon" #icon><slot name="icon" /></template>
  </MenuRow>
</template>

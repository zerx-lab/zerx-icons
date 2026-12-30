<script setup lang="ts">
import { menuItemBehavior, menuOptionAttrs } from "@zerx-ui/core/menu";
import { useBehavior } from "./adapter.ts";
import MenuCheck from "./MenuCheck.vue";
import { selectItemProps, useSelect } from "./select.props.ts";

const props = defineProps(selectItemProps);
defineSlots<{ icon?(): unknown }>();

const select = useSelect();
const row = useBehavior(menuItemBehavior, () => ({ onSelect: () => select.setValue(props.value) }));
</script>

<template>
  <div v-bind="menuOptionAttrs({ ...props, selected: select.value() === props.value })" :ref="row.ref">
    <span v-if="$slots.icon" data-part="icon" aria-hidden="true"><slot name="icon" /></span>
    <span data-part="text">{{ props.label }}</span>
    <MenuCheck />
  </div>
</template>

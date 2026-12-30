<script setup lang="ts">
import { menuItemAttrs, menuItemBehavior } from "@zerx-ui/core/menu";
import { useBehavior } from "./adapter.ts";
import { menuItemProps, useMenuPanel } from "./menu.props.ts";
import MenuRow from "./MenuRow.vue";

const props = defineProps(menuItemProps);
const emit = defineEmits<{ select: [] }>();
defineSlots<{ leading?(): unknown; icon?(): unknown }>();

const panel = useMenuPanel();
// 点击、键盘与拖选都由行为归到 `onSelect`,这里不另绑 click。
const row = useBehavior(menuItemBehavior, () => ({ onSelect: () => emit("select") }));
</script>

<template>
  <MenuRow
    v-bind="menuItemAttrs({ ...props, multiple: panel.multiple() })"
    :ref="row.ref"
    :label="props.label"
    :checked="props.checked"
    :shortcut="props.shortcut"
  >
    <template v-if="$slots.leading" #leading><slot name="leading" /></template>
    <template v-if="$slots.icon" #icon><slot name="icon" /></template>
  </MenuRow>
</template>

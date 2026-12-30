<script setup lang="ts">
import { commandMenuItemAttrs } from "@zerx-ui/core/command-menu";
import { menuItemBehavior } from "@zerx-ui/core/menu";
import { useId } from "vue";
import { useBehavior } from "./adapter.ts";
import { commandMenuItemProps, useCommandMenu } from "./command-menu.props.ts";
import KbdGroup from "./KbdGroup.vue";

const props = defineProps(commandMenuItemProps);
defineSlots<{ default?(): unknown; icon?(): unknown }>();

const menu = useCommandMenu();
const itemId = useId();
const row = useBehavior(menuItemBehavior, () => ({
  onSelect: () => {
    (props.onSelect ?? menu.items().find((item) => item.value === props.value)?.onSelect)?.();
    menu.pick(props.value);
  },
}));
</script>

<template>
  <div
    v-bind="commandMenuItemAttrs({
      id: itemId,
      value: props.value,
      label: props.label,
      disabled: props.disabled,
      destructive: props.destructive,
    })"
    :ref="row.ref"
  >
    <span v-if="$slots.icon" data-part="icon" aria-hidden="true"><slot name="icon" /></span>
    <span data-part="body">
      <slot>
        <span data-part="label">{{ props.label }}</span>
        <span v-if="props.description" data-part="description">{{ props.description }}</span>
      </slot>
    </span>
    <KbdGroup v-if="props.shortcut" data-part="shortcut" :keys="props.shortcut" aria-hidden="true" />
  </div>
</template>

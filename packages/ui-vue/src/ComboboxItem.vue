<script setup lang="ts">
import { comboboxPick } from "@zerx-ui/core/combobox";
import { menuItemBehavior, menuOptionAttrs } from "@zerx-ui/core/menu";
import { computed, useId } from "vue";
import { useBehavior } from "./adapter.ts";
import { comboboxItemProps, labelOf, useCombobox } from "./combobox.props.ts";
import MenuCheck from "./MenuCheck.vue";

const props = defineProps(comboboxItemProps);
defineSlots<{ default?(): unknown; icon?(): unknown }>();

const combobox = useCombobox();
const itemId = useId();
const label = computed(() => labelOf(combobox.items(), props.value));
const row = useBehavior(menuItemBehavior, () => ({
  onSelect: () => {
    const next = comboboxPick(props.value, combobox.selected(), combobox.multiple(), combobox.query());
    combobox.setSelected(next.selected);
    if (!next.open) combobox.root.setOpen(false);
    if (next.reset) {
      combobox.setDraft(null);
      combobox.setQuery("");
    }
  },
}));
</script>

<template>
  <div
    v-bind="menuOptionAttrs({
      id: itemId,
      value: props.value,
      label,
      disabled: props.disabled,
      selected: combobox.selected().includes(props.value),
      keepOpen: true,
    })"
    :ref="row.ref"
  >
    <span v-if="$slots.icon" data-part="icon" aria-hidden="true"><slot name="icon" /></span>
    <span data-part="text"><slot>{{ label }}</slot></span>
    <MenuCheck />
  </div>
</template>

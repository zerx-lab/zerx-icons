<script setup lang="ts">
import { dropdownSearchAttrs, dropdownSearchBehavior, dropdownSearchInputAttrs } from "@zerx-ui/core/dropdown";
import { search } from "@zerx-ui/core/glyphs";
import { useBehavior, useControllable } from "./adapter.ts";
import { dropdownSearchProps } from "./dropdown.props.ts";
import Icon from "./Icon.vue";
import { useMenuPanel } from "./menu.props.ts";

const props = defineProps(dropdownSearchProps);
const emit = defineEmits<{ "update:value": [value: string]; valueChange: [value: string] }>();

const panel = useMenuPanel();
const value = useControllable<string>(
  () => props.value,
  props.defaultValue,
  (next) => {
    emit("update:value", next);
    emit("valueChange", next);
  },
);
const setValue = (next: string): void => {
  value.value = next;
};
const band = useBehavior(dropdownSearchBehavior, () => ({
  open: panel.open?.(),
  value: value.value,
  clearOnClose: props.clearOnClose,
  onValueChange: setValue,
}));
</script>

<template>
  <div v-bind="dropdownSearchAttrs()" :ref="band.ref">
    <Icon :glyph="search" />
    <input
      type="text"
      v-bind="dropdownSearchInputAttrs(props)"
      :value="value"
      :placeholder="props.placeholder"
      autocomplete="off"
      autocorrect="off"
      autocapitalize="off"
      spellcheck="false"
      @input="setValue(($event.target as HTMLInputElement).value)"
    />
  </div>
</template>

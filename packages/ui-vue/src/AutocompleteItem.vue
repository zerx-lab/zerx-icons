<script setup lang="ts">
import { cornerDownLeft } from "@zerx-ui/core/glyphs";
import { menuItemBehavior, menuOptionAttrs } from "@zerx-ui/core/menu";
import { computed, useId } from "vue";
import { useBehavior } from "./adapter.ts";
import { autocompleteItemProps, useAutocomplete } from "./autocomplete.props.ts";
import AutocompleteMatch from "./AutocompleteMatch.vue";
import Icon from "./Icon.vue";

const props = defineProps(autocompleteItemProps);
defineSlots<{ default?(): unknown; icon?(): unknown }>();

const autocomplete = useAutocomplete();
const itemId = useId();
const label = computed(() => autocomplete.items().find((item) => item.value === props.value)?.label ?? props.value);
const row = useBehavior(menuItemBehavior, () => ({
  onSelect: () => {
    autocomplete.setDraft(null);
    autocomplete.setValue(label.value);
    autocomplete.root.setOpen(false);
  },
}));
</script>

<template>
  <div
    v-bind="menuOptionAttrs({ id: itemId, value: props.value, label, disabled: props.disabled, keepOpen: true })"
    :ref="row.ref"
  >
    <span v-if="$slots.icon" data-part="icon" aria-hidden="true"><slot name="icon" /></span>
    <span data-part="text"><slot><AutocompleteMatch :text="label" :query="autocomplete.value()" /></slot></span>
    <span data-part="enter" aria-hidden="true"><Icon :glyph="cornerDownLeft" /></span>
  </div>
</template>

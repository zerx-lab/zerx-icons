<script setup lang="ts">
import "@zerx-ui/core/styles/autocomplete.css";
import { autocompleteContentAttrs } from "@zerx-ui/core/autocomplete";
import { comboboxContentBehavior } from "@zerx-ui/core/combobox";
import { autocompleteContentProps, useAutocomplete } from "./autocomplete.props.ts";
import MenuPopup from "./MenuPopup.vue";

defineOptions({ inheritAttrs: false });
const props = defineProps(autocompleteContentProps);
defineSlots<{ default?(): unknown }>();

const autocomplete = useAutocomplete();
const { controller, root } = autocomplete;
const behavior = comboboxContentBehavior(controller);
</script>

<template>
  <MenuPopup
    v-bind="$attrs"
    :id="root.id"
    :menu="controller.menu"
    :open="autocomplete.shown()"
    :set-open="root.setOpen"
    :size="root.size()"
    :popup-attrs="autocompleteContentAttrs"
    :behavior="behavior"
    :options="props"
  >
    <slot />
  </MenuPopup>
</template>

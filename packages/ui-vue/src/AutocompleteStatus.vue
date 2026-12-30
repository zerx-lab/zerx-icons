<script setup lang="ts">
import { autocompleteStatusAttrs } from "@zerx-ui/core/autocomplete";
import { spinner } from "@zerx-ui/core/glyphs";
import { autocompleteStatusProps, useAutocomplete } from "./autocomplete.props.ts";
import Icon from "./Icon.vue";
import { useHeldWhileClosed } from "./menu-root.ts";

const props = defineProps(autocompleteStatusProps);
defineSlots<{ default?(): unknown; "loading-label"?(): unknown }>();

const autocomplete = useAutocomplete();
const hidden = useHeldWhileClosed(() => autocomplete.rows().hidden, autocomplete.shown);
</script>

<template>
  <div v-bind="autocompleteStatusAttrs()">
    <slot>
      <template v-if="autocomplete.loading() && (props.loadingLabel || $slots['loading-label'])">
        <span data-part="spinner"><Icon :glyph="spinner" /></span>
        <slot name="loading-label">{{ props.loadingLabel }}</slot>
      </template>
      <template v-else-if="hidden() > 0">{{ props.moreLabel(hidden()) }}</template>
    </slot>
  </div>
</template>

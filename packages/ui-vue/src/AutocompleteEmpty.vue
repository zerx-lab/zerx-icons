<script setup lang="ts">
import { menuEmptyAttrs } from "@zerx-ui/core/menu";
import { useAutocomplete } from "./autocomplete.props.ts";
import { useHeldWhileClosed } from "./menu-root.ts";

defineSlots<{ default?(): unknown }>();

const autocomplete = useAutocomplete();
const empty = useHeldWhileClosed(autocomplete.empty, autocomplete.shown);
</script>

<template>
  <div v-bind="menuEmptyAttrs()">
    <slot v-if="empty()" />
  </div>
</template>

<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/dropdown.css";
import { createDropdownMenu, dropdownAttrs, dropdownBehavior, menuSurface } from "@zerx-ui/core/dropdown";
import { inject, provide } from "vue";
import { surfaceKey, useBehavior } from "./adapter.ts";
import { dropdownProps } from "./dropdown.props.ts";
import { menuPanelKey } from "./menu.props.ts";

const props = defineProps(dropdownProps);
defineSlots<{ default?(): unknown }>();

const menu = createDropdownMenu();
const substrate = inject(surfaceKey, () => 1);
provide(surfaceKey, () => menuSurface(substrate()));
provide(menuPanelKey, { menu, multiple: () => props.multiple, size: () => props.size });
const panel = useBehavior(dropdownBehavior, () => ({ menu, multiple: props.multiple }));
</script>

<template>
  <div
    v-bind="dropdownAttrs({ 'aria-label': props.ariaLabel, multiple: props.multiple, size: props.size, substrate: substrate() })"
    :ref="panel.ref"
  >
    <div v-if="props.multiple" data-part="merge-layer" aria-hidden="true"></div>
    <div v-else data-part="indicator" aria-hidden="true"></div>
    <div data-part="highlight" aria-hidden="true"></div>
    <div data-part="focus-ring" aria-hidden="true"></div>
    <slot />
  </div>
</template>

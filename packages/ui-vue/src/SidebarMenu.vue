<script setup lang="ts">
import { sidebarMenuBehavior, sidebarPart } from "@zerx-ui/core/sidebar";
import { onUpdated } from "vue";
import { useBehavior } from "./adapter.ts";
import { sidebarMenuProps } from "./sidebar.props.ts";

const props = defineProps(sidebarMenuProps);
defineSlots<{ default?(): unknown }>();

const options = () => ({ focusRing: props.focusRing });
const menu = useBehavior(sidebarMenuBehavior, options);
onUpdated(() => menu.handle()?.update(options()));
</script>

<template>
  <div v-bind="sidebarPart('menu')" :data-zx-size="props.size" :ref="menu.ref">
    <div data-part="highlight" aria-hidden="true"></div>
    <div data-part="indicator" aria-hidden="true"></div>
    <div data-part="focus-ring" aria-hidden="true"></div>
    <ul data-part="menu-list">
      <slot />
    </ul>
  </div>
</template>

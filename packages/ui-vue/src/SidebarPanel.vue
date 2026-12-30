<script setup lang="ts">
/** 列与固定侧栏里的面板;卡片外观时抬高表面级别。 */
import { sidebarPart, sidebarSurface } from "@zerx-ui/core/sidebar";
import { inject, provide } from "vue";
import { surfaceKey } from "./adapter.ts";

const props = defineProps({ raised: Boolean });
defineSlots<{ default?(): unknown }>();

const substrate = inject(surfaceKey, () => 1);
const level = (): number => sidebarSurface(substrate());
provide(surfaceKey, () => (props.raised ? level() : substrate()));
</script>

<template>
  <div data-part="panel" data-sidebar="panel">
    <div v-bind="sidebarPart('card')" :data-surface="level()">
      <slot />
    </div>
  </div>
</template>

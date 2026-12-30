<script setup lang="ts">
/** 可折叠分区里标题以外的部分。 */
import { sidebarCollapseBehavior, sidebarPart } from "@zerx-ui/core/sidebar";
import { useBehavior } from "./adapter.ts";

const props = defineProps({
  open: { type: Boolean, required: true },
  id: { type: String, required: true },
});
defineSlots<{ default?(): unknown }>();

const body = useBehavior(sidebarCollapseBehavior, () => ({ open: props.open }));
</script>

<template>
  <div v-bind="sidebarPart('collapse')" :id="props.id" :data-open="String(props.open)" :ref="body.ref">
    <div data-part="collapse-content">
      <slot />
    </div>
  </div>
</template>

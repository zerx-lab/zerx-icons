<script setup lang="ts">
import { sidebarPart, sidebarSubBehavior } from "@zerx-ui/core/sidebar";
import { useBehavior } from "./adapter.ts";
import { sidebarMenuSubProps } from "./sidebar.props.ts";

const props = defineProps(sidebarMenuSubProps);
defineSlots<{ default?(): unknown }>();

const sub = useBehavior(sidebarSubBehavior, () => ({ open: props.open }));
</script>

<template>
  <div v-bind="sidebarPart('sub')" :data-open="String(props.open)" :ref="sub.ref">
    <div data-part="collapse-content">
      <div data-part="sub-list">
        <div data-part="indicator" aria-hidden="true"></div>
        <ul>
          <slot />
        </ul>
      </div>
    </div>
  </div>
</template>

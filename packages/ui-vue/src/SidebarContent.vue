<script setup lang="ts">
import { sidebarContentBehavior, sidebarPart } from "@zerx-ui/core/sidebar";
import { useBehavior } from "./adapter.ts";
import { sidebarContentProps } from "./sidebar.props.ts";

const props = defineProps(sidebarContentProps);
defineSlots<{ default?(): unknown }>();

const content = useBehavior(sidebarContentBehavior, () => undefined);
</script>

<template>
  <div v-bind="sidebarPart('content')" :ref="content.ref">
    <div
      data-part="viewport"
      data-zx-scroll-fade="y"
      v-bind="props.viewportClassName ? { class: props.viewportClassName } : {}"
    >
      <div data-part="viewport-content">
        <slot />
      </div>
    </div>
    <div data-part="scrollbar" aria-hidden="true">
      <div data-part="thumb"></div>
    </div>
  </div>
</template>

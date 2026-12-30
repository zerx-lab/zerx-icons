<script setup lang="ts">
import { sidebarPart } from "@zerx-ui/core/sidebar";

defineSlots<{ default?(): unknown }>();
</script>

<template>
  <span v-bind="sidebarPart('menu-badge')">
    <slot />
  </span>
</template>

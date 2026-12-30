<script setup lang="ts">
import { sidebarPart } from "@zerx-ui/core/sidebar";

defineSlots<{ default?(): unknown }>();
</script>

<template>
  <li v-bind="sidebarPart('menu-item')">
    <slot />
  </li>
</template>

<script setup lang="ts">
import { sidebarPart } from "@zerx-ui/core/sidebar";

defineSlots<{ default?(): unknown }>();
</script>

<template>
  <main v-bind="sidebarPart('inset')">
    <slot />
  </main>
</template>

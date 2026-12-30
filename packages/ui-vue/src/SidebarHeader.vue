<script setup lang="ts">
import { sidebarPart } from "@zerx-ui/core/sidebar";

defineSlots<{ default?(): unknown }>();
</script>

<template>
  <div v-bind="sidebarPart('header')">
    <slot />
  </div>
</template>

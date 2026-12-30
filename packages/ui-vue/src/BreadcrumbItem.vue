<script setup lang="ts">
import { breadcrumbItemAttrs } from "@zerx-ui/core/breadcrumb";

defineSlots<{ default?(): unknown }>();
</script>

<template>
  <li v-bind="breadcrumbItemAttrs()">
    <slot />
  </li>
</template>

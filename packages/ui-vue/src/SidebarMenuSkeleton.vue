<script setup lang="ts">
import { sidebarPart } from "@zerx-ui/core/sidebar";
import { sidebarMenuSkeletonProps } from "./sidebar.props.ts";

const props = defineProps(sidebarMenuSkeletonProps);
</script>

<template>
  <div v-bind="sidebarPart('skeleton')" aria-hidden="true">
    <span v-if="props.showIcon" data-part="skeleton-icon"></span>
    <span data-part="skeleton-text"></span>
  </div>
</template>

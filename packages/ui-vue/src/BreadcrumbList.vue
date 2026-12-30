<script setup lang="ts">
import { breadcrumbListAttrs, breadcrumbListBehavior, type BreadcrumbListOptions } from "@zerx-ui/core/breadcrumb";
import { useBehavior } from "./adapter.ts";
import { breadcrumbListProps } from "./breadcrumb.props.ts";

const props = defineProps(breadcrumbListProps);
const emit = defineEmits<{ hiddenChange: [hidden: number] }>();
defineSlots<{ default?(): unknown }>();

const onHiddenChange = (hidden: number): void => emit("hiddenChange", hidden);
const list = useBehavior(breadcrumbListBehavior, (): BreadcrumbListOptions => ({ count: props.count, onHiddenChange }));
</script>

<template>
  <ol v-bind="{ ...breadcrumbListAttrs() }" :ref="list.ref">
    <slot />
  </ol>
</template>

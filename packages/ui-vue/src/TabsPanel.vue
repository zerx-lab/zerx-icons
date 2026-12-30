<script setup lang="ts">
import { tabPanelAttrs } from "@zerx-ui/core/tabs";
import { computed } from "vue";
import { tabsPanelProps, useTabs } from "./tabs.props.ts";

const props = defineProps(tabsPanelProps);
defineSlots<{ default?(): unknown }>();

const tabs = useTabs();
const selected = computed(() => tabs.value() === props.value);
</script>

<template>
  <div v-bind="tabPanelAttrs({ value: props.value, baseId: tabs.baseId })" :hidden="!selected">
    <slot v-if="selected" />
  </div>
</template>

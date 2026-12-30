<script setup lang="ts">
import { tabAttrs } from "@zerx-ui/core/tabs";
import { computed } from "vue";
import { tabsItemProps, useTabs } from "./tabs.props.ts";

const props = defineProps(tabsItemProps);
defineSlots<{ icon?(): unknown }>();

const tabs = useTabs();
const selected = computed(() => tabs.value() === props.value);
</script>

<template>
  <button
    v-bind="tabAttrs({ value: props.value, label: props.label, selected, baseId: tabs.baseId, collapsed: tabs.activeLabel() && Boolean($slots.icon) && !selected })"
    type="button"
  >
    <span v-if="$slots.icon" data-part="icon" aria-hidden="true"><slot name="icon" /></span>
    <span data-part="label">
      <span data-part="text">
        <span aria-hidden="true">{{ props.label }}</span>
        <span>{{ props.label }}</span>
      </span>
    </span>
  </button>
</template>

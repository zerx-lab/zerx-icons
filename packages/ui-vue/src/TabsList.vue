<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/tabs.css";
import { tabsListAttrs, tabsListBehavior, type TabsListBehaviorOptions } from "@zerx-ui/core/tabs";
import { onUpdated } from "vue";
import { useBehavior } from "./adapter.ts";
import { tabsListProps, useTabs } from "./tabs.props.ts";

const props = defineProps(tabsListProps);
defineSlots<{ default?(): unknown }>();

const tabs = useTabs();
const options = (): TabsListBehaviorOptions => ({
  value: tabs.value(),
  activeLabel: tabs.activeLabel(),
  onValueChange: tabs.setValue,
  onFallbackValue: tabs.setFallback,
});
const list = useBehavior(tabsListBehavior, options);
// tab 增减后行为要重新收展文字、补默认选中项。
onUpdated(() => list.handle()?.update(options()));
</script>

<template>
  <div
    v-bind="tabsListAttrs({ ariaLabel: props.ariaLabel, size: tabs.size(), activeLabel: tabs.activeLabel() })"
    :ref="list.ref"
  >
    <div data-part="indicator" aria-hidden="true"></div>
    <div data-part="highlight" aria-hidden="true"></div>
    <div data-part="highlight-ghost" aria-hidden="true"></div>
    <slot />
    <div data-part="focus-ring" aria-hidden="true"></div>
  </div>
</template>

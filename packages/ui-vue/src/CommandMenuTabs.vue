<script setup lang="ts">
import { onBeforeUnmount, onMounted } from "vue";
import { commandMenuTabsProps, useCommandMenu } from "./command-menu.props.ts";
import Tabs from "./Tabs.vue";
import TabsItem from "./TabsItem.vue";
import TabsList from "./TabsList.vue";

const props = defineProps(commandMenuTabsProps);
const emit = defineEmits<{ "update:value": [value: string]; valueChange: [value: string] }>();
defineSlots<{ default?(): unknown }>();

const menu = useCommandMenu();
// 页脚的 `Tabs ← →` 提示看它在不在。
onMounted(() => menu.setTabs(true));
onBeforeUnmount(() => menu.setTabs(false));

function change(value: string): void {
  emit("update:value", value);
  emit("valueChange", value);
}
</script>

<template>
  <div data-part="tabs" data-zx-size="compact">
    <Tabs
      :value="props.value"
      :default-value="props.defaultValue ?? props.tabs[0]?.value"
      size="compact"
      @value-change="change"
    >
      <TabsList aria-label="Command categories">
        <TabsItem v-for="tab in props.tabs" :key="tab.value" :value="tab.value" :label="tab.label">
          <template v-if="tab.icon" #icon><component :is="tab.icon" /></template>
        </TabsItem>
      </TabsList>
    </Tabs>
    <slot />
  </div>
</template>

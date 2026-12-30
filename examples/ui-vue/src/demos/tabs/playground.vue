<script setup lang="ts">
import { Tabs, TabsItem, TabsList, TabsPanel } from "@zerx-ui/vue";

const props = withDefaults(defineProps<{ activeLabel?: boolean; size?: "default" | "compact" }>(), { size: "default" });
const views = [
  ["overview", "Overview", "M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z"],
  ["activity", "Activity", "M20 12a8 8 0 1 1-16 0 8 8 0 0 1 16 0zM12 8v4l3 2"],
  ["starred", "Starred", "M12 4l2.4 5 5.4.7-4 3.8 1 5.4-4.8-2.6-4.8 2.6 1-5.4-4-3.8 5.4-.7z"],
  ["members", "Members", "M12 8a3 3 0 1 1-6 0 3 3 0 0 1 6 0zM3.5 19a5.5 5.5 0 0 1 11 0M16 5.2a3 3 0 0 1 0 5.6M17 13.8a5.5 5.5 0 0 1 3.5 5.2"],
] as const;
</script>

<template>
  <Tabs default-value="overview" :active-label="props.activeLabel" :size="props.size === 'default' ? undefined : props.size">
    <div style="display: flex; flex-direction: column; gap: 16px; max-width: 100%">
      <TabsList aria-label="Workspace views">
        <TabsItem v-for="[value, label, path] in views" :key="value" :value="value" :label="label">
          <template #icon>
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
              <path :d="path" />
            </svg>
          </template>
        </TabsItem>
      </TabsList>
      <TabsPanel v-for="[value, label] in views" :key="value" :value="value">
        <div style="padding-inline: 12px; font-size: var(--zx-fs-body); line-height: var(--zx-lh-body); color: var(--zx-muted-foreground)">Showing the {{ label }} panel.</div>
      </TabsPanel>
    </div>
  </Tabs>
</template>

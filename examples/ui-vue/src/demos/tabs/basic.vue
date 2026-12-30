<script setup lang="ts">
import { Tabs, TabsItem, TabsList, TabsPanel } from "@zerx-ui/vue";

const views = [
  ["overview", "Overview"],
  ["activity", "Activity"],
  ["starred", "Starred"],
  ["members", "Members"],
] as const;
</script>

<template>
  <Tabs default-value="overview">
    <div style="display: flex; flex-direction: column; gap: 16px; max-width: 100%">
      <TabsList aria-label="Workspace views">
        <TabsItem v-for="[value, label] in views" :key="value" :value="value" :label="label" />
      </TabsList>
      <TabsPanel v-for="[value, label] in views" :key="value" :value="value">
        <div style="padding-inline: 12px; font-size: var(--zx-fs-body); line-height: var(--zx-lh-body); color: var(--zx-muted-foreground)">Showing the {{ label }} panel.</div>
      </TabsPanel>
    </div>
  </Tabs>
</template>

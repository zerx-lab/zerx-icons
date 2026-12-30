<script setup lang="ts">
import { Select, SelectContent, SelectItem, SelectTrigger } from "@zerx-ui/vue";

const variants = ["bordered", "borderless"] as const;
</script>

<template>
  <div style="display: flex; flex-wrap: wrap; justify-content: center; align-items: flex-start; gap: 16px; height: 188px">
    <Select v-for="variant in variants" :key="variant" default-value="weekly">
      <SelectTrigger :variant="variant" :aria-label="`Digest frequency, ${variant}`" style="width: 180px" />
      <SelectContent>
        <SelectItem value="daily" label="Daily" />
        <SelectItem value="weekly" label="Weekly" />
        <SelectItem value="monthly" label="Monthly" />
      </SelectContent>
    </Select>
  </div>
</template>

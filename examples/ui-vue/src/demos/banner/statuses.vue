<script setup lang="ts">
import { Banner, BannerTitle } from "@zerx-ui/vue";

const statuses = [
  ["default", "Default"],
  ["info", "Info"],
  ["success", "Success"],
  ["warning", "Warning"],
  ["error", "Error"],
] as const;

const contrasts = ["low", "high"] as const;
</script>

<template>
  <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(240px, 1fr)); gap: 12px; width: 100%; max-width: 560px">
    <div v-for="contrast in contrasts" :key="contrast" style="display: flex; flex-direction: column; gap: 8px">
      <div style="color: var(--zx-muted-foreground); font-size: var(--zx-fs-caption); line-height: var(--zx-lh-caption)">
        {{ contrast === "low" ? "Low contrast" : "High contrast" }}
      </div>
      <Banner v-for="[status, label] in statuses" :key="status" :status="status" :contrast="contrast">
        <BannerTitle>{{ label }}</BannerTitle>
      </Banner>
    </div>
  </div>
</template>

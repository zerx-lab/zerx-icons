<script setup lang="ts">
import { Banner, BannerTitle } from "@zerx-ui/vue";
import Icon from "@zerx-ui/vue/Icon.vue";

const bell = { viewBox: "0 0 24 24", paths: ["M6 16v-5a6 6 0 0 1 12 0v5l1.5 2h-15z", "M10 21h4"] } as const;
</script>

<template>
  <div style="width: 100%; max-width: 520px">
    <Banner status="info">
      <template #icon><Icon :glyph="bell" /></template>
      <BannerTitle>3 components added since your last visit</BannerTitle>
    </Banner>
  </div>
</template>

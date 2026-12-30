<script setup lang="ts">
import AppSidebar from "./_app.vue";
import { Frame, Page } from "./_shared.ts";
</script>

<template>
  <Frame peek="click" :default-open="false">
    <AppSidebar />
    <Page title="Home" note="Click the left edge to float the sidebar. Press Escape or click outside to put it away." />
  </Frame>
</template>

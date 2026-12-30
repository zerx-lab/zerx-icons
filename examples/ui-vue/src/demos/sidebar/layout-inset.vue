<script setup lang="ts">
import AppSidebar from "./_app.vue";
import { Frame, Page } from "./_shared.ts";
</script>

<template>
  <Frame>
    <AppSidebar variant="inset" />
    <Page title="Home" note="The content is the card; the sidebar sits directly on the page." />
  </Frame>
</template>

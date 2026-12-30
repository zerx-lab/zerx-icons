<script setup lang="ts">
import AppSidebar from "./_app.vue";
import { Frame, Page } from "./_shared.ts";
</script>

<template>
  <Frame>
    <AppSidebar variant="floating" />
    <Page title="Home" note="The sidebar is a raised card floating over the page." />
  </Frame>
</template>

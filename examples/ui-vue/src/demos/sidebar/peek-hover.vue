<script setup lang="ts">
import AppSidebar from "./_app.vue";
import { Frame, Page } from "./_shared.ts";
</script>

<template>
  <Frame peek="hover">
    <AppSidebar />
    <Page title="Home" note="Drag the edge to resize. Click it or press [ to collapse, then hover the edge to float the sidebar." />
  </Frame>
</template>

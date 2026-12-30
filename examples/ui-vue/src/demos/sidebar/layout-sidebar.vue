<script setup lang="ts">
import AppSidebar from "./_app.vue";
import { Frame, Page } from "./_shared.ts";
</script>

<template>
  <Frame>
    <AppSidebar />
    <Page title="Home" note="The sidebar is a column with a border, and the page sits beside it." />
  </Frame>
</template>

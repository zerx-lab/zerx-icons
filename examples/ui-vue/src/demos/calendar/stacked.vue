<script setup lang="ts">
import { Calendar } from "@zerx-ui/vue";
</script>

<template>
  <div style="height: 520px; overflow-y: auto">
    <Calendar mode="range" :number-of-months="2" orientation="vertical" />
  </div>
</template>

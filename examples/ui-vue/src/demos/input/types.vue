<script setup lang="ts">
import { Input } from "@zerx-ui/vue";
</script>

<template>
  <div style="display: flex; flex-direction: column; gap: 12px; width: 320px; max-width: 100%">
    <Input type="password" placeholder="Password" aria-label="Password" />
    <Input type="number" placeholder="Seats" aria-label="Seats" :min="1" />
    <Input type="file" aria-label="Attachment" />
  </div>
</template>

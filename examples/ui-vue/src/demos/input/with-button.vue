<script setup lang="ts">
import { Button, Input } from "@zerx-ui/vue";
</script>

<template>
  <div style="display: flex; gap: 8px; width: 384px; max-width: 100%">
    <Input type="email" placeholder="you@company.com" aria-label="Email" />
    <Button>Subscribe</Button>
  </div>
</template>

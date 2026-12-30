<script setup lang="ts">
import { Button } from "@zerx-ui/vue";

const variants = [
  ["primary", "Primary"],
  ["secondary", "Secondary"],
  ["tertiary", "Tertiary"],
  ["ghost", "Ghost"],
  ["destructive", "Delete"],
] as const;
</script>

<template>
  <div style="display: inline-flex; flex-direction: column; gap: 32px">
    <div style="display: flex; gap: 8px">
      <Button v-for="[variant, label] in variants" :key="variant" :variant="variant">{{ label }}</Button>
    </div>
    <div style="display: flex; flex-direction: column; gap: 8px">
      <Button v-for="[variant, label] in variants" :key="variant" :variant="variant">{{ label }}</Button>
    </div>
  </div>
</template>

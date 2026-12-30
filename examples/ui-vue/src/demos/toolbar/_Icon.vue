<script setup lang="ts">
defineProps<{ d: string }>();
</script>

<template>
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">
    <path :d="d" />
  </svg>
</template>

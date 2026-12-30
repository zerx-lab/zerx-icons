<script setup lang="ts">
defineSlots<{ default?(): unknown }>();
</script>

<template>
  <div data-part="filters" data-zx-size="compact"><slot /></div>
</template>

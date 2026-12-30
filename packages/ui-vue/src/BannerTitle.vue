<script setup lang="ts">
defineSlots<{ default?(): unknown }>();
</script>

<template>
  <div data-part="title"><slot /></div>
</template>

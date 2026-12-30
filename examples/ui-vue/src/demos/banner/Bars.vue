<script setup lang="ts">
// 骨架条,代表页面内容。
defineProps<{ count: number }>();

const widths = [92, 76, 84, 60];
</script>

<template>
  <div style="display: flex; flex-direction: column; gap: 10px; width: 100%">
    <div
      v-for="(_, index) in count"
      :key="index"
      :style="{ flexShrink: 0, height: '12px', width: `${widths[index % 4]}%`, borderRadius: '4px', background: 'var(--zx-muted)' }"
    ></div>
  </div>
</template>

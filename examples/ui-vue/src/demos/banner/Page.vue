<script setup lang="ts">
// 模拟页面:页头、吸顶横幅、单独滚动的内容。
import Bars from "./Bars.vue";

defineProps<{ height: number }>();

const hairline = "1px solid color-mix(in oklab, var(--zx-border) 60%, transparent)";
</script>

<template>
  <div
    :style="{
      display: 'flex',
      flexDirection: 'column',
      width: '100%',
      maxWidth: '560px',
      height: `${height}px`,
      overflow: 'hidden',
      border: hairline,
      borderRadius: 'var(--zx-radius-container)',
      background: 'var(--zx-background)',
      color: 'var(--zx-foreground)',
    }"
  >
    <div
      :style="{
        display: 'flex',
        flexShrink: 0,
        alignItems: 'center',
        justifyContent: 'space-between',
        height: '44px',
        paddingInline: '16px',
        borderBottom: hairline,
        fontSize: 'var(--zx-fs-subtitle)',
      }"
    >
      <span>Dashboard</span>
      <slot name="action" />
    </div>
    <slot name="banner" />
    <div style="flex: 1; min-height: 0; overflow: auto; padding: 16px">
      <Bars :count="18" />
    </div>
  </div>
</template>

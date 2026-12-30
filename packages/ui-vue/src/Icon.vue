<script setup lang="ts">
import type { Glyph } from "@zerx-ui/core/glyphs";
import type { PropType } from "vue";

// 尺寸一般由组件样式给,模板里的 16 只是兜底;调用处传的属性优先。
const props = defineProps({
  glyph: { type: Object as PropType<Glyph>, required: true },
  strokeWidth: { type: Number, default: 1.5 },
});
</script>

<template>
  <svg
    width="16"
    height="16"
    :viewBox="props.glyph.viewBox"
    fill="none"
    stroke="currentColor"
    :stroke-width="props.strokeWidth"
    stroke-linecap="round"
    stroke-linejoin="round"
    aria-hidden="true"
  >
    <path v-for="d in props.glyph.paths" :key="d" :d="d" />
  </svg>
</template>

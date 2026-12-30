<script lang="ts">
export const pages = ["Home", "Search", "Library", "Settings"];

/** 换页时页名的水平位移。 */
const SHIFT = 24;
</script>

<script setup lang="ts">
// 160×160 的幻灯片框。换页时新旧页名同时过渡;减少动态效果时只淡入淡出。
import { animate, reducedMotion } from "@zerx-ui/core/motion";
import { useTemplateRef, watch, type ObjectDirective } from "vue";

const props = defineProps<{
  names: readonly string[];
  index: number;
  /** 1:前进,新页名从前进方向一侧进来;-1:后退。 */
  direction: 1 | -1;
}>();

const root = useTemplateRef<HTMLDivElement>("root");
const initial = props.index;
// 只在建节点时写一次:写成 `:style` 的话每次渲染都会盖掉动画中的值。
const vInitialOpacity: ObjectDirective<HTMLElement, number> = {
  beforeMount: (element, { value }) => {
    element.style.opacity = String(value);
  },
};

watch(
  () => props.index,
  (index, before) => {
    const labels = root.value?.querySelectorAll<HTMLElement>("[data-slide]");
    const next = labels?.[index];
    const last = labels?.[before];
    const shift = reducedMotion() ? 0 : SHIFT * props.direction;
    if (next) animate(next, { x: 0, opacity: 1 }, "moderate", { from: { x: shift, opacity: 0 } });
    if (last) animate(last, { x: -shift, opacity: 0 }, { exit: "moderate" });
  },
  { flush: "post" },
);
</script>

<template>
  <div
    ref="root"
    aria-live="polite"
    style="
      display: grid;
      place-items: center;
      width: 160px;
      height: 160px;
      overflow: hidden;
      border: 1px solid color-mix(in oklab, var(--zx-border) 60%, transparent);
      border-radius: var(--zx-radius-container);
      background: var(--zx-background);
      color: var(--zx-foreground);
      font-size: var(--zx-fs-title);
      line-height: var(--zx-lh-title);
    "
  >
    <span
      v-for="(name, at) in props.names"
      :key="name"
      v-initial-opacity="at === initial ? 1 : 0"
      data-slide=""
      :aria-hidden="at !== props.index"
      style="grid-area: 1 / 1"
    >{{ name }}</span>
  </div>
</template>

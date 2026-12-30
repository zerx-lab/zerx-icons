<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/carousel-dots.css";
import { carouselDotAttrs, carouselDotsAttrs, carouselDotsBehavior } from "@zerx-ui/core/carousel-dots";
import { useBehavior, useControllable } from "./adapter.ts";
import { carouselDotsProps } from "./carousel-dots.props.ts";

const props = defineProps(carouselDotsProps);
const emit = defineEmits<{
  "update:value": [index: number];
  /** 点任意点(包括当前点)传该下标;自动播放完一页传下一页下标。 */
  valueChange: [index: number];
}>();

const current = useControllable<number>(
  () => props.value,
  props.defaultValue,
  (next) => emit("update:value", next),
);

// 点当前点也要回调,所以 `valueChange` 不走 `useControllable`(它只在值变化时调)。
function select(index: number): void {
  current.value = index;
  emit("valueChange", index);
}

const carousel = useBehavior(carouselDotsBehavior, () => ({
  count: props.count,
  value: current.value,
  // 展开一份:就地改 `autoplay.paused` 也要能触发 `update`。
  autoplay: typeof props.autoplay === "object" ? { ...props.autoplay } : props.autoplay,
  progress: props.progress,
  onAdvance: select,
}));
</script>

<template>
  <div v-bind="carouselDotsAttrs()" :ref="carousel.ref">
    <div data-part="highlight" aria-hidden="true"></div>
    <button
      v-for="(_, index) in props.count"
      :key="index"
      v-bind="carouselDotAttrs({ label: props.getLabel(index), current: index === current })"
      @click="select(index)"
    >
      <span data-part="track"><span v-if="index === current" data-part="fill" aria-hidden="true"></span></span>
    </button>
  </div>
</template>

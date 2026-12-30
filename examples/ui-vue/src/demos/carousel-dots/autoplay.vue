<script setup lang="ts">
import { CarouselDots } from "@zerx-ui/vue";
import { ref } from "vue";
import Slides, { pages } from "./Slides.vue";

const slide = ref<{ index: number; direction: 1 | -1 }>({ index: 0, direction: 1 });
const paused = ref(false);
const label = (at: number) => `Show ${pages[at]}`;
let clicked = false;

function click(): void {
  clicked = true;
}

function change(next: number): void {
  // 自动播放从末页回到首页仍算前进;只有点了前面的点才后退。
  slide.value = { index: next, direction: clicked && next < slide.value.index ? -1 : 1 };
  clicked = false;
}
</script>

<template>
  <div style="display: inline-flex; flex-direction: column; align-items: center; gap: 12px">
    <Slides
      :names="pages"
      :index="slide.index"
      :direction="slide.direction"
      @pointerenter="paused = true"
      @pointerleave="paused = false"
    />
    <CarouselDots
      :count="pages.length"
      :value="slide.index"
      :autoplay="{ duration: 3000, paused }"
      :get-label="label"
      @click.capture="click"
      @value-change="change"
    />
  </div>
</template>

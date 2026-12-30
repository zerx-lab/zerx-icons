<script setup lang="ts">
import { CarouselDots } from "@zerx-ui/vue";
import { ref } from "vue";
import Slides, { pages } from "./Slides.vue";

const slide = ref<{ index: number; direction: 1 | -1 }>({ index: 0, direction: 1 });
const label = (at: number) => `Show ${pages[at]}`;

function change(next: number): void {
  slide.value = { index: next, direction: next < slide.value.index ? -1 : 1 };
}
</script>

<template>
  <div style="display: inline-flex; flex-direction: column; align-items: center; gap: 12px">
    <Slides :names="pages" :index="slide.index" :direction="slide.direction" />
    <CarouselDots :count="pages.length" :value="slide.index" :get-label="label" @value-change="change" />
  </div>
</template>

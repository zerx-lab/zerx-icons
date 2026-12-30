<script setup lang="ts">
import { CarouselDots } from "@zerx-ui/vue";
import { computed, ref } from "vue";
import Slides, { pages } from "./Slides.vue";

const props = withDefaults(
  defineProps<{
    count?: number;
    autoplay?: boolean;
    duration?: number;
    paused?: boolean;
    loop?: boolean;
    manualProgress?: boolean;
    progress?: number;
  }>(),
  { count: 4, duration: 3000, loop: true, progress: 0.5 },
);

const total = computed(() => Math.max(0, Math.floor(props.count)));
const slide = ref<{ index: number; direction: 1 | -1 }>({ index: 0, direction: 1 });
const shown = computed(() => Math.min(slide.value.index, Math.max(0, total.value - 1)));
const names = computed(() => Array.from({ length: total.value }, (_, at) => pages[at] ?? `Slide ${at + 1}`));
const label = (at: number) => `Show ${names.value[at]}`;
let clicked = false;

function click(): void {
  clicked = true;
}

function change(next: number): void {
  slide.value = { index: next, direction: clicked && next < shown.value ? -1 : 1 };
  clicked = false;
}
</script>

<template>
  <div style="display: inline-flex; flex-direction: column; align-items: center; gap: 12px">
    <Slides :names="names" :index="shown" :direction="slide.direction" />
    <CarouselDots
      :count="total"
      :value="shown"
      :autoplay="props.autoplay && { duration: props.duration, paused: props.paused, loop: props.loop }"
      :progress="props.manualProgress ? props.progress : undefined"
      :get-label="label"
      @click.capture="click"
      @value-change="change"
    />
  </div>
</template>

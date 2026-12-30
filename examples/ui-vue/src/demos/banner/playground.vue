<script setup lang="ts">
import { Button } from "@zerx-ui/vue";
import { ref, useTemplateRef, watch } from "vue";
import Bars from "./Bars.vue";
import Page from "./Page.vue";
import PlaygroundBanner from "./PlaygroundBanner.vue";

const props = withDefaults(
  defineProps<{
    variant?: "inline" | "fixed";
    status?: "default" | "info" | "success" | "warning" | "error";
    contrast?: "low" | "high";
    description?: boolean;
    primaryAction?: boolean;
    secondaryAction?: boolean;
    ghostAction?: boolean;
    dismissible?: boolean;
  }>(),
  {
    variant: "inline",
    status: "success",
    contrast: "low",
    description: true,
    primaryAction: true,
    secondaryAction: true,
    ghostAction: false,
    dismissible: true,
  },
);

const open = ref(true);

/** 记住出现过的最大高度:横幅关掉后页面不缩。 */
watch(
  useTemplateRef<HTMLDivElement>("box"),
  (node, _previous, onCleanup) => {
    if (!node) return;
    let tallest = 0;
    const observer = new ResizeObserver(() => {
      if (node.offsetHeight <= tallest) return;
      tallest = node.offsetHeight;
      node.style.minHeight = `${tallest}px`;
    });
    observer.observe(node);
    onCleanup(() => observer.disconnect());
  },
  { flush: "post" },
);
</script>

<template>
  <Page v-if="props.variant === 'fixed'" :height="280">
    <template #action>
      <Button
        variant="ghost"
        size="compact"
        :style="{ visibility: open ? 'hidden' : 'visible', alignSelf: 'center' }"
        @click="open = true"
      >Show banner</Button>
    </template>
    <template #banner><PlaygroundBanner v-bind="props" v-model:open="open" /></template>
  </Page>
  <div v-else ref="box" style="display: flex; flex-direction: column; gap: 12px; width: 100%; max-width: 560px">
    <Bars :count="2" />
    <PlaygroundBanner v-bind="props" v-model:open="open" />
    <Bars :count="2" />
    <Button
      variant="ghost"
      size="compact"
      :style="{ visibility: open ? 'hidden' : 'visible', alignSelf: 'center' }"
      @click="open = true"
    >Show banner</Button>
  </div>
</template>

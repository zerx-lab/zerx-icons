<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/thinking-indicator.css";
import {
  THINKING_LABEL,
  THINKING_WORDS,
  thinkingGlyph,
  thinkingIndicatorAttrs,
  thinkingIndicatorBehavior,
} from "@zerx-ui/core/thinking-indicator";
import { useBehavior } from "./adapter.ts";
import { thinkingIndicatorProps } from "./thinking-indicator.props.ts";

const props = defineProps(thinkingIndicatorProps);
const indicator = useBehavior(thinkingIndicatorBehavior, () => ({ showIcon: props.showIcon }));
</script>

<template>
  <div v-bind="thinkingIndicatorAttrs({ size: props.size })" :ref="indicator.ref">
    <span data-part="sr">{{ THINKING_LABEL }}</span>
    <svg v-if="props.showIcon" data-part="glyph" viewBox="0 0 24 24" fill="none" aria-hidden="true">
      <path :d="thinkingGlyph.rest">
        <animate attributeName="d" v-bind="thinkingGlyph.animate" />
      </path>
    </svg>
    <span data-part="words" aria-hidden="true">
      <span v-for="(word, index) in THINKING_WORDS" :key="word" data-part="word" :data-state="index === 0 ? 'active' : undefined">
        <span data-zx-shimmer="">{{ word }}</span>
      </span>
    </span>
  </div>
</template>

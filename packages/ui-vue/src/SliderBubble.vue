<script setup lang="ts">
import { sliderBubbleAttrs } from "@zerx-ui/core/slider";
</script>

<template>
  <!-- 两个 span 的文字由行为写,不要渲染子节点。 -->
  <div v-bind="sliderBubbleAttrs()">
    <span data-part="bubble-text"></span>
    <span data-part="bubble-previous"></span>
  </div>
</template>

<script setup lang="ts">
import { breadcrumbEllipsisAttrs } from "@zerx-ui/core/breadcrumb";
import { dots } from "@zerx-ui/core/glyphs";
import Icon from "./Icon.vue";
</script>

<template>
  <span v-bind="breadcrumbEllipsisAttrs()">
    <Icon :glyph="dots" />
    <span data-part="sr">More</span>
  </span>
</template>

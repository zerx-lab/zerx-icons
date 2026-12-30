<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/file-thumbnail.css";
import {
  fileThumbnailAttrs,
  fileThumbnailBehavior,
  fileThumbnailKind,
  fileThumbnailName,
  fileThumbnailStyle,
} from "@zerx-ui/core/file-thumbnail";
import { file as fileGlyph } from "@zerx-ui/core/glyphs";
import { useBehavior } from "./adapter.ts";
import { fileThumbnailProps } from "./file-thumbnail.props.ts";
import Icon from "./Icon.vue";

const props = defineProps(fileThumbnailProps);
const thumbnail = useBehavior(fileThumbnailBehavior, () => ({ file: props.file }));
</script>

<template>
  <div v-bind="fileThumbnailAttrs({ file: props.file })" :style="fileThumbnailStyle(props)" :ref="thumbnail.ref">
    <template v-if="fileThumbnailKind(props.file) === 'image'">
      <img data-part="image" :alt="fileThumbnailName(props.file)" draggable="false" />
      <span data-part="spinner" role="status" aria-label="Loading preview"></span>
    </template>
    <span data-part="fallback" role="img" :aria-label="fileThumbnailName(props.file)"><Icon :glyph="fileGlyph" /></span>
  </div>
</template>

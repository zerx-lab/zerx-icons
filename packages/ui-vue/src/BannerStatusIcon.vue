<script setup lang="ts">
import { bannerGlyphs, type BannerStatus } from "@zerx-ui/core/banner";
import { info } from "@zerx-ui/core/glyphs";
import { computed, type PropType } from "vue";
import Icon from "./Icon.vue";

const props = defineProps({ status: String as PropType<BannerStatus> });

const glyph = computed(() => (props.status && props.status !== "default" ? bannerGlyphs[props.status] : null));
</script>

<template>
  <svg v-if="glyph" viewBox="0 0 24 24" aria-hidden="true">
    <path data-part="shape" :data-stroked="glyph.stroked ? '' : undefined" :d="glyph.shape" />
    <path v-for="mark in glyph.marks" :key="mark" data-part="mark" :d="mark" />
  </svg>
  <Icon v-else :glyph="info" />
</template>

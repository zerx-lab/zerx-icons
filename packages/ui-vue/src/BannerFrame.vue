<script setup lang="ts">
// Banner 与 Confirmation 共用的外层:占位行、动画层、图标。
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/banner.css";
import { bannerAttrs, bannerBehavior } from "@zerx-ui/core/banner";
import { shallowRef, watch } from "vue";
import { useBehavior, useHeld } from "./adapter.ts";
import { bannerFrameProps } from "./banner.props.ts";
import BannerStatusIcon from "./BannerStatusIcon.vue";

const props = defineProps(bannerFrameProps);
defineSlots<{ default?(): unknown; icon?(): unknown }>();

const { mounted, release } = useHeld(() => props.open);
// 关着过一次之后挂上的节点才播进场。
const appear = shallowRef(!props.open);
watch(
  () => props.open,
  (open) => {
    if (!open) appear.value = true;
  },
  { flush: "sync" },
);

const banner = useBehavior(bannerBehavior, () => ({
  open: props.open,
  variant: props.variant,
  appear: appear.value,
  motion: props.motion,
  onExitComplete: release,
}));
</script>

<template>
  <div v-if="mounted" v-bind="bannerAttrs(props)" :ref="banner.ref">
    <div data-part="track">
      <div data-part="motion">
        <div v-bind="props.surface">
          <span data-part="icon" aria-hidden="true">
            <slot name="icon"><BannerStatusIcon :status="props.status" /></slot>
          </span>
          <slot />
        </div>
      </div>
    </div>
  </div>
</template>

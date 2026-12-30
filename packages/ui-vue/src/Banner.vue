<script setup lang="ts">
import { bannerDismissAttrs, bannerSurfaceAttrs } from "@zerx-ui/core/banner";
import { close } from "@zerx-ui/core/glyphs";
import { provide, shallowRef } from "vue";
import { useControllable } from "./adapter.ts";
import { bannerDescribedKey, bannerProps } from "./banner.props.ts";
import BannerFrame from "./BannerFrame.vue";
import Icon from "./Icon.vue";

const props = defineProps(bannerProps);
const emit = defineEmits<{ "update:open": [open: boolean]; openChange: [open: boolean]; dismiss: [] }>();
defineSlots<{ default?(): unknown; icon?(): unknown }>();

const shown = useControllable<boolean>(
  () => props.open,
  props.defaultOpen,
  (next) => {
    emit("update:open", next);
    emit("openChange", next);
  },
);

const described = shallowRef(false);
provide(bannerDescribedKey, (value) => (described.value = value));

function dismiss(): void {
  emit("dismiss");
  shown.value = false;
}
</script>

<template>
  <BannerFrame
    :open="shown"
    :status="props.status"
    :contrast="props.contrast"
    :variant="props.variant"
    :size="props.size"
    :motion="props.motion"
    :surface="bannerSurfaceAttrs({ status: props.status, role: props.role, described })"
  >
    <template v-if="$slots.icon" #icon><slot name="icon" /></template>
    <slot />
    <button v-if="props.dismissible" v-bind="bannerDismissAttrs(props.dismissLabel)" @click="dismiss">
      <Icon :glyph="close" />
    </button>
  </BannerFrame>
</template>

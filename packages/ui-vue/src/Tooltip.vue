<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/tooltip.css";
import { kbdAttrs, kbdGroupAttrs } from "@zerx-ui/core/kbd";
import {
  tooltipBubbleAttrs,
  tooltipContentAttrs,
  tooltipContentBehavior,
  tooltipLabelAttrs,
  tooltipPositionerAttrs,
  tooltipPreviousAttrs,
  tooltipShortcutKeys,
  tooltipTextAttrs,
  tooltipTriggerAttrs,
  tooltipTriggerBehavior,
} from "@zerx-ui/core/tooltip";
import { computed, inject, mergeProps, shallowRef, useId } from "vue";
import { Portal, Slot as AsChild, useBehavior, useHeld } from "./adapter.ts";
import { useMac } from "./kbd.props.ts";
import { tooltipKey, tooltipProps } from "./tooltip.props.ts";

// 没有自己的根元素:透传的属性交给触发器。
defineOptions({ inheritAttrs: false });
const props = defineProps(tooltipProps);
const emit = defineEmits<{ "update:open": [open: boolean]; openChange: [open: boolean] }>();
defineSlots<{ default?(): unknown; content?(): unknown }>();

const scope = inject(tooltipKey, null);
const id = useId();
const mac = useMac();
// 换算好的键帽当数组传给 core,触发器上的 `aria-keyshortcuts` 才和 `ShortcutPlatform` 一致。
const keys = computed(() => tooltipShortcutKeys(props.shortcut, mac.value));

const wanted = shallowRef(false);
const shown = computed(() => props.open ?? wanted.value);
const { mounted, release } = useHeld(() => shown.value);

function onWanted(next: boolean): void {
  wanted.value = next;
  emit("update:open", next);
  emit("openChange", next);
}

const trigger = useBehavior(tooltipTriggerBehavior, () => ({
  open: shown.value,
  onOpenChange: onWanted,
  delayDuration: props.delayDuration,
  hoverable: props.hoverable,
  scope,
}));
const bubble = useBehavior(tooltipContentBehavior, () => ({
  open: shown.value,
  anchor: trigger.element,
  side: props.side,
  sideOffset: props.sideOffset,
  followCursor: props.followCursor,
  scope,
  onExitComplete: release,
}));
</script>

<template>
  <AsChild
    v-bind="mergeProps({ ...tooltipTriggerAttrs({ open: shown, id, shortcut: keys }) }, $attrs)"
    :element-ref="trigger.ref"
  >
    <slot />
  </AsChild>
  <Portal v-if="mounted">
    <div
      v-bind="tooltipPositionerAttrs({ group: scope?.group === true, hoverable: props.hoverable })"
      :ref="bubble.ref"
    >
      <div v-bind="tooltipContentAttrs({ id })">
        <div v-bind="tooltipBubbleAttrs()"></div>
        <div v-bind="tooltipLabelAttrs({ shortcut: keys })">
          <template v-if="keys.length">
            <span v-bind="tooltipTextAttrs()"><slot name="content">{{ props.content }}</slot></span>
            <span v-bind="kbdGroupAttrs()" dir="ltr" aria-hidden="true">
              <kbd v-for="(cap, index) in keys" :key="`${cap}-${index}`" v-bind="kbdAttrs({ tone: 'inverted', text: cap })">{{ cap }}</kbd>
            </span>
          </template>
          <slot v-else name="content">{{ props.content }}</slot>
        </div>
        <div v-bind="tooltipPreviousAttrs()"></div>
      </div>
    </div>
  </Portal>
</template>

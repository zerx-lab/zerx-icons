<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/button.css";
import { buttonAttrs, buttonBehavior, buttonState, type ButtonOptions } from "@zerx-ui/core/button";
import { kbdAttrs, kbdGroupAttrs } from "@zerx-ui/core/kbd";
import { computed, onBeforeUpdate, shallowRef } from "vue";
import { Tag, useBehavior } from "./adapter.ts";
import { buttonProps } from "./button.props.ts";

const props = defineProps(buttonProps);
const emit = defineEmits<{ click: [event: MouseEvent] }>();
const slots = defineSlots<{ default?(): unknown; leadingIcon?(): unknown; trailingIcon?(): unknown }>();

// 插槽的增减不是响应式的,每次渲染前同步一次。
const leadingIcon = shallowRef(Boolean(slots.leadingIcon));
const trailingIcon = shallowRef(Boolean(slots.trailingIcon));
onBeforeUpdate(() => {
  leadingIcon.value = Boolean(slots.leadingIcon);
  trailingIcon.value = Boolean(slots.trailingIcon);
});

const options = computed<ButtonOptions>(() => ({
  ...props,
  leadingIcon: leadingIcon.value,
  trailingIcon: trailingIcon.value,
}));
const state = computed(() => buttonState(options.value));
const attrs = computed(() => ({ ...buttonAttrs(options.value), ...state.value.native }));
const press = useBehavior(buttonBehavior, () => ({ disabled: props.disabled, loading: props.loading }));
</script>

<template>
  <Tag :tag="state.tag" v-bind="attrs" :ref="press.ref" @click="emit('click', $event)">
    <span data-part="surface" aria-hidden="true"></span>
    <span data-part="content">
      <span v-if="state.iconOnly" data-part="icon"><slot /></span>
      <template v-else>
        <span v-if="state.leadingIcon" data-part="leading-icon" aria-hidden="true"><slot name="leadingIcon" /></span>
        <span data-part="label"><slot /></span>
        <span v-if="state.trailingIcon" data-part="trailing-icon" aria-hidden="true"><slot name="trailingIcon" /></span>
        <span v-if="state.caps.length" data-part="shortcut" v-bind="kbdGroupAttrs()" dir="ltr" aria-hidden="true">
          <kbd v-for="(cap, index) in state.caps" :key="`${cap}-${index}`" v-bind="kbdAttrs({ tone: state.capTone, text: cap })">{{ cap }}</kbd>
        </span>
      </template>
      <span v-if="props.loading" data-part="spinner" aria-hidden="true">
        <svg viewBox="0 0 16 16"><g><circle cx="8" cy="8" r="6.25" pathLength="100" /></g></svg>
      </span>
    </span>
  </Tag>
</template>

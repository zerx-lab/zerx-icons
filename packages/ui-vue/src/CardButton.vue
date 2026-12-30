<script setup lang="ts">
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/card.css";
import { cardButtonAttrs, cardButtonBehavior, cardButtonState } from "@zerx-ui/core/card";
import { arrowRight } from "@zerx-ui/core/glyphs";
import { computed, onBeforeUpdate, shallowRef } from "vue";
import { Tag, useBehavior } from "./adapter.ts";
import { cardButtonProps } from "./card.props.ts";
import Icon from "./Icon.vue";

const props = defineProps(cardButtonProps);
const emit = defineEmits<{ click: [event: MouseEvent] }>();
const slots = defineSlots<{ default?(): unknown; icon?(): unknown }>();

// 插槽的增减不是响应式的,每次渲染前同步一次。
const icon = shallowRef(Boolean(slots.icon));
onBeforeUpdate(() => {
  icon.value = Boolean(slots.icon);
});

const state = computed(() => cardButtonState({ ...props, icon: icon.value }));
// 链接忽略 `disabled`,按下反馈也照常。
const press = useBehavior(cardButtonBehavior, () => ({ disabled: state.value.tag === "button" && props.disabled }));
</script>

<template>
  <Tag :tag="state.tag" v-bind="{ ...cardButtonAttrs(props), ...state.native }" :ref="press.ref" @click="emit('click', $event)">
    <span v-if="state.iconSide === 'start'" data-part="icon" aria-hidden="true"><slot name="icon" /></span>
    <span data-part="label"><slot /></span>
    <span v-if="state.iconSide === 'end'" data-part="icon" aria-hidden="true"><slot name="icon" /></span>
    <span v-if="props.external" data-part="external" aria-hidden="true"><Icon :glyph="arrowRight" /></span>
  </Tag>
</template>

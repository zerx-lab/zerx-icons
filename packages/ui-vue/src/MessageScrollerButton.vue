<script setup lang="ts">
import { arrowDown } from "@zerx-ui/core/glyphs";
import { messageScrollerButtonAttrs, messageScrollerButtonEnter } from "@zerx-ui/core/message-scroller";
import { inject, shallowRef } from "vue";
import { useHeld } from "./adapter.ts";
import Icon from "./Icon.vue";
import LayoutItem from "./LayoutItem.vue";
import { atEndKey, messageScrollerButtonProps } from "./message-scroller.props.ts";

const props = defineProps(messageScrollerButtonProps);
const atEnd = inject(atEndKey, () => shallowRef(true), true);
// 回到末尾后按钮留到退场播完。
const { mounted, release } = useHeld(() => !atEnd.value);
</script>

<template>
  <LayoutItem
    v-if="mounted"
    tag="button"
    v-bind="messageScrollerButtonAttrs({ label: props.label })"
    :enter="messageScrollerButtonEnter"
    :exiting="atEnd"
    @exited="release"
  >
    <Icon :glyph="arrowDown" />
  </LayoutItem>
</template>
